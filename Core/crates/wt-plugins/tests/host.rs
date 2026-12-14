//! The plugin host (114 §3.2, §3.4): a plugin's command run, what it asks
//! answered, what it shows handed on, and every limit it runs within, held;
//! by the runner, as the core's tests run it, and on the plugins' thread.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test's helpers fail the test the way its assertions do"
)]

use std::sync::Arc;
use std::sync::mpsc;
use std::time::{Duration, Instant};

use wt_plugins::{
    Answer, Ask, Code, FromHost, Host, Limits, MOST_TOAST_CHARACTERS, Outcome, Runner, Tab, ToHost,
    code,
};

fn plugin(script: &str, commands: &[&str]) -> Arc<Code> {
    Arc::new(Code {
        id: "com.example.test".to_owned(),
        script: script.to_owned(),
        commands: commands.iter().map(|&command| command.to_owned()).collect(),
    })
}

fn run(event: u64, plugin: &Arc<Code>, command: &str) -> ToHost {
    ToHost::Run {
        event,
        plugin: Arc::clone(plugin),
        command: command.to_owned(),
    }
}

fn toasts(said: &[FromHost]) -> Vec<String> {
    said.iter()
        .filter_map(|one| match one {
            FromHost::Toast { text, .. } => Some(text.clone()),
            _ => None,
        })
        .collect()
}

fn ended(said: &[FromHost], event: u64) -> Option<Outcome> {
    said.iter().find_map(|one| match one {
        FromHost::Ended {
            event: ended,
            outcome,
        } if *ended == event => Some(*outcome),
        _ => None,
    })
}

fn asks(said: &[FromHost]) -> Vec<(u64, u64, Ask)> {
    said.iter()
        .filter_map(|one| match one {
            FromHost::Ask { event, ask, what } => Some((*event, *ask, *what)),
            _ => None,
        })
        .collect()
}

fn landed() -> Tab {
    Tab {
        id: 7,
        title: "Landed".to_owned(),
        address: "https://shop.example.com/landed".to_owned(),
    }
}

const HELLO: &str = r#"
webtiger.commands.on("hello", async () => {
  const tab = await webtiger.tabs.active();
  webtiger.ui.toast(`Hello from ${tab.title} at ${tab.address} (${tab.id})`);
});
"#;

#[test]
fn a_command_asks_for_the_tab_in_front_and_shows_what_it_was_told() {
    let mut runner = Runner::new(Limits::default());
    let hello = plugin(HELLO, &["hello"]);
    let now = Instant::now();
    let said = runner.handle(run(1, &hello, "hello"), now);
    let asked = asks(&said);
    assert_eq!(asked.len(), 1, "{said:?}");
    assert_eq!((asked[0].0, asked[0].2), (1, Ask::ActiveTab));
    assert!(toasts(&said).is_empty());
    assert_eq!(ended(&said, 1), None, "it waits for the core's answer");
    assert_eq!(runner.alive(), 1);

    let said = runner.handle(
        ToHost::Answer {
            event: 1,
            ask: asked[0].1,
            answer: Answer::Tab(Some(landed())),
        },
        now,
    );
    assert_eq!(
        toasts(&said),
        ["Hello from Landed at https://shop.example.com/landed (7)"]
    );
    assert_eq!(ended(&said, 1), Some(Outcome::Done));
    assert_eq!(runner.alive(), 1, "the runtime is kept for the next event");
}

#[test]
fn a_command_that_asks_nothing_ends_at_once() {
    let mut runner = Runner::new(Limits::default());
    let wave = plugin(
        "webtiger.commands.on('wave', () => webtiger.ui.toast('Hi'));",
        &["wave"],
    );
    let said = runner.handle(run(1, &wave, "wave"), Instant::now());
    assert_eq!(toasts(&said), ["Hi"]);
    assert_eq!(ended(&said, 1), Some(Outcome::Done));
    assert_eq!(said.len(), 2);
}

#[test]
fn a_command_with_no_handler_does_nothing() {
    let mut runner = Runner::new(Limits::default());
    let quiet = plugin("", &["quiet"]);
    let said = runner.handle(run(1, &quiet, "quiet"), Instant::now());
    assert_eq!(
        said,
        [FromHost::Ended {
            event: 1,
            outcome: Outcome::Done
        }]
    );
}

