//! The running cores, by handle. A fixed table of atomically swapped slots,
//! not a map behind a lock: the fast path looks a core up on an engine's
//! network thread for every request a page makes, and must never wait for
//! another thread to let go of anything.

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use arc_swap::{ArcSwap, ArcSwapOption};
use wt_core::{GuardSwitches, Navigation, PreviewVerdict, WebViewId};
use wt_guard::{Guard, Kind, Verdict};
use wt_proto::v1::CoreConfig;

use crate::core::Core;
use crate::refused::Refused;
use crate::{SinkTarget, Status};

/// How many cores may run at once in one process (`WT_MAX_CORES`). A shell
/// runs one; the tests run a few side by side.
pub const MAX_CORES: usize = 64;

struct Entry {
    handle: u64,
    core: Core,
    /// The core's blocker (064): what the fast path asks, on whatever thread
    /// an engine calls. The core's own thread puts a new one in its place,
    /// at a stroke, when the rules change (066): a decision that is being
    /// made is made on the one it began with.
    guard: Arc<ArcSwap<Guard>>,
    /// Guard's switches, and which web view is whose (067): put here by the
    /// core's own thread, at a stroke, each time either changes.
    switches: Arc<ArcSwap<GuardSwitches>>,
    /// How many requests were refused for the page each web view shows
    /// (083): counted here, on the fast path, and read by the core's own
    /// thread.
    refused: Arc<Refused>,
}

static SLOTS: [ArcSwapOption<Entry>; MAX_CORES] =
    [const { ArcSwapOption::const_empty() }; MAX_CORES];

/// Handles start at 1 and are never reused, so a stale one names nothing.
static NEXT_HANDLE: AtomicU64 = AtomicU64::new(1);

/// Starts a core and gives it a handle.
pub(crate) fn start(config: CoreConfig, target: SinkTarget) -> Result<u64, &'static str> {
    // A full table refuses before a thread has run. (Two starts racing for
    // the last slot are settled below: the loser's core is stopped again.)
    if SLOTS.iter().all(|slot| slot.load().is_some()) {
        return Err("start.too_many_cores");
    }
    let handle = NEXT_HANDLE.fetch_add(1, Ordering::Relaxed);
    // With no rules until the core's thread has said what its rules are,
    // which it has by the time `Core::start` returns.
    let guard = Arc::new(ArcSwap::from_pointee(Guard::default()));
    let switches = Arc::new(ArcSwap::from_pointee(GuardSwitches::default()));
    let refused = Arc::new(Refused::new());
    let core = Core::start(
        config,
        target,
        Arc::clone(&guard),
        Arc::clone(&switches),
        Arc::clone(&refused),
    )?;
    let entry = Arc::new(Entry {
        handle,
        core,
        guard,
        switches,
        refused,
    });
    for slot in &SLOTS {
        let empty: Option<Arc<Entry>> = None;
        let previous = slot.compare_and_swap(&empty, Some(Arc::clone(&entry)));
        if previous.is_none() {
            return Ok(handle);
        }
    }
    entry.core.stop();
    Err("start.too_many_cores")
}

/// The core with a handle, to send to or stop.
pub(crate) fn find(handle: u64) -> Option<CoreRef> {
    SLOTS.iter().find_map(|slot| {
        slot.load_full()
            .filter(|entry| entry.handle == handle)
            .map(CoreRef)
    })
}

/// Whether a core with this handle runs. Lock-free and allocation-free: the
/// fast path's lookup.
pub(crate) fn is_running(handle: u64) -> bool {
    handle != 0
        && SLOTS.iter().any(|slot| {
            slot.load()
                .as_ref()
                .is_some_and(|entry| entry.handle == handle)
        })
}

/// Guard's decision for a request a page makes in a web view, by the
/// switches and the blocker of the core with this handle (064, 067): the
/// fast path's lookup. Where Guard is off for the page, by the nearest
/// switch that says anything, the request is allowed and the blocker is not
/// asked. `None` when no such core runs.
///
/// What is refused is counted for the web view's page (083), from the
/// request for the page's own document, which begins the count again, to
/// the next. (What is counted of a web view the core does not know is
/// nobody's to ask about, and is let go when the core next says which web
/// views there are.)
pub(crate) fn decide(
    handle: u64,
    web_view: u64,
    url: &str,
    source_url: &str,
    kind: Kind,
) -> Option<Verdict> {
    if handle == 0 {
        return None;
    }
    SLOTS.iter().find_map(|slot| {
        let entry = slot.load();
        let entry = entry.as_ref().filter(|entry| entry.handle == handle)?;
        if kind == Kind::Document {
            entry.refused.begin(web_view);
        }
        if !entry
            .switches
            .load()
            .on_for(WebViewId(web_view), source_url)
        {
            return Some(Verdict::Allow);
        }
        let verdict = entry.guard.load().decide(url, source_url, kind);
        if verdict == Verdict::Block {
            entry.refused.add(web_view);
        }
        Some(verdict)
    })
}

/// Whether Guard is on for a page in a web view (067), by the switches of
/// the core with this handle: the fast path's lookup, for an engine that
/// holds requests against Guard's rules by itself (076) and must be told
/// where they are to hold. `None` when no such core runs.
pub(crate) fn guard_on(handle: u64, web_view: u64, page_url: &str) -> Option<bool> {
    if handle == 0 {
        return None;
    }
    SLOTS.iter().find_map(|slot| {
        let entry = slot.load();
        let entry = entry.as_ref().filter(|entry| entry.handle == handle)?;
        Some(entry.switches.load().on_for(WebViewId(web_view), page_url))
    })
}

