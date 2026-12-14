//! A runtime for each plugin that has run lately, and its events
//! (114 §3.2): what the host does with each message, wherever it runs.
//!
//! An event is a command run. It starts with its handler, and goes on while
//! the plugin waits for an answer of the core's; its code runs in stretches,
//! one as it starts and one for each answer, and each stretch ends with the
//! jobs its promises left. A stretch longer than its limit, a call of the
//! API past the event's limit, or an event longer than its own, is stopped,
//! and its plugin's runtime is dropped: the next event starts the plugin
//! afresh. So is a runtime whose script or handler threw, and nothing
//! caught.
//!
//! **What a runtime holds is let go before the runtime.** A value of a
//! runtime's that the host keeps (a promise's functions, the prelude's
//! `run`) is let go first; QuickJS stops the process when a runtime is
//! freed with any of its values still held. And no function the host gives a
//! plugin holds a context: it is handed one with each call.

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

use rquickjs::promise::PromiseState;
use rquickjs::{
    CatchResultExt, CaughtError, Context, Ctx, Exception, Function, Object, Persistent, Promise,
    Runtime, Value,
};

use crate::{
    Answer, Ask, Code, FromHost, Limits, MOST_TOAST_CHARACTERS, Outcome, Tab, ToHost, code,
};

/// The API, made in each runtime before the plugin's script: `webtiger` and
/// a silent `console`. It is handed the host's two functions and the
/// commands the manifest names, and gives back the function the host calls
/// a handler by.
const PRELUDE: &str = r#"(function (ask, toast, commands) {
  "use strict";
  const handlers = new Map();
  const freeze = Object.freeze;
  const webtiger = freeze({
    commands: freeze({
      on(id, handler) {
        if (typeof id !== "string" || !commands.includes(id)) {
          throw new TypeError("not a command of this plugin's: " + String(id));
        }
        if (typeof handler !== "function") {
          throw new TypeError("a command's handler is a function");
        }
        handlers.set(id, handler);
      },
    }),
    tabs: freeze({
      active() {
        return ask("tabs.active");
      },
    }),
    ui: freeze({
      toast(text) {
        toast(String(text).slice(0, 400));
      },
    }),
  });
  Object.defineProperty(globalThis, "webtiger", { value: webtiger });
  const quiet = () => undefined;
  globalThis.console = freeze({ log: quiet, info: quiet, warn: quiet, error: quiet, debug: quiet });
  return function run(id) {
    const handler = handlers.get(id);
    return handler === undefined ? undefined : handler();
  };
})"#;

/// The runtimes of the plugins that have run lately, and their events.
pub struct Runner {
    limits: Limits,
    plugins: BTreeMap<String, Live>,
    /// The plugin of each event that is going.
    events: BTreeMap<u64, String>,
    next_ask: u64,
}

impl Runner {
    #[must_use]
    pub fn new(limits: Limits) -> Runner {
        Runner {
            limits,
            plugins: BTreeMap::new(),
            events: BTreeMap::new(),
            next_ask: 1,
        }
    }

    /// Does what the core says, at `now`; what the plugins say back, in
    /// order.
    pub fn handle(&mut self, message: ToHost, now: Instant) -> Vec<FromHost> {
        let mut said = Vec::new();
        match message {
            ToHost::Run {
                event,
                plugin,
                command,
            } => self.run(event, &plugin, &command, now, &mut said),
            ToHost::Answer { event, ask, answer } => {
                self.answer(event, ask, answer, now, &mut said);
            }
            ToHost::Drop { plugin } => self.end(&plugin, None, &mut said),
        }
        said
    }