#[test]
fn the_tab_in_front_may_be_none() {
    let mut runner = Runner::new(Limits::default());
    let ask = plugin(
        "webtiger.commands.on('ask', async () => webtiger.ui.toast(String(await webtiger.tabs.active())));",
        &["ask"],
    );
    let said = runner.handle(run(1, &ask, "ask"), Instant::now());
    let (_, id, _) = asks(&said)[0];
    let said = runner.handle(
        ToHost::Answer {
            event: 1,
            ask: id,
            answer: Answer::Tab(None),
        },
        Instant::now(),
    );
    assert_eq!(toasts(&said), ["null"]);
    assert_eq!(ended(&said, 1), Some(Outcome::Done));
}

#[test]
fn a_refused_ask_is_an_error_the_plugin_may_catch() {
    let mut runner = Runner::new(Limits::default());
    let ask = plugin(
        r"webtiger.commands.on('ask', async () => {
            try { await webtiger.tabs.active(); } catch (e) {
              webtiger.ui.toast(`${e instanceof Error} ${e.message}`);
            }
          });",
        &["ask"],
    );
    let said = runner.handle(run(1, &ask, "ask"), Instant::now());
    let (_, id, _) = asks(&said)[0];
    let said = runner.handle(
        ToHost::Answer {
            event: 1,
            ask: id,
            answer: Answer::Refused(code::PERMISSION),
        },
        Instant::now(),
    );
    assert_eq!(toasts(&said), ["true plugin.permission"]);
    assert_eq!(ended(&said, 1), Some(Outcome::Done));
}

#[test]
fn a_refused_ask_nothing_catches_is_the_scripts_error() {
    let mut runner = Runner::new(Limits::default());
    let ask = plugin(
        "webtiger.commands.on('ask', async () => { await webtiger.tabs.active(); });",
        &["ask"],
    );
    let said = runner.handle(run(1, &ask, "ask"), Instant::now());
    let (_, id, _) = asks(&said)[0];
    let said = runner.handle(
        ToHost::Answer {
            event: 1,
            ask: id,
            answer: Answer::Refused(code::PERMISSION),
        },
        Instant::now(),
    );
    assert_eq!(ended(&said, 1), Some(Outcome::WentWrong(code::SCRIPT)));
    assert_eq!(runner.alive(), 0, "the next event starts the plugin afresh");
}

#[test]
fn what_a_script_throws_ends_its_event() {
    let thrown = [
        ("throw new Error('at the start');", code::SCRIPT),
        ("this is not JavaScript", code::SCRIPT),
        ("webtiger.commands.on('nope', () => {});", code::SCRIPT),
        (
            "webtiger.commands.on('go', 'not a function');",
            code::SCRIPT,
        ),
        (
            "webtiger.commands.on('go', () => { throw 7; });",
            code::SCRIPT,
        ),
        (
            "webtiger.commands.on('go', () => { null.x; });",
            code::SCRIPT,
        ),
        (
            "webtiger.commands.on('go', async () => { throw new Error('later'); });",
            code::SCRIPT,
        ),
    ];
    for (script, expected) in thrown {
        let mut runner = Runner::new(Limits::default());
        let said = runner.handle(run(1, &plugin(script, &["go"]), "go"), Instant::now());
        assert_eq!(
            said.last(),
            Some(&FromHost::Ended {
                event: 1,
                outcome: Outcome::WentWrong(expected)
            }),
            "{script}: {said:?}"
        );
        assert_eq!(runner.alive(), 0, "{script}");
    }
}

