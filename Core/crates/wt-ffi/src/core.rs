//! A running core: one thread, a current-thread tokio runtime on it, and
//! `wt-app`'s dispatcher inside. Envelopes arrive through a channel; when the
//! channel is empty the thread sleeps. An idle core has no timer and wakes
//! for nothing (000 §7).

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::rc::Rc;
use std::sync::mpsc::sync_channel;
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::{JoinHandle, ThreadId};

use arc_swap::ArcSwap;
use prost::Message as _;
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};
use wt_app::{Dispatcher, Outbox};
use wt_core::{GuardSwitches, WebViewId};
use wt_guard::{Guard, MOST_BYTES_A_PART, MOST_RULES_A_PART, RuleCount, RuleLists};
use wt_proto::v1::{CoreConfig, Envelope, GuardRuleList, TestMode};

use crate::refused::Refused;
use crate::{SinkTarget, Status};

enum Message {
    Envelope(Box<Envelope>),
    Stop,
}

pub(crate) struct Core {
    sender: UnboundedSender<Message>,
    thread: Mutex<Option<JoinHandle<()>>>,
    thread_id: ThreadId,
}

impl Core {
    /// Starts the core's thread and waits until the dispatcher is up or has
    /// refused. A refusal's code is the caller's to deliver. `guard` is
    /// where the core's thread puts the blocker of the rules in force (066):
    /// the one of the start's rules is there when this returns.
    pub(crate) fn start(
        config: CoreConfig,
        target: SinkTarget,
        guard: Arc<ArcSwap<Guard>>,
        switches: Arc<ArcSwap<GuardSwitches>>,
        refused: Arc<Refused>,
    ) -> Result<Core, &'static str> {
        let (sender, receiver) = unbounded_channel();
        let (started, starting) = sync_channel::<Result<(), &'static str>>(1);
        let thread = std::thread::Builder::new()
            .name("wt-core".to_owned())
            .spawn(move || {
                let ran = catch_unwind(AssertUnwindSafe(|| {
                    run(
                        &config, target, receiver, &started, guard, switches, refused,
                    );
                }));
                if ran.is_err() {
                    // Before the dispatcher was up: the starter hears of it.
                    // After: the shell does.
                    if started.try_send(Err("core.panic")).is_err() {
                        target.refuse("core.panic");
                    }
                }
            })
            .map_err(|_| "start.thread_failed")?;
        match starting.recv() {
            Ok(Ok(())) => Ok(Core {
                sender,
                thread_id: thread.thread().id(),
                thread: Mutex::new(Some(thread)),
            }),
            Ok(Err(code)) => {
                let _ = thread.join();
                Err(code)
            }
            Err(_) => {
                let _ = thread.join();
                Err("core.panic")
            }
        }
    }

    pub(crate) fn send(&self, envelope: Envelope) -> Status {
        match self.sender.send(Message::Envelope(Box::new(envelope))) {
            Ok(()) => Status::Ok,
            // The thread has ended: the core is as good as stopped.
            Err(_) => Status::UnknownCore,
        }
    }

    /// Whether the caller is the core's own thread: inside the sink.
    pub(crate) fn is_core_thread(&self) -> bool {
        std::thread::current().id() == self.thread_id
    }

    /// Asks the thread to end and waits for it. The sink is not called once
    /// this returns.
    pub(crate) fn stop(&self) {
        let _ = self.sender.send(Message::Stop);
        let thread = self
            .thread
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take();
        if let Some(thread) = thread {
            let _ = thread.join();
        }
    }
}