    /// Ends what is past its time at `now`: an event longer than its limit,
    /// its plugin's runtime with it; a runtime without an event for longer
    /// than its own.
    pub fn tick(&mut self, now: Instant) -> Vec<FromHost> {
        let mut said = Vec::new();
        let late: Vec<(String, u64)> = self
            .plugins
            .iter()
            .flat_map(|(id, live)| {
                live.events
                    .iter()
                    .filter(|(_, event)| {
                        now.saturating_duration_since(event.started) >= self.limits.event
                    })
                    .map(|(event, _)| (id.clone(), *event))
            })
            .collect();
        for (id, event) in late {
            if self.events.contains_key(&event) {
                self.end(&id, Some((event, code::TOO_LONG)), &mut said);
            }
        }
        let idle = self.limits.idle;
        self.plugins.retain(|_, live| {
            !live.events.is_empty() || now.saturating_duration_since(live.last) < idle
        });
        said
    }

    /// When [`Runner::tick`] has something to end next; `None` while no
    /// runtime is alive.
    #[must_use]
    pub fn next_deadline(&self) -> Option<Instant> {
        self.plugins
            .values()
            .filter_map(|live| {
                if live.events.is_empty() {
                    live.last.checked_add(self.limits.idle)
                } else {
                    live.events
                        .values()
                        .filter_map(|event| event.started.checked_add(self.limits.event))
                        .min()
                }
            })
            .min()
    }

    /// How many runtimes are alive.
    #[must_use]
    pub fn alive(&self) -> usize {
        self.plugins.len()
    }

    fn run(
        &mut self,
        event: u64,
        plugin: &Arc<Code>,
        command: &str,
        now: Instant,
        said: &mut Vec<FromHost>,
    ) {
        if self.events.contains_key(&event) {
            return;
        }
        let stale = self
            .plugins
            .get(&plugin.id)
            .is_some_and(|live| !Arc::ptr_eq(&live.code, plugin) && *live.code != **plugin);
        if stale {
            self.end(&plugin.id, None, said);
        }
        let made = !self.plugins.contains_key(&plugin.id);
        if made {
            match Live::make(&self.limits, Arc::clone(plugin), now) {
                Ok(live) => {
                    self.plugins.insert(plugin.id.clone(), live);
                }
                Err(went_wrong) => {
                    said.push(FromHost::Ended {
                        event,
                        outcome: Outcome::WentWrong(went_wrong),
                    });
                    return;
                }
            }
        }
        let Some(live) = self.plugins.get_mut(&plugin.id) else {
            return;
        };
        live.events.insert(event, Event::new(now));
        self.events.insert(event, plugin.id.clone());
        if made {
            let script = Arc::clone(&live.code);
            let ran = live.stretch(event, self.limits.first_run, now, |ctx| {
                ctx.eval::<(), _>(script.script.as_str())
            });
            if !self.after(&plugin.id, event, ran.map(|()| None), false, said) {
                return;
            }
        }
        let Some(live) = self.plugins.get_mut(&plugin.id) else {
            return;
        };
        let Some(run) = live.run.clone() else {
            return;
        };
        let ran = live.stretch(event, self.limits.stretch, now, |ctx| {
            let returned: Value<'_> = run.restore(ctx)?.call((command,))?;
            Ok(returned
                .into_promise()
                .map(|promise| Persistent::save(ctx, promise)))
        });
        self.after(&plugin.id, event, ran, true, said);
    }

    fn answer(
        &mut self,
        event: u64,
        ask: u64,
        answer: Answer,
        now: Instant,
        said: &mut Vec<FromHost>,
    ) {
        let Some(id) = self.events.get(&event).cloned() else {
            return;
        };
        let Some(live) = self.plugins.get_mut(&id) else {
            return;
        };
        let Some((resolve, reject)) = live
            .events
            .get_mut(&event)
            .and_then(|going| going.asks.remove(&ask))
        else {
            return;
        };
        let ran = live.stretch(event, self.limits.stretch, now, |ctx| {
            match answer {
                Answer::Tab(tab) => {
                    let tab = tab_value(ctx, tab)?;
                    resolve.restore(ctx)?.call::<_, ()>((tab,))?;
                }
                Answer::Refused(refused) => {
                    let error = Exception::from_message(ctx.clone(), refused)?;
                    reject.restore(ctx)?.call::<_, ()>((error,))?;
                }
            }
            Ok(())
        });
        self.after(&id, event, ran.map(|()| None), true, said);
    }

