//! The contract around the app (000 §5.5): envelopes in, envelopes out.
//!
//! The dispatcher has no thread of its own. Whoever owns it calls
//! [`Dispatcher::accept`] for each envelope a shell sends and
//! [`Dispatcher::flush`] when it has no more to hand over, from inside a
//! tokio `LocalSet` (a request that waits on the shell runs as a local
//! task). `wt-ffi` does that on the core's thread; the tests do it in line.

use std::cell::RefCell;
use std::collections::{BTreeMap, VecDeque};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::Path;
use std::rc::Rc;
use std::time::Duration;

use wt_core::{Clock, ManualClock, SystemClock, Timestamp, Uuid, WindowId};
use wt_proto::v1::{
    Ack, CoreConfig, CoreStatus, EngineKind, Envelope, Event, HostPing, MemoryLevel, Ping, Pong,
    Request, Response, Snapshot, Subscribe, Subscribed, TestMode, Unsubscribe, WindowSnapshot,
    core_status, envelope, event, host_request, host_response, request, response, snapshot,
    subscribe,
};
use wt_proto::{CONTRACT_MAJOR, CONTRACT_MINOR};
use wt_store::Store;

use crate::app::{App, AppFuture, AppOptions};
use crate::error::AppError;
use crate::fence::CatchUnwind;
use crate::host::{HOST_TIMEOUT, Host as _, HostBridge};
use crate::lists::{LISTS_FIRST_LOOK, LISTS_LOOK_EVERY};
use crate::tidying::TIDY_LOOK_EVERY;

/// Where the dispatcher puts every envelope it sends, in order.
pub type Outbox = Rc<dyn Fn(Envelope)>;

/// The core's own version, as `Pong` reports it.
pub const CORE_VERSION: &str = env!("CARGO_PKG_VERSION");

/// The largest payload a `Ping` may carry.
pub const MAX_PING_PAYLOAD: usize = 64 * 1024;

/// The store's file in the data folder.
const STORE_FILE: &str = "webtiger.sqlite";

/// Fake mode's login set: the same on every run, so a UI suite's snapshots
/// do not change.
const FAKE_LOGIN_SET: Uuid = Uuid::from_random_bytes([0x57; 16]);
/// Fake mode's "now": 2026-01-01T12:00:00Z.
const FAKE_NOW: Timestamp = Timestamp(1_767_268_800_000);

/// Fake mode's clock: it starts at [`FAKE_NOW`] and moves on a second each
/// time it is read, so what a run writes down has the same times on every
/// run, and in the order it was written. A suite that must see a day pass
/// says how far it moves instead (`FakeOptions.seconds_a_read`, 049).
struct FakeClock {
    clock: ManualClock,
    step_ms: i64,
}

impl FakeClock {
    fn new(seconds_a_read: u32) -> FakeClock {
        FakeClock {
            clock: ManualClock::new(FAKE_NOW),
            step_ms: i64::from(seconds_a_read.max(1)).saturating_mul(1_000),
        }
    }
}

impl Clock for FakeClock {
    fn now(&self) -> Timestamp {
        let now = self.clock.now();
        self.clock.advance_millis(self.step_ms);
        now
    }
}

/// Why the core refused to start, as the code `CoreStatus` carries.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StartError {
    code: String,
}

impl StartError {
    #[must_use]
    pub fn new(code: &str) -> StartError {
        StartError {
            code: code.to_owned(),
        }
    }

    #[must_use]
    pub fn code(&self) -> &str {
        &self.code
    }
}

struct Subscription {
    window: WindowId,
    /// What its shell was last sent, so an unchanged model is not sent again.
    last: Option<WindowSnapshot>,
}