#[test]
fn a_runtime_keeps_what_its_script_keeps_until_it_is_dropped() {
    let mut runner = Runner::new(Limits::default());
    let count = plugin(
        "let n = 0; webtiger.commands.on('count', () => webtiger.ui.toast(String(++n)));",
        &["count"],
    );
    let start = Instant::now();
    assert_eq!(
        toasts(&runner.handle(run(1, &count, "count"), start)),
        ["1"]
    );
    assert_eq!(
        toasts(&runner.handle(run(2, &count, "count"), start)),
        ["2"]
    );
    let said = runner.handle(
        ToHost::Drop {
            plugin: count.id.clone(),
        },
        start,
    );
    assert!(said.is_empty(), "no event was going: {said:?}");
    assert_eq!(runner.alive(), 0);
    assert_eq!(
        toasts(&runner.handle(run(3, &count, "count"), start)),
        ["1"]
    );

    // Code that is not what the runtime was made from makes it again.
    let changed = plugin(
        "let n = 10; webtiger.commands.on('count', () => webtiger.ui.toast(String(++n)));",
        &["count"],
    );
    assert_eq!(
        toasts(&runner.handle(run(4, &changed, "count"), start)),
        ["11"]
    );
    // The same code in another allocation does not.
    let again = plugin(&changed.script, &["count"]);
    assert_eq!(
        toasts(&runner.handle(run(5, &again, "count"), start)),
        ["12"]
    );
}

#[test]
fn a_runtime_without_an_event_is_dropped_after_its_time() {
    let limits = Limits::default();
    let mut runner = Runner::new(limits);
    assert_eq!(runner.next_deadline(), None, "no runtime: no timer");
    let count = plugin(
        "let n = 0; webtiger.commands.on('count', () => webtiger.ui.toast(String(++n)));",
        &["count"],
    );
    let start = Instant::now();
    runner.handle(run(1, &count, "count"), start);
    let later = start + limits.idle - Duration::from_millis(1);
    assert!(
        runner
            .next_deadline()
            .is_some_and(|deadline| deadline > later)
    );
    assert!(runner.tick(later).is_empty());
    assert_eq!(runner.alive(), 1);
    assert_eq!(
        toasts(&runner.handle(run(2, &count, "count"), later)),
        ["2"]
    );
    // A quiet spell counts from the last event.
    assert!(
        runner
            .tick(later + limits.idle - Duration::from_millis(1))
            .is_empty()
    );
    assert_eq!(runner.alive(), 1);
    assert!(runner.tick(later + limits.idle).is_empty());
    assert_eq!(runner.alive(), 0);
    assert_eq!(runner.next_deadline(), None);
    assert_eq!(
        toasts(&runner.handle(run(3, &count, "count"), later + limits.idle)),
        ["1"]
    );
}

#[test]
fn an_event_that_waits_past_its_time_is_stopped() {
    let limits = Limits::default();
    let mut runner = Runner::new(limits);
    let start = Instant::now();
    let said = runner.handle(run(1, &plugin(HELLO, &["hello"]), "hello"), start);
    let (_, ask, _) = asks(&said)[0];
    assert_eq!(runner.next_deadline(), Some(start + limits.event));
    assert!(
        runner
            .tick(start + limits.event - Duration::from_millis(1))
            .is_empty()
    );
    let said = runner.tick(start + limits.event);
    assert_eq!(
        said,
        [FromHost::Ended {
            event: 1,
            outcome: Outcome::WentWrong(code::TOO_LONG)
        }]
    );
    assert_eq!(runner.alive(), 0);
    // An answer that comes after is dropped.
    let said = runner.handle(
        ToHost::Answer {
            event: 1,
            ask,
            answer: Answer::Tab(Some(landed())),
        },
        start + limits.event,
    );
    assert!(said.is_empty());
}

#[test]
fn code_that_runs_too_long_at_a_stretch_is_stopped() {
    let scripts = [
        "webtiger.commands.on('go', () => { for (;;) {} });",
        // Nothing a script catches stops the stopping.
        "webtiger.commands.on('go', () => { for (;;) { try { for (;;) {} } catch (e) { webtiger.ui.toast('caught'); } } });",
        // A regular expression that would take for ever.
        "webtiger.commands.on('go', () => /(a+)+b/.test('a'.repeat(40)));",
        // After an answer.
        "webtiger.commands.on('go', async () => { await webtiger.tabs.active(); for (;;) {} });",
    ];
    for script in scripts {
        let mut runner = Runner::new(Limits::default());
        let started = Instant::now();
        let mut said = runner.handle(run(1, &plugin(script, &["go"]), "go"), started);
        if let Some((_, ask, _)) = asks(&said).first().copied() {
            said = runner.handle(
                ToHost::Answer {
                    event: 1,
                    ask,
                    answer: Answer::Tab(None),
                },
                started,
            );
        }
        let took = started.elapsed();
        assert_eq!(
            ended(&said, 1),
            Some(Outcome::WentWrong(code::TOO_LONG)),
            "{script}: {said:?}"
        );
        assert!(toasts(&said).is_empty(), "{script}");
        assert!(
            took >= Duration::from_millis(250) && took < Duration::from_secs(2),
            "{script}: {took:?}"
        );
        assert_eq!(runner.alive(), 0);
    }
}