    /// What follows a stretch of event `event`'s: what it said is handed
    /// on, and the event ends where it went wrong, or, where `may_end`,
    /// where it waits for nothing more. `ran` is the handler's promise where
    /// the stretch called the handler. Whether the event is still going.
    fn after(
        &mut self,
        id: &str,
        event: u64,
        ran: Result<Option<Persistent<Promise<'static>>>, &'static str>,
        may_end: bool,
        said: &mut Vec<FromHost>,
    ) -> bool {
        let Some(live) = self.plugins.get_mut(id) else {
            return false;
        };
        let out: Vec<Said> = live.shared.said.borrow_mut().drain(..).collect();
        let calls = live.shared.calls.get();
        let Some(going) = live.events.get_mut(&event) else {
            return false;
        };
        going.calls = calls;
        let went_wrong = ran.as_ref().err().copied();
        for one in out {
            match one {
                Said::Toast(text) => {
                    if going.toasts < self.limits.toasts {
                        going.toasts = going.toasts.saturating_add(1);
                        said.push(FromHost::Toast { event, text });
                    }
                }
                Said::Ask {
                    what,
                    resolve,
                    reject,
                } => {
                    if went_wrong.is_none() {
                        let ask = self.next_ask;
                        self.next_ask = self.next_ask.saturating_add(1);
                        going.asks.insert(ask, (resolve, reject));
                        said.push(FromHost::Ask { event, ask, what });
                    }
                }
            }
        }
        if let Ok(Some(result)) = ran {
            going.result = Some(result);
        }
        let refused = match &going.result {
            Some(result) => {
                let result = result.clone();
                live.context
                    .with(|ctx| result.restore(&ctx).map(|promise| promise.state()))
                    .is_ok_and(|state| state == PromiseState::Rejected)
            }
            None => false,
        };
        let waits = !going.asks.is_empty();
        match went_wrong.or(refused.then_some(code::SCRIPT)) {
            Some(went_wrong) => {
                self.end(id, Some((event, went_wrong)), said);
                false
            }
            None if waits || !may_end => true,
            None => {
                live.events.remove(&event);
                self.events.remove(&event);
                said.push(FromHost::Ended {
                    event,
                    outcome: Outcome::Done,
                });
                false
            }
        }
    }