/// The contract's dispatcher: one per running core.
pub struct Dispatcher {
    app: App,
    bridge: Rc<HostBridge>,
    outbox: Outbox,
    subscriptions: RefCell<BTreeMap<u64, Subscription>>,
    next_subscription: std::cell::Cell<u64>,
    fake: bool,
    /// The look for tabs to tidy (049) is going round: once a minute while
    /// some Space is tidied.
    tidying: std::cell::Cell<bool>,
    /// Whether the look for lists to fetch is going (081).
    listing: std::cell::Cell<bool>,
    /// The look for tabs to put to sleep (053) is going.
    sleeping: std::cell::Cell<bool>,
    /// Fake mode, for a suite (055): how often the core acts as though it
    /// had been told the system is short of memory. `None` when it does
    /// not, and once that has been set going.
    short_every: std::cell::Cell<Option<Duration>>,
    /// Fake mode's list of addresses to open by itself (063), and how long
    /// between them; taken when the opening is set going.
    opening: RefCell<Option<(Duration, VecDeque<String>)>>,
    /// How many times one of the core's own timers has woken it (060): the
    /// look for tabs to put to sleep, the look for tabs to tidy, and fake
    /// mode's word that memory is short. A core with nothing to look for
    /// has none of them going, and this stands still.
    wakeups: std::cell::Cell<u64>,
    /// Whether the rules the core started with have been handed, as a list,
    /// to a shell whose engine reads them so (076).
    rule_list_handed: std::cell::Cell<bool>,
}

impl Dispatcher {
    /// Starts the app from a shell's configuration and announces
    /// `STATE_READY` through the outbox.
    ///
    /// # Errors
    /// With the code a refused start reports: `start.contract_major`,
    /// `start.no_engine`, `start.data_dir`, `start.random`, or the store's.
    pub fn start(config: &CoreConfig, outbox: Outbox) -> Result<Rc<Dispatcher>, StartError> {
        Dispatcher::start_with(config, outbox, HOST_TIMEOUT)
    }

    /// [`Dispatcher::start`] with the host bridge's patience chosen, for a
    /// test that waits for it to run out.
    ///
    /// # Errors
    /// As [`Dispatcher::start`].
    pub fn start_with(
        config: &CoreConfig,
        outbox: Outbox,
        host_timeout: Duration,
    ) -> Result<Rc<Dispatcher>, StartError> {
        Dispatcher::start_at(config, outbox, host_timeout, None)
    }