#[test]
fn a_script_that_runs_too_long_at_the_start_is_stopped() {
    let mut runner = Runner::new(Limits::default());
    let started = Instant::now();
    let said = runner.handle(run(1, &plugin("for (;;) {}", &["go"]), "go"), started);
    let took = started.elapsed();
    assert_eq!(
        said,
        [FromHost::Ended {
            event: 1,
            outcome: Outcome::WentWrong(code::TOO_LONG)
        }]
    );
    assert!(
        took >= Duration::from_secs(1) && took < Duration::from_secs(3),
        "{took:?}"
    );
}

#[test]
fn more_memory_than_the_ceiling_is_refused() {
    let scripts = [
        "webtiger.commands.on('go', () => { const a = []; for (;;) a.push(new Array(100000).fill(1.5)); });",
        "webtiger.commands.on('go', () => { const f = (n) => f(n + 1) + 1; f(0); });",
        "const kept = []; for (;;) kept.push(new Float64Array(1 << 17));",
    ];
    for script in scripts {
        let mut runner = Runner::new(Limits::default());
        let said = runner.handle(run(1, &plugin(script, &["go"]), "go"), Instant::now());
        assert_eq!(
            ended(&said, 1),
            Some(Outcome::WentWrong(code::MEMORY)),
            "{script}: {said:?}"
        );
        assert_eq!(runner.alive(), 0);
    }
}

#[test]
fn the_api_may_be_called_only_so_many_times_in_an_event() {
    let limits = Limits::default();
    let at_the_limit = format!(
        "webtiger.commands.on('go', () => {{ for (let i = 0; i < {}; i++) webtiger.tabs.active(); }});",
        limits.calls
    );
    let mut runner = Runner::new(limits);
    let said = runner.handle(
        run(1, &plugin(&at_the_limit, &["go"]), "go"),
        Instant::now(),
    );
    assert_eq!(asks(&said).len(), usize::try_from(limits.calls).unwrap());
    assert_eq!(ended(&said, 1), None);

    let past = [
        "webtiger.commands.on('go', () => { for (;;) webtiger.tabs.active(); });",
        // Caught, each time: stopped all the same.
        "webtiger.commands.on('go', () => { for (let i = 0; i < 200; i++) { try { webtiger.ui.toast(i); } catch (e) {} } });",
    ];
    for script in past {
        let mut runner = Runner::new(limits);
        let said = runner.handle(run(1, &plugin(script, &["go"]), "go"), Instant::now());
        assert_eq!(
            ended(&said, 1),
            Some(Outcome::WentWrong(code::TOO_MANY_CALLS)),
            "{script}"
        );
        assert!(
            asks(&said).is_empty(),
            "a stopped event asks nothing: {script}"
        );
        assert_eq!(runner.alive(), 0);
    }

    // The calls of a stretch after an answer count with the event's first.
    let script = format!(
        "webtiger.commands.on('go', async () => {{ await webtiger.tabs.active(); for (let i = 0; i < {}; i++) webtiger.ui.toast(i); }});",
        limits.calls
    );
    let mut runner = Runner::new(limits);
    let said = runner.handle(run(1, &plugin(&script, &["go"]), "go"), Instant::now());
    let (_, ask, _) = asks(&said)[0];
    let said = runner.handle(
        ToHost::Answer {
            event: 1,
            ask,
            answer: Answer::Tab(None),
        },
        Instant::now(),
    );
    assert_eq!(
        ended(&said, 1),
        Some(Outcome::WentWrong(code::TOO_MANY_CALLS))
    );
}