/// What is hidden in the page a web view shows (080), by the rules and the
/// switches of the core with this handle: the fast path's lookup. The
/// selectors, a selector to a line; none where Guard is off for the page.
/// `None` when no such core runs.
pub(crate) fn hidden(handle: u64, web_view: u64, page_url: &str) -> Option<String> {
    if handle == 0 {
        return None;
    }
    SLOTS.iter().find_map(|slot| {
        let entry = slot.load();
        let entry = entry.as_ref().filter(|entry| entry.handle == handle)?;
        if !entry.switches.load().on_for(WebViewId(web_view), page_url) {
            return Some(String::new());
        }
        // (A selector is a rule's own line, and has no line's end in it.)
        Some(entry.guard.load().hides(page_url).join("\n"))
    })
}

/// What is hidden in the page a web view shows by the classes and ids it
/// has (082), by the rules and the switches of the core with this handle:
/// the fast path's lookup. `names`: a name to a line. The selectors, a
/// selector to a line; none where Guard is off for the page. `None` when no
/// such core runs. Nothing of the names is kept.
pub(crate) fn hidden_having(
    handle: u64,
    web_view: u64,
    page_url: &str,
    names: &str,
) -> Option<String> {
    if handle == 0 {
        return None;
    }
    SLOTS.iter().find_map(|slot| {
        let entry = slot.load();
        let entry = entry.as_ref().filter(|entry| entry.handle == handle)?;
        if !entry.switches.load().on_for(WebViewId(web_view), page_url) {
            return Some(String::new());
        }
        Some(entry.guard.load().hides_having(page_url, names).join("\n"))
    })
}

/// Whether a navigation a web view is about to make is to be tried at its
/// secure address first (077), by what the core with this handle holds of
/// the hosts gone on to in the clear: the fast path's lookup. `None` when no
/// such core runs.
pub(crate) fn secure_first(handle: u64, web_view: u64, url: &str) -> Option<bool> {
    if handle == 0 {
        return None;
    }
    SLOTS.iter().find_map(|slot| {
        let entry = slot.load();
        let entry = entry.as_ref().filter(|entry| entry.handle == handle)?;
        Some(entry.switches.load().secure_first(WebViewId(web_view), url))
    })
}

/// Whether a navigation goes to a Preview, or back out of one (100), by
/// what the core with this handle has said of its web views: the fast
/// path's lookup. `None` when no such core runs.
pub(crate) fn preview(
    handle: u64,
    web_view: u64,
    navigation: &Navigation<'_>,
) -> Option<PreviewVerdict> {
    if handle == 0 {
        return None;
    }
    SLOTS.iter().find_map(|slot| {
        let entry = slot.load();
        let entry = entry.as_ref().filter(|entry| entry.handle == handle)?;
        Some(
            entry
                .switches
                .load()
                .preview(WebViewId(web_view), navigation),
        )
    })
}

/// Whether a frame is to be kept from its site's own storage (071), by the
/// switches of the core with this handle: the fast path's lookup. `None`
/// when no such core runs.
pub(crate) fn keeps_apart(
    handle: u64,
    web_view: u64,
    frame_origin: &str,
    top_origin: &str,
    page_url: &str,
) -> Option<bool> {
    if handle == 0 {
        return None;
    }
    SLOTS.iter().find_map(|slot| {
        let entry = slot.load();
        let entry = entry.as_ref().filter(|entry| entry.handle == handle)?;
        Some(entry.switches.load().keeps_apart(
            WebViewId(web_view),
            frame_origin,
            top_origin,
            page_url,
        ))
    })
}

/// Where a link a person pressed is to lead instead (074), by the switches
/// of the core with this handle: the fast path's lookup. `Some(None)` when
/// the link is to be followed as it is written; `None` when no such core
/// runs.
pub(crate) fn cleaned_link(
    handle: u64,
    web_view: u64,
    link: &str,
    page_url: &str,
) -> Option<Option<String>> {
    if handle == 0 {
        return None;
    }
    SLOTS.iter().find_map(|slot| {
        let entry = slot.load();
        let entry = entry.as_ref().filter(|entry| entry.handle == handle)?;
        let clean = entry
            .switches
            .load()
            .cleaned_link(WebViewId(web_view), link, page_url);
        Some(clean.map(|address| address.as_str().to_owned()))
    })
}

/// Stops the core with a handle and frees its slot.
pub(crate) fn stop(handle: u64) -> Status {
    for slot in &SLOTS {
        let current = slot.load_full();
        let Some(entry) = current.as_ref().filter(|entry| entry.handle == handle) else {
            continue;
        };
        if entry.core.is_core_thread() {
            return Status::WrongThread;
        }
        // Whoever swaps the entry out stops the core; a second caller finds
        // the slot already changed and reports an unknown handle.
        let previous = slot.compare_and_swap(&current, None);
        let won = match (&*previous, &current) {
            (Some(previous), Some(current)) => Arc::ptr_eq(previous, current),
            _ => false,
        };
        if !won {
            return Status::UnknownCore;
        }
        entry.core.stop();
        return Status::Ok;
    }
    Status::UnknownCore
}

/// A running core, kept alive while a call uses it.
pub(crate) struct CoreRef(Arc<Entry>);

impl std::ops::Deref for CoreRef {
    type Target = Core;

    fn deref(&self) -> &Core {
        &self.0.core
    }
}