    /// [`Dispatcher::start_with`] with the clock chosen, for a test that
    /// moves it: `None` is the clock the configuration has.
    ///
    /// # Errors
    /// As [`Dispatcher::start`].
    pub fn start_at(
        config: &CoreConfig,
        outbox: Outbox,
        host_timeout: Duration,
        clock: Option<Rc<dyn Clock>>,
    ) -> Result<Rc<Dispatcher>, StartError> {
        if config.contract_major != CONTRACT_MAJOR {
            return Err(StartError::new("start.contract_major"));
        }
        let engine = config
            .engines
            .first()
            .map(wt_proto::v1::EngineInfo::kind)
            .filter(|kind| *kind != EngineKind::Unspecified)
            .ok_or_else(|| StartError::new("start.no_engine"))?;
        let fake = config.test_mode() == TestMode::Fake;
        let (mut store, new_login_set, now) = if fake {
            let store = Store::open_in_memory().map_err(|e| StartError::new(e.code()))?;
            (store, FAKE_LOGIN_SET, FAKE_NOW)
        } else {
            if config.data_dir.is_empty() {
                return Err(StartError::new("start.data_dir"));
            }
            let folder = Path::new(&config.data_dir);
            std::fs::create_dir_all(folder).map_err(|_| StartError::new("start.data_dir"))?;
            let store =
                Store::open(&folder.join(STORE_FILE)).map_err(|e| StartError::new(e.code()))?;
            let login_set = Uuid::random().map_err(|_| StartError::new("start.random"))?;
            (store, login_set, SystemClock.now())
        };
        let space = store
            .default_space(new_login_set, now)
            .map_err(|e| StartError::new(e.code()))?;
        // Fake mode, for an app that is to be measured (060): the standard
        // session of the plan's budgets is in the store before the app is
        // made, and the app finds it as it finds a session a person left.
        let options = config.fake.as_ref().filter(|_| fake);
        let standard = options.is_some_and(|options| options.standard_session);
        if standard {
            let front = options
                .map(|options| options.start_address.as_str())
                .filter(|start| !start.is_empty());
            crate::standard::make(&mut store, &space, front, now)
                .map_err(|e| StartError::new(e.code()))?;
        }
        let clock: Rc<dyn Clock> = match clock {
            Some(chosen) => chosen,
            None if fake => Rc::new(FakeClock::new(
                config
                    .fake
                    .as_ref()
                    .map_or(0, |options| options.seconds_a_read),
            )),
            None => Rc::new(SystemClock),
        };

        let bridge = Rc::new(HostBridge::new(Rc::clone(&outbox), host_timeout));
        let options = AppOptions {
            engine,
            // In fake mode nobody is there to be asked where searches go,
            // unless the run is to be a first run (020).
            search_settled: fake
                && !config
                    .fake
                    .as_ref()
                    .is_some_and(|options| options.first_run),
            fake_start: config
                .fake
                .as_ref()
                .map(|options| options.start_address.clone())
                .filter(|start| fake && !start.is_empty()),
            clock,
            // Fake mode keeps no session: every window opens the same way.
            // But for the standard session, which is one.
            session: !fake || standard,
            sleep_after_seconds: config
                .fake
                .as_ref()
                .filter(|_| fake)
                .map_or(0, |options| options.sleep_after_seconds),
            live_tabs: crate::states::live_tabs(config, fake),
            // Fake mode's store is in memory and has kept nothing: a suite's
            // rules, when it gave any, are the ones the core starts with.
            guard_rules: config
                .fake
                .as_ref()
                .filter(|_| fake)
                .map(|options| options.guard_rules.clone()),
            rule_lists: config
                .engines
                .iter()
                .any(|engine| engine.kind() == EngineKind::Webkit),
            https_first_fake_host: fake,
            picture_engines: config
                .engines
                .iter()
                .filter(|engine| engine.picture_in_picture)
                .map(|engine| engine.kind())
                .collect(),
            lists_of_this_device_only: fake,
            new_login_set: if fake {
                // The same ones in the same order every run: each a step
                // on from the app's own.
                let made = std::cell::Cell::new(0u8);
                Rc::new(move || {
                    let next = made.get().checked_add(1)?;
                    made.set(next);
                    Some(Uuid::from_random_bytes([0x57u8.wrapping_add(next); 16]))
                })
            } else {
                Rc::new(|| Uuid::random().ok())
            },
        };
        // The app holds the store: the database stays open, and locked, for
        // as long as the core runs.
        let app = App::new(
            options,
            space,
            Rc::new(RefCell::new(store)),
            Rc::clone(&bridge) as Rc<dyn crate::Host>,
        );
        let dispatcher = Rc::new(Dispatcher {
            app,
            bridge,
            outbox,
            subscriptions: RefCell::new(BTreeMap::new()),
            next_subscription: std::cell::Cell::new(1),
            fake,
            tidying: std::cell::Cell::new(false),
            listing: std::cell::Cell::new(false),
            sleeping: std::cell::Cell::new(false),
            wakeups: std::cell::Cell::new(0),
            rule_list_handed: std::cell::Cell::new(false),
            short_every: std::cell::Cell::new(
                config
                    .fake
                    .as_ref()
                    .filter(|_| fake)
                    .map(|options| u64::from(options.memory_short_every_seconds))
                    .filter(|seconds| *seconds > 0)
                    .map(Duration::from_secs),
            ),
            opening: RefCell::new(
                config
                    .fake
                    .as_ref()
                    .filter(|options| fake && options.open_every_seconds > 0)
                    .map(|options| {
                        (
                            Duration::from_secs(u64::from(options.open_every_seconds)),
                            options.open_addresses.iter().cloned().collect(),
                        )
                    }),
            ),
        });
        dispatcher.send_event(event::Kind::Status(CoreStatus {
            state: core_status::State::Ready as i32,
            code: String::new(),
        }));
        Ok(dispatcher)
    }

    /// Takes one envelope from the shell: a request, or the answer to a host
    /// request. Anything else a shell has no business sending, and it is
    /// dropped. Must be called from inside a `LocalSet`.
    pub fn accept(self: &Rc<Self>, envelope: Envelope) {
        // Before whatever this is can ask the shell for a web view.
        self.hand_over_the_rule_list();
        let id = envelope.id;
        match envelope.body {
            Some(envelope::Body::Request(Request { kind })) => self.request(id, kind),
            Some(envelope::Body::HostResponse(response)) => self.bridge.answer(id, response),
            Some(
                envelope::Body::Response(_)
                | envelope::Body::Event(_)
                | envelope::Body::HostRequest(_),
            )
            | None => {}
        }
        // Whatever it was may have put a tab out of sight (053): the look
        // for tabs to put to sleep is set going when there is one.
        self.watch_for_sleepers();
        self.say_memory_is_short();
        self.open_the_addresses();
    }