/// The core's thread.
fn run(
    config: &CoreConfig,
    target: SinkTarget,
    mut receiver: UnboundedReceiver<Message>,
    started: &std::sync::mpsc::SyncSender<Result<(), &'static str>>,
    guard: Arc<ArcSwap<Guard>>,
    switches: Arc<ArcSwap<GuardSwitches>>,
    refused: Arc<Refused>,
) {
    let Ok(runtime) = tokio::runtime::Builder::new_current_thread()
        .enable_time()
        .build()
    else {
        let _ = started.send(Err("start.runtime"));
        return;
    };
    let outbox: Outbox = Rc::new(move |envelope: Envelope| {
        target.deliver(&envelope.encode_to_vec());
    });
    let dispatcher = match Dispatcher::start(config, outbox) {
        Ok(dispatcher) => dispatcher,
        Err(error) => {
            let _ = started.send(Err(start_code(error.code())));
            return;
        }
    };
    // The blocker of the rules in force (066): made here, on the core's own
    // thread and off the fast path, and put in the old one's place at a
    // stroke. Now, for the rules the core starts with; and each time they are
    // set, before the request that set them is answered.
    dispatcher.on_guard_rules(Rc::new(move |lists: &[String], rules: &str| {
        guard.store(Arc::new(Guard::of(
            lists.iter().map(String::as_str),
            [rules],
        )));
    }));
    // The same rules as the list an engine reads by itself (076), for a
    // shell that has such an engine: made here too, when the core is about
    // to hand one over, and kept by nobody.
    // (Fake mode: as few rules to a part as a suite says, for one that must
    // see a list in several parts.)
    let most_rules_a_part = config
        .fake
        .as_ref()
        .filter(|_| config.test_mode() == TestMode::Fake)
        .and_then(|fake| usize::try_from(fake.guard_rules_a_part).ok())
        .filter(|most| *most > 0)
        .unwrap_or(MOST_RULES_A_PART);
    dispatcher.on_guard_rule_list(Rc::new(move |lists: &[String], rules: &str| {
        // In parts (081): each within what a message carries and the engine
        // takes. With nothing a list can say, one part that says so.
        let made = RuleLists::of_rules_within(
            lists.iter().map(String::as_str).chain([rules]),
            most_rules_a_part,
            MOST_BYTES_A_PART,
        );
        let parts = u32::try_from(made.parts.len()).unwrap_or(u32::MAX);
        if made.parts.is_empty() {
            return vec![GuardRuleList {
                kept: made.kept,
                left_out: made.left_out,
                ..GuardRuleList::default()
            }];
        }
        made.parts
            .into_iter()
            .zip(1_u32..)
            .map(|(list, part)| GuardRuleList {
                name: list.name,
                rules: list.rules,
                kept: made.kept,
                left_out: made.left_out,
                part,
                parts,
            })
            .collect()
    }));
    // And the count of them the page of a person's rules shows (079): by the
    // blocker's own reading, for the engine the shell has.
    dispatcher.on_guard_rules_counted(Rc::new(|rules: &str, as_a_list: bool, of_a_list: bool| {
        let count = if of_a_list {
            RuleCount::of_a_list(rules, as_a_list)
        } else {
            RuleCount::of_rules(rules, as_a_list)
        };
        (count.in_force, count.unused)
    }));
    // And the reader of a file that is to be made into Spaces (085): the
    // portable file's own, whose JSON nothing else here reads.
    dispatcher.on_import_read(Rc::new(crate::import::read));
    // And Guard's switches, with which web view is whose (067): the same
    // way. The switches the core starts with are in place before a shell is
    // told it has started; a web view is known here before the shell is
    // asked to make it.
    // What the fast path counts of what was refused (083) is read here,
    // when a shell asks; and a web view that has gone gives its count up
    // when the core says which web views there are.
    let counts = Arc::clone(&refused);
    dispatcher.on_guard_refused(Rc::new(move |web_view: WebViewId| counts.of(web_view.0)));
    dispatcher.on_guard_switches(Rc::new(move |now: &GuardSwitches| {
        switches.store(Arc::new(now.clone()));
        refused.keep_only(|web_view| now.web_views.contains_key(&WebViewId(web_view)));
    }));
    let _ = started.send(Ok(()));

    let local = tokio::task::LocalSet::new();
    local.block_on(&runtime, async move {
        while let Some(first) = receiver.recv().await {
            // Everything that has already arrived is taken before anything is
            // published, so reports that came together leave as one snapshot.
            let mut next = Some(first);
            let mut stopping = false;
            while let Some(message) = next {
                match message {
                    Message::Envelope(envelope) => dispatcher.accept(*envelope),
                    Message::Stop => {
                        stopping = true;
                        break;
                    }
                }
                next = receiver.try_recv().ok();
            }
            if stopping {
                break;
            }
            // What waited on an answer that has come runs before anything is
            // published: what it changed leaves with the rest, and not only
            // when the shell next sends something.
            tokio::task::yield_now().await;
            dispatcher.flush();
        }
        // Leaving drops the dispatcher and, with the LocalSet, every request
        // still waiting on the shell.
    });
}

/// A start refusal's code as a `'static` string: the codes `wt-app` can
/// refuse with are known, and anything else is reported as a kind.
fn start_code(code: &str) -> &'static str {
    const KNOWN: [&str; 9] = [
        "start.contract_major",
        "start.no_engine",
        "start.data_dir",
        "start.random",
        "store.open",
        "store.migrate",
        "store.newer",
        "store.query",
        "store.corrupt",
    ];
    KNOWN
        .into_iter()
        .find(|known| *known == code)
        .unwrap_or("start.failed")
}