#[test]
fn an_event_shows_three_things_at_most_each_cut_to_its_length() {
    let limits = Limits::default();
    let mut runner = Runner::new(limits);
    let script = "webtiger.commands.on('go', () => {
        for (let i = 1; i <= 5; i++) webtiger.ui.toast(i);
        webtiger.ui.toast('é'.repeat(500));
      });";
    let said = runner.handle(run(1, &plugin(script, &["go"]), "go"), Instant::now());
    assert_eq!(toasts(&said), ["1", "2", "3"]);
    assert_eq!(ended(&said, 1), Some(Outcome::Done));
    let long = plugin(
        "webtiger.commands.on('go', () => webtiger.ui.toast('😀'.repeat(500)));",
        &["go"],
    );
    let said = runner.handle(run(2, &long, "go"), Instant::now());
    let shown = toasts(&said);
    assert_eq!(shown[0].chars().count(), MOST_TOAST_CHARACTERS);
    assert!(shown[0].chars().all(|character| character == '😀'));
}

#[test]
fn a_plugin_has_nothing_but_the_language_and_the_api() {
    let mut runner = Runner::new(Limits::default());
    let script = "webtiger.commands.on('go', () => {
        const names = ['require', 'process', 'std', 'os', 'setTimeout', 'setInterval', 'fetch', 'XMLHttpRequest', 'WebSocket', 'importScripts', 'Deno', 'Bun'];
        webtiger.ui.toast(names.filter((name) => typeof globalThis[name] !== 'undefined').join(',') || 'nothing');
        console.log('dropped'); console.error('dropped');
        webtiger.ui.toast(Object.keys(webtiger).join(','));
      });";
    let said = runner.handle(run(1, &plugin(script, &["go"]), "go"), Instant::now());
    assert_eq!(toasts(&said), ["nothing", "commands,tabs,ui"]);
    assert_eq!(ended(&said, 1), Some(Outcome::Done));
}

#[test]
fn a_plugin_cannot_take_the_api_from_itself() {
    let mut runner = Runner::new(Limits::default());
    // Each try is refused, thrown or not as the language has it.
    let script = "for (const take of [() => { webtiger = 1; }, () => { webtiger.ui = 2; },
                                      () => { delete globalThis.webtiger; }, () => { webtiger.ui.toast = null; }]) {
                    try { take(); } catch (e) {}
                  }
                  webtiger.commands.on('go', () => webtiger.ui.toast('still here'));";
    let said = runner.handle(run(1, &plugin(script, &["go"]), "go"), Instant::now());
    assert_eq!(toasts(&said), ["still here"]);
}

#[test]
fn events_of_a_plugin_share_its_runtime_and_end_with_it() {
    let mut runner = Runner::new(Limits::default());
    let both = plugin(
        "webtiger.commands.on('wait', async () => { await webtiger.tabs.active(); webtiger.ui.toast('answered'); });
         webtiger.commands.on('break', () => { throw new Error('broken'); });",
        &["wait", "break"],
    );
    let now = Instant::now();
    let first = runner.handle(run(1, &both, "wait"), now);
    let second = runner.handle(run(2, &both, "wait"), now);
    let (_, first_ask, _) = asks(&first)[0];
    let (_, second_ask, _) = asks(&second)[0];
    assert_ne!(first_ask, second_ask);
    let said = runner.handle(
        ToHost::Answer {
            event: 2,
            ask: second_ask,
            answer: Answer::Tab(None),
        },
        now,
    );
    assert_eq!(toasts(&said), ["answered"]);
    assert_eq!(ended(&said, 2), Some(Outcome::Done));

    let said = runner.handle(run(3, &both, "break"), now);
    assert_eq!(ended(&said, 3), Some(Outcome::WentWrong(code::SCRIPT)));
    assert_eq!(ended(&said, 1), Some(Outcome::Dropped), "{said:?}");
    assert_eq!(runner.alive(), 0);
}