    /// Has `sink` told the rules of a person's own that are in force for
    /// Guard (066): now, and each time they are set, before the request that
    /// set them is answered. For whoever holds the blocker.
    pub fn on_guard_rules(&self, sink: crate::guard::RulesSink) {
        self.app.on_guard_rules(sink);
    }

    /// Has `maker` make of a text of rules the list a shell's engine reads
    /// by itself (076), as the contract carries it: with no name and no text
    /// when the rules have nothing such a list can say. Asked each time the
    /// rules are set, and once for the rules the core started with, at the
    /// first thing the shell sends; and only where the shell has such an
    /// engine. With no maker, no shell is handed a list. For whoever has the
    /// blocker's reading of the rules.
    pub fn on_guard_rule_list(&self, maker: crate::guard::RuleListMaker) {
        self.app.on_guard_rule_list(maker);
    }

    /// Has `counter` count, of a text of Guard's rules, the lines that are
    /// rules in force and the lines that cannot be used (079): asked each
    /// time the rules are asked for, with whether this shell's engine reads
    /// the rules as a list (076), where a rule that list cannot say is not
    /// in force. With no counter, nothing is said of either. For whoever has
    /// the blocker's reading of the rules.
    pub fn on_guard_rules_counted(&self, counter: crate::guard::RulesCounter) {
        self.app.on_guard_rules_counted(counter);
    }

    /// Has `reader` read the files that are handed over to be made into
    /// Spaces (085): a file's bytes in, what it says out, or the code it is
    /// refused with. With no reader, no file is read: "import.unavailable".
    /// For whoever has the reader of the file's format.
    pub fn on_import_read(&self, reader: crate::import::ImportReader) {
        self.app.on_import_read(reader);
    }

    /// Has plugins run on the core's thread, as the dispatcher flushes,
    /// where `in_line`; on a thread of their own otherwise, as in the app
    /// (114 §3.3). For the core's tests, which see what a plugin does
    /// settled as everything else is. Said before any plugin's command runs.
    pub fn run_plugins_in_line(&self, in_line: bool) {
        self.app.run_plugins_in_line(in_line);
    }

    /// Has `sink` told Guard's switches, and which web view is whose (067):
    /// now, and each time either changes. A switch that is set is told
    /// before its request is answered; a web view that is to be made, before
    /// the shell is asked for it. For whoever answers the fast path.
    pub fn on_guard_switches(&self, sink: Rc<dyn Fn(&wt_core::GuardSwitches)>) {
        self.app.on_guard_switches(sink);
    }

    /// Has `reader` say how many requests Guard refused for the page a web
    /// view shows (083): asked when a shell asks what Guard refused for a
    /// tab. With no reader nothing is known of it. For whoever answers the
    /// fast path, and counts there.
    pub fn on_guard_refused(&self, reader: Rc<dyn Fn(wt_core::WebViewId) -> u32>) {
        self.app.on_guard_refused(reader);
    }

    /// How many times one of the core's own timers has woken it since it
    /// started (060): what "idle, with no timers" is counted by.
    #[must_use]
    pub fn wakeups(&self) -> u64 {
        self.wakeups.get()
    }

    /// One of the core's own timers has woken it.
    fn woken(&self) {
        self.wakeups.set(self.wakeups.get().saturating_add(1));
    }

    /// The rules the core started with, as a list, to a shell whose engine
    /// reads them so (076): at the first thing the shell sends, and before
    /// it is looked at, so that the list is the first thing the shell is
    /// asked for and in force before any web view is. Once; a start with no
    /// rules hands nothing over.
    fn hand_over_the_rule_list(&self) {
        if self.rule_list_handed.replace(true) {
            return;
        }
        if let Some(handing) = self.app.hand_over_rule_list(true) {
            // An engine that will not take it has no list: Guard is off
            // there, and nothing else follows.
            tokio::task::spawn_local(handing);
        }
    }

    /// Fake mode, for a suite that must see what follows (055): from the
    /// first thing a shell sends, the core acts every so often as though it
    /// had been told the system is short of memory, by the runtime's own
    /// time, until the core stops.
    fn say_memory_is_short(self: &Rc<Self>) {
        let Some(every) = self.short_every.take() else {
            return;
        };
        let core = Rc::downgrade(self);
        tokio::task::spawn_local(async move {
            loop {
                tokio::time::sleep(every).await;
                let Some(core) = core.upgrade() else {
                    break;
                };
                core.woken();
                core.app.memory_short(MemoryLevel::Short as i32);
                core.flush();
            }
        });
    }