    /// Drops plugin `id`'s runtime and ends its events: `went_wrong`'s event
    /// with what went wrong, the others as dropped.
    fn end(&mut self, id: &str, went_wrong: Option<(u64, &'static str)>, said: &mut Vec<FromHost>) {
        let Some(live) = self.plugins.remove(id) else {
            return;
        };
        for event in live.events.keys() {
            self.events.remove(event);
            let outcome = match went_wrong {
                Some((wrong, code)) if wrong == *event => Outcome::WentWrong(code),
                _ => Outcome::Dropped,
            };
            said.push(FromHost::Ended {
                event: *event,
                outcome,
            });
        }
    }
}

/// A plugin's runtime, alive.
struct Live {
    /// Its events that are going: let go first, with what they hold of the
    /// runtime's (see [`Live`]'s `Drop`).
    events: BTreeMap<u64, Event>,
    /// The prelude's `run`.
    run: Option<Persistent<Function<'static>>>,
    shared: Rc<Shared>,
    code: Arc<Code>,
    /// When it last ran, or an event of its ended.
    last: Instant,
    context: Context,
    // Kept for its limits and its interrupt handler; the context holds it too.
    _runtime: Runtime,
}

impl Drop for Live {
    fn drop(&mut self) {
        // Every value of the runtime's the host holds goes before the
        // runtime does (see the module's notes).
        self.events.clear();
        self.run = None;
        self.shared.said.borrow_mut().clear();
    }
}

impl Live {
    /// A runtime for `code`, with the API made in it; its script is not run
    /// yet.
    fn make(limits: &Limits, code: Arc<Code>, now: Instant) -> Result<Live, &'static str> {
        let runtime = Runtime::new().map_err(|_| code::MEMORY)?;
        runtime.set_memory_limit(limits.memory);
        runtime.set_max_stack_size(limits.stack);
        let shared = Rc::new(Shared {
            deadline: Cell::new(None),
            stopped: Cell::new(None),
            calls: Cell::new(0),
            most_calls: limits.calls,
            said: RefCell::new(Vec::new()),
        });
        let watching = Rc::clone(&shared);
        runtime.set_interrupt_handler(Some(Box::new(move || watching.interrupt())));
        let context = Context::full(&runtime).map_err(|_| code::MEMORY)?;
        let mut live = Live {
            events: BTreeMap::new(),
            run: None,
            shared: Rc::clone(&shared),
            code: Arc::clone(&code),
            last: now,
            context,
            _runtime: runtime,
        };
        let run = live
            .context
            .with(|ctx| -> rquickjs::Result<Persistent<Function<'static>>> {
                let prelude: Function<'_> = ctx.eval(PRELUDE)?;
                let ask = ask_function(&ctx, Rc::clone(&shared))?;
                let toast = toast_function(&ctx, Rc::clone(&shared))?;
                let run: Function<'_> = prelude.call((ask, toast, code.commands.clone()))?;
                Ok(Persistent::save(&ctx, run))
            });
        live.run = Some(run.map_err(|_| code::MEMORY)?);
        Ok(live)
    }

    /// Runs `step` for event `event`, within `limit`, and then every job it
    /// leaves; what it gave back, or what went wrong.
    fn stretch<T>(
        &mut self,
        event: u64,
        limit: Duration,
        now: Instant,
        step: impl FnOnce(&Ctx<'_>) -> rquickjs::Result<T>,
    ) -> Result<T, &'static str> {
        self.last = now;
        let calls = self.events.get(&event).map_or(0, |going| going.calls);
        let shared = &self.shared;
        shared.stopped.set(None);
        shared.calls.set(calls);
        shared.deadline.set(Instant::now().checked_add(limit));
        let ran = self.context.with(|ctx| {
            let done = step(&ctx)
                .catch(&ctx)
                .map_err(|caught| went_wrong(&caught))?;
            run_jobs(&ctx).map_err(|caught| went_wrong(&caught))?;
            Ok(done)
        });
        shared.deadline.set(None);
        match shared.stopped.take() {
            Some(stopped) => Err(stopped),
            None => ran,
        }
    }
}

/// What a runtime's functions and its interrupt handler share with the host.
struct Shared {
    /// When the stretch that runs is to be stopped.
    deadline: Cell<Option<Instant>>,
    /// Why it was stopped, once it was: too long, or too many calls.
    stopped: Cell<Option<&'static str>>,
    /// The calls of the API the event that runs has made.
    calls: Cell<u32>,
    most_calls: u32,
    /// What the stretch that runs said, in order.
    said: RefCell<Vec<Said>>,
}

impl Shared {
    /// QuickJS asks this every so often as code runs: `true` stops it, with
    /// an error nothing in the script can catch.
    fn interrupt(&self) -> bool {
        if self.stopped.get().is_some() {
            return true;
        }
        match self.deadline.get() {
            Some(deadline) if Instant::now() >= deadline => {
                self.stopped.set(Some(code::TOO_LONG));
                true
            }
            _ => false,
        }
    }

    /// Counts a call of the API: past the limit, the event is to be stopped.
    fn call(&self, ctx: &Ctx<'_>) -> rquickjs::Result<()> {
        let calls = self.calls.get().saturating_add(1);
        self.calls.set(calls);
        if calls > self.most_calls {
            if self.stopped.get().is_none() {
                self.stopped.set(Some(code::TOO_MANY_CALLS));
            }
            return Err(Exception::throw_internal(ctx, "too many calls"));
        }
        Ok(())
    }
}

/// Something a plugin said in a stretch.
enum Said {
    Ask {
        what: Ask,
        resolve: Persistent<Function<'static>>,
        reject: Persistent<Function<'static>>,
    },
    Toast(String),
}