#[test]
fn what_the_core_says_of_no_event_is_dropped() {
    let mut runner = Runner::new(Limits::default());
    let now = Instant::now();
    assert!(
        runner
            .handle(
                ToHost::Answer {
                    event: 9,
                    ask: 1,
                    answer: Answer::Tab(None)
                },
                now
            )
            .is_empty()
    );
    assert!(
        runner
            .handle(
                ToHost::Drop {
                    plugin: "com.example.none".to_owned()
                },
                now
            )
            .is_empty()
    );
    let said = runner.handle(run(1, &plugin(HELLO, &["hello"]), "hello"), now);
    let (_, ask, _) = asks(&said)[0];
    // An ask that is not the event's, and an event run twice.
    assert!(
        runner
            .handle(
                ToHost::Answer {
                    event: 1,
                    ask: ask + 1,
                    answer: Answer::Tab(None)
                },
                now
            )
            .is_empty()
    );
    assert!(
        runner
            .handle(run(1, &plugin(HELLO, &["hello"]), "hello"), now)
            .is_empty()
    );
    let said = runner.handle(
        ToHost::Drop {
            plugin: "com.example.test".to_owned(),
        },
        now,
    );
    assert_eq!(
        said,
        [FromHost::Ended {
            event: 1,
            outcome: Outcome::Dropped
        }]
    );
}

/// What the plugins' thread says, as the test is told it.
fn thread(limits: Limits) -> (Host, mpsc::Receiver<FromHost>) {
    let (told, hear) = mpsc::channel();
    let host = Host::start(limits, move |said| {
        let _ = told.send(said);
    })
    .unwrap();
    (host, hear)
}

fn next(hear: &mpsc::Receiver<FromHost>) -> FromHost {
    hear.recv_timeout(Duration::from_secs(10))
        .expect("the plugins' thread says something")
}

#[test]
fn on_its_thread_a_command_runs_as_it_does_in_line() {
    let (host, hear) = thread(Limits::default());
    let hello = plugin(HELLO, &["hello"]);
    host.send(run(1, &hello, "hello"));
    let FromHost::Ask {
        event: 1,
        ask,
        what: Ask::ActiveTab,
    } = next(&hear)
    else {
        panic!("the plugin asks for the tab in front");
    };
    host.send(ToHost::Answer {
        event: 1,
        ask,
        answer: Answer::Tab(Some(landed())),
    });
    assert_eq!(
        next(&hear),
        FromHost::Toast {
            event: 1,
            text: "Hello from Landed at https://shop.example.com/landed (7)".to_owned()
        }
    );
    assert_eq!(
        next(&hear),
        FromHost::Ended {
            event: 1,
            outcome: Outcome::Done
        }
    );
    drop(host);
    // With the host gone, the thread ends, and lets go of what it was told
    // to tell.
    assert_eq!(
        hear.recv_timeout(Duration::from_secs(10)),
        Err(mpsc::RecvTimeoutError::Disconnected)
    );
}

#[test]
fn on_its_thread_what_is_past_its_time_ends_by_itself() {
    let limits = Limits {
        event: Duration::from_millis(100),
        idle: Duration::from_millis(500),
        ..Limits::default()
    };
    let (host, hear) = thread(limits);
    let hello = plugin(HELLO, &["hello"]);
    let started = Instant::now();
    host.send(run(1, &hello, "hello"));
    assert!(matches!(next(&hear), FromHost::Ask { event: 1, .. }));
    // Nobody answers: the event is stopped with nothing more said to the thread.
    assert_eq!(
        next(&hear),
        FromHost::Ended {
            event: 1,
            outcome: Outcome::WentWrong(code::TOO_LONG)
        }
    );
    assert!(started.elapsed() >= Duration::from_millis(100));

    let count = plugin(
        "let n = 0; webtiger.commands.on('count', () => webtiger.ui.toast(String(++n)));",
        &["count"],
    );
    host.send(run(2, &count, "count"));
    assert!(matches!(next(&hear), FromHost::Toast { event: 2, text } if text == "1"));
    assert_eq!(
        next(&hear),
        FromHost::Ended {
            event: 2,
            outcome: Outcome::Done
        }
    );
    host.send(run(3, &count, "count"));
    assert!(matches!(next(&hear), FromHost::Toast { event: 3, text } if text == "2"));
    assert_eq!(
        next(&hear),
        FromHost::Ended {
            event: 3,
            outcome: Outcome::Done
        }
    );
    // A quiet spell longer than the runtime is kept for.
    assert_eq!(
        hear.recv_timeout(Duration::from_millis(1500)),
        Err(mpsc::RecvTimeoutError::Timeout)
    );
    host.send(run(4, &count, "count"));
    assert!(matches!(next(&hear), FromHost::Toast { event: 4, text } if text == "1"));
}