    /// Fake mode, for a run that is to be measured with a list of sites open
    /// (063): from the first thing a shell sends, the core opens the next
    /// address of its list every so often, as an address handed to a shell
    /// from outside is opened (031), by the runtime's own time. While there
    /// is no window to open one in, the next waits. When the last has been
    /// opened the timer stops; and with the core.
    fn open_the_addresses(self: &Rc<Self>) {
        let Some((every, mut addresses)) = self.opening.borrow_mut().take() else {
            return;
        };
        let core = Rc::downgrade(self);
        tokio::task::spawn_local(async move {
            while !addresses.is_empty() {
                tokio::time::sleep(every).await;
                let Some(core) = core.upgrade() else {
                    break;
                };
                core.woken();
                let Some(window) = core.app.window_for_outside() else {
                    continue;
                };
                let Some(url) = addresses.pop_front() else {
                    break;
                };
                // The tab is open, and going where it goes, before this
                // returns: what is left is the wait for its page, which holds
                // up nothing here.
                let loading = core.app.open_from_outside(window, url);
                core.flush();
                let this = Rc::clone(&core);
                tokio::task::spawn_local(async move {
                    let _ = CatchUnwind::new(loading).await;
                    this.flush();
                });
            }
        });
    }

    /// Sets the look for tabs to put to sleep going (053), when some tab is
    /// out of sight and it is not going already: as often as the app looks,
    /// by the runtime's own time and no clock. It stops when no tab is out
    /// of sight any longer, and with the core.
    fn watch_for_sleepers(self: &Rc<Self>) {
        if self.sleeping.get() || !self.app.could_sleep() {
            return;
        }
        self.sleeping.set(true);
        let core = Rc::downgrade(self);
        let every = self.app.sleep_look_every();
        tokio::task::spawn_local(async move {
            loop {
                tokio::time::sleep(every).await;
                let Some(core) = core.upgrade() else {
                    break;
                };
                core.woken();
                if !core.app.could_sleep() {
                    core.sleeping.set(false);
                    break;
                }
                core.app.sleep_idle_tabs();
                core.flush();
            }
        });
    }

    /// Publishes a snapshot of every subscribed model that changed since the
    /// last call. Changes that arrived together leave as one snapshot.
    pub fn flush(&self) {
        // What waits for plugins that run on the core's thread runs now
        // (114 §3.3), and what they show is said before what they changed is
        // published.
        for event in self.app.run_plugins_here() {
            self.send_event(event);
        }
        // A Preview that is a look no longer closes (100): its tab left the
        // front, slept, closed, or was sent somewhere.
        self.app.settle_previews();
        // And a Quick window whose tab is its own no more (101).
        self.app.settle_quick_windows();
        // A tab that has left the front is asked for its state (051), and a
        // tab that is gone has its state dropped.
        self.app.keep_states();
        // And a page whose tab is in sight no longer leaves full screen (112).
        self.app.leave_full_screen_out_of_sight();
        // A video goes into picture in picture as its tab is left, and comes
        // back as it is shown again (111).
        self.app.ask_pictures();
        // No more tabs are alive than the device can hold (054): one that
        // has just come alive may have put another to sleep.
        self.app.sleep_over_the_limit();
        // What is published is what is kept: the session is written here,
        // when it has changed (009).
        self.app.persist();
        // And a Space that no window shows, with nothing alive, is put away
        // (061): written, it is the store's to keep.
        self.app.put_away_idle_spaces();
        // Whoever answers the fast path is told which web view is whose
        // (067), when that is not what it was last told: a web view a page
        // opened, or one that has gone.
        self.app.tell_guard_switches();
        let closed = self.app.take_closed();
        let ended = self.app.take_ended();
        let dirty = self.app.take_dirty();
        let mut publishing = Vec::new();
        {
            let mut subscriptions = self.subscriptions.borrow_mut();
            // A Quick window the core closed itself (101) is said to be,
            // last: its subscribers close what they draw of it.
            for (id, subscription) in subscriptions.iter() {
                if ended.contains(&subscription.window) {
                    publishing.push((
                        *id,
                        Some(WindowSnapshot {
                            window_id: subscription.window.get(),
                            closed: true,
                            ..WindowSnapshot::default()
                        }),
                    ));
                }
            }
            subscriptions.retain(|_, subscription| !closed.contains(&subscription.window));
            for (id, subscription) in subscriptions.iter_mut() {
                if !dirty.contains(&subscription.window) {
                    continue;
                }
                let now = self.app.window_snapshot(subscription.window);
                if now.is_some() && now != subscription.last {
                    subscription.last.clone_from(&now);
                    publishing.push((*id, now));
                }
            }
        }
        // The borrow is released first: an outbox is free to do anything.
        for (id, window) in publishing {
            self.send_event(event::Kind::Snapshot(Snapshot {
                subscription_id: id,
                model: window.map(snapshot::Model::Window),
            }));
        }
    }