/// An event that is going.
struct Event {
    started: Instant,
    calls: u32,
    toasts: u32,
    /// What it waits on the core for, by the host's number for each: the
    /// functions that settle each's promise.
    asks: BTreeMap<u64, (Persistent<Function<'static>>, Persistent<Function<'static>>)>,
    /// What its handler gave back, where that was a promise.
    result: Option<Persistent<Promise<'static>>>,
}

impl Event {
    fn new(now: Instant) -> Event {
        Event {
            started: now,
            calls: 0,
            toasts: 0,
            asks: BTreeMap::new(),
            result: None,
        }
    }
}

/// `ask(kind)`: a promise the core settles, kept with what was asked.
fn ask_function<'js>(ctx: &Ctx<'js>, shared: Rc<Shared>) -> rquickjs::Result<Function<'js>> {
    // The context is a parameter, never kept: a function in the runtime's
    // own heap that held one would keep it alive for ever.
    Function::new(
        ctx.clone(),
        move |ctx: Ctx<'js>, kind: String| -> rquickjs::Result<Promise<'js>> {
            shared.call(&ctx)?;
            let what = match kind.as_str() {
                "tabs.active" => Ask::ActiveTab,
                _ => return Err(Exception::throw_type(&ctx, "not something a plugin asks")),
            };
            let (promise, resolve, reject) = Promise::new(&ctx)?;
            shared.said.borrow_mut().push(Said::Ask {
                what,
                resolve: Persistent::save(&ctx, resolve),
                reject: Persistent::save(&ctx, reject),
            });
            Ok(promise)
        },
    )
}

/// `toast(text)`: shown to the person, cut to its length.
fn toast_function<'js>(ctx: &Ctx<'js>, shared: Rc<Shared>) -> rquickjs::Result<Function<'js>> {
    Function::new(
        ctx.clone(),
        move |ctx: Ctx<'js>, text: rquickjs::String<'js>| -> rquickjs::Result<()> {
            shared.call(&ctx)?;
            let text: String = text
                .to_string_lossy()?
                .chars()
                .take(MOST_TOAST_CHARACTERS)
                .collect();
            shared.said.borrow_mut().push(Said::Toast(text));
            Ok(())
        },
    )
}

/// A tab as a plugin sees it: `{ id, title, address }`, or `null`.
fn tab_value<'js>(ctx: &Ctx<'js>, tab: Option<Tab>) -> rquickjs::Result<Value<'js>> {
    let Some(tab) = tab else {
        return Ok(Value::new_null(ctx.clone()));
    };
    let object = Object::new(ctx.clone())?;
    // Ids are counted from one, far below where a number of JavaScript's
    // stops being exact.
    #[allow(clippy::cast_precision_loss, reason = "ids are far below 2^53")]
    object.set("id", tab.id as f64)?;
    object.set("title", tab.title)?;
    object.set("address", tab.address)?;
    Ok(object.into_value())
}

/// Runs every job the stretch's promises left, by waiting on a promise that
/// nothing settles until QuickJS says there is nothing left to run.
fn run_jobs<'js>(ctx: &Ctx<'js>) -> Result<(), CaughtError<'js>> {
    let (never, _resolve, _reject) = Promise::new(ctx).catch(ctx)?;
    match never.finish::<Value<'_>>().catch(ctx) {
        Ok(_) | Err(CaughtError::Error(rquickjs::Error::WouldBlock)) => Ok(()),
        Err(caught) => Err(caught),
    }
}

/// What a stretch's error says went wrong. Its stopping, for time or calls,
/// is the host's to say ([`Shared`]); the rest is memory or the script's.
fn went_wrong(caught: &CaughtError<'_>) -> &'static str {
    match caught {
        CaughtError::Exception(exception) => match exception.message().as_deref() {
            Some("out of memory" | "Maximum call stack size exceeded") => code::MEMORY,
            _ => code::SCRIPT,
        },
        CaughtError::Error(rquickjs::Error::Allocation) => code::MEMORY,
        CaughtError::Error(_) | CaughtError::Value(_) => code::SCRIPT,
    }
}