    /// How many host requests wait for the shell's answer.
    #[must_use]
    pub fn pending_host_requests(&self) -> usize {
        self.bridge.pending()
    }

    fn request(self: &Rc<Self>, id: u64, kind: Option<request::Kind>) {
        let Some(kind) = kind else {
            return self.respond(id, Err(AppError::new("request.empty")));
        };
        let begun = catch_unwind(AssertUnwindSafe(|| self.begin(id, kind)));
        let answer = match begun {
            // Answered in line.
            Ok(None) => return,
            Ok(Some(answer)) => answer,
            Err(_) => return self.respond(id, Err(AppError::new("core.panic"))),
        };
        let this = Rc::clone(self);
        tokio::task::spawn_local(async move {
            let result = CatchUnwind::new(answer)
                .await
                .unwrap_or_else(|_| Err(AppError::new("core.panic")));
            this.respond(id, result);
            this.flush();
            // A plugin's command may have started the plugins' thread (114):
            // what it says is listened to from now on.
            this.listen_to_plugins();
            // A Space may have been given a time, or the store have had one
            // from the start (049): a shell's first request sets the look
            // going.
            this.watch_for_tidying();
            // And a list may have been added, or the store have had one
            // (081): the same.
            this.watch_for_lists();
        });
    }

    /// Sets the look for lists to fetch going (081), when some list is on
    /// and it is not going already: a little after it is set going, and then
    /// once every [`LISTS_LOOK_EVERY`], by the runtime's own time; which
    /// list is due is by the core's clock. It stops when no list is on any
    /// longer, and with the core.
    fn watch_for_lists(self: &Rc<Self>) {
        if self.listing.get() || !self.app.fetches_lists() {
            return;
        }
        self.listing.set(true);
        let core = Rc::downgrade(self);
        tokio::task::spawn_local(async move {
            let mut wait = LISTS_FIRST_LOOK;
            loop {
                tokio::time::sleep(wait).await;
                wait = LISTS_LOOK_EVERY;
                let Some(core) = core.upgrade() else {
                    break;
                };
                core.woken();
                if !core.app.fetches_lists() {
                    core.listing.set(false);
                    break;
                }
                core.app.fetch_due_lists();
                core.flush();
            }
        });
    }

    /// Listens to the plugins' thread (114), once it has been started: what
    /// a plugin says is taken by the app on the core's thread, as it comes,
    /// and what follows is published. With nothing said, nothing wakes. It
    /// stops with the core.
    fn listen_to_plugins(self: &Rc<Self>) {
        let Some(mut said) = self.app.take_plugins_said() else {
            return;
        };
        let core = Rc::downgrade(self);
        tokio::task::spawn_local(async move {
            while let Some(one) = said.recv().await {
                let Some(core) = core.upgrade() else {
                    break;
                };
                core.woken();
                for event in core.app.plugin_said(one) {
                    core.send_event(event);
                }
                core.flush();
            }
        });
    }

    /// Sets the look for tabs to tidy going (049), when some Space is tidied
    /// and it is not going already: once every [`TIDY_LOOK_EVERY`], by the
    /// core's own clock, and what it tidies is published as any change is.
    /// It stops when no Space is tidied any longer, and with the core.
    fn watch_for_tidying(self: &Rc<Self>) {
        if self.tidying.get() || !self.app.tidies() {
            return;
        }
        self.tidying.set(true);
        let core = Rc::downgrade(self);
        tokio::task::spawn_local(async move {
            loop {
                tokio::time::sleep(TIDY_LOOK_EVERY).await;
                let Some(core) = core.upgrade() else {
                    break;
                };
                core.woken();
                if !core.app.tidies() {
                    core.tidying.set(false);
                    break;
                }
                core.app.tidy();
                core.flush();
            }
        });
    }

    /// Starts a request. What it changes in the models has changed when this
    /// returns. `None` when it was answered in line; otherwise the wait for
    /// its answer.
    fn begin(&self, id: u64, kind: request::Kind) -> Option<AppFuture> {
        match kind {
            request::Kind::EngineEvent(event) => {
                self.app.notify(event);
                self.respond(id, Ok(response::Kind::Ack(Ack {})));
                None
            }
            request::Kind::Subscribe(subscribe) => {
                self.subscribe(id, &subscribe);
                None
            }
            request::Kind::Unsubscribe(Unsubscribe { subscription_id }) => {
                self.subscriptions.borrow_mut().remove(&subscription_id);
                self.respond(id, Ok(response::Kind::Ack(Ack {})));
                None
            }
            request::Kind::Ping(ping) => Some(self.ping(ping)),
            other => Some(self.app.request(other)),
        }
    }

    /// Answers `Subscribed`, then sends the model's first snapshot: in that
    /// order, so a shell knows the subscription before it hears from it.
    fn subscribe(&self, id: u64, subscribe: &Subscribe) {
        let Some(subscribe::Topic::Window(topic)) = &subscribe.topic else {
            return self.respond(id, Err(AppError::new("subscribe.no_topic").field("topic")));
        };
        let window = WindowId(topic.window_id);
        let Some(snapshot) = self.app.window_snapshot(window) else {
            return self.respond(id, Err(AppError::new("window.unknown").field("window_id")));
        };
        let subscription_id = self.next_subscription.get();
        self.next_subscription
            .set(subscription_id.saturating_add(1));
        self.subscriptions.borrow_mut().insert(
            subscription_id,
            Subscription {
                window,
                last: Some(snapshot.clone()),
            },
        );
        // A Quick window a Quick window's page opened (101) is drawn now.
        self.app.subscribed_to(window);
        self.respond(
            id,
            Ok(response::Kind::Subscribed(Subscribed { subscription_id })),
        );
        self.send_event(event::Kind::Snapshot(Snapshot {
            subscription_id,
            model: Some(snapshot::Model::Window(snapshot)),
        }));
    }

    fn ping(&self, ping: Ping) -> AppFuture {
        if ping.panic && self.fake {
            panic_for_test();
        }
        if ping.payload.len() > MAX_PING_PAYLOAD {
            return Box::pin(std::future::ready(Err(AppError::new(
                "ping.payload_too_large",
            )
            .field("payload"))));
        }
        if !ping.via_host {
            return Box::pin(std::future::ready(Ok(pong(ping.payload, false))));
        }
        let asked = self.bridge.request(host_request::Kind::Ping(HostPing {
            payload: ping.payload,
        }));
        Box::pin(async move {
            match asked.await? {
                host_response::Kind::Pong(answer) => Ok(pong(answer.payload, true)),
                // The bridge passes on only a HostPong for a HostPing.
                _ => Err(AppError::new("host.wrong_answer")),
            }
        })
    }

    /// Sends a request's answer. A notification (id 0) gets none.
    fn respond(&self, id: u64, result: Result<response::Kind, AppError>) {
        if id == 0 {
            return;
        }
        let kind = result.unwrap_or_else(|error| response::Kind::Error(error.into_proto()));
        (self.outbox)(Envelope {
            id,
            body: Some(envelope::Body::Response(Response { kind: Some(kind) })),
        });
    }

    fn send_event(&self, kind: event::Kind) {
        (self.outbox)(Envelope {
            id: 0,
            body: Some(envelope::Body::Event(Event { kind: Some(kind) })),
        });
    }
}

fn pong(payload: Vec<u8>, via_host: bool) -> response::Kind {
    response::Kind::Pong(Pong {
        payload,
        via_host,
        core_version: CORE_VERSION.to_owned(),
        contract_major: CONTRACT_MAJOR,
        contract_minor: CONTRACT_MINOR,
    })
}

/// `Ping.panic`, the panic fence's test hook.
#[allow(clippy::panic, reason = "the contract's test hook for the panic fence")]
fn panic_for_test() {
    panic!("Ping.panic: the panic fence's test hook");
}
