//! Guard's rules handed to a shell as a list its engine reads (076): to a
//! shell with WebKit and no other; each time the rules are set, the request
//! that set them answered once the shell has said the list is in place; at a
//! start with rules, before the shell is asked for anything else; and
//! nothing but the list changed by an engine that will not take it.
//!
//! The list here is the fake shell's stand-in for one (`rule_list_of`): what
//! is tested is what the core does with a list, whoever made it. The list
//! the blocker makes, handed over by a core as an app runs it, is in
//! `wt-ffi`'s tests.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test's helpers fail the test the way its assertions do"
)]

use std::time::Duration;

use wt_proto::v1::{
    EngineKind, FakeOptions, QueryGuardRules, SetGuardRules, host_request, request, response,
};
use wt_testkit::{FakeShell, rule_list_of as list_of, run};

const RULES: &str = "! What I do not want fetched.\n||ads.tracker.example.net^\n\n@@||ads.tracker.example.net/consent.js$script\nnot a rule ##\n";

async fn set(shell: &mut FakeShell, text: &str) -> response::Kind {
    shell
        .request(request::Kind::SetGuardRules(SetGuardRules {
            text: text.to_owned(),
        }))
        .await
}

async fn rules(shell: &mut FakeShell) -> String {
    let answer = shell
        .request(request::Kind::QueryGuardRules(QueryGuardRules {}))
        .await;
    let response::Kind::GuardRules(rules) = answer else {
        panic!("the rules, not {answer:?}");
    };
    rules.text
}

/// Fake mode with an engine, a suite's rules to start with, and a page that
/// every window opens: so that a window that is opened needs a web view.
fn config(engine: EngineKind, rules: &str) -> wt_proto::v1::CoreConfig {
    let mut config = FakeShell::config(engine);
    config.fake = Some(FakeOptions {
        guard_rules: rules.to_owned(),
        start_address: "https://example.com/".to_owned(),
        ..FakeOptions::default()
    });
    config
}

/// Where in what the core asked of the shell each list was, and each web
/// view was asked for.
fn asked(shell: &FakeShell) -> Vec<&'static str> {
    shell
        .host_requests
        .iter()
        .filter_map(|request| match request {
            host_request::Kind::GuardRuleList(_) => Some("list"),
            host_request::Kind::WebViewCreate(_) => Some("web view"),
            _ => None,
        })
        .collect()
}

#[test]
fn a_shell_with_webkit_is_handed_the_list_of_the_rules_each_time_they_are_set() {
    run(async {
        let mut shell = FakeShell::start(&config(EngineKind::Webkit, "")).unwrap();
        // With no rules there is nothing to hand over: a window is opened, and a page.
        shell.open_window().await;
        assert_eq!(asked(&shell), ["web view"]);
        assert!(shell.engine.rule_lists.is_empty());

        assert!(matches!(
            set(&mut shell, RULES).await,
            response::Kind::Ack(_)
        ));
        let handed = shell.engine.rule_lists.clone();
        assert_eq!(handed, [list_of(&[], RULES)]);
        // What the maker made of the rules in force, whole: the list, under its name,
        // and how many rules are in it and are not.
        assert!(!handed[0].rules.is_empty() && !handed[0].name.is_empty());
        assert_eq!((handed[0].kept, handed[0].left_out), (2, 0));

        // Other rules, another list under another name; the same again, the same name:
        // a shell that kept what it compiled has it.
        set(&mut shell, "||other.example.net^").await;
        set(&mut shell, RULES).await;
        let handed = shell.engine.rule_lists.clone();
        assert_eq!(handed.len(), 3);
        assert_ne!(handed[1].name, handed[0].name);
        assert_eq!(handed[2], handed[0]);

        // A rule the list's form cannot say is left out, and counted.
        set(
            &mut shell,
            "||other.example.net^\n/banner\\d+/\n||third.example.net^",
        )
        .await;
        let last = shell.engine.rule_lists.last().unwrap().clone();
        assert_eq!((last.kept, last.left_out), (2, 1));

        // No rules, and rules none of which the list can say: no list, which is said
        // with no name and no text, and the shell takes away what it had.
        for text in [
            "",
            "! Nothing but a comment.\nnot a rule ##\n",
            "/banner\\d+/",
        ] {
            set(&mut shell, text).await;
            let last = shell.engine.rule_lists.last().unwrap().clone();
            assert_eq!(
                (last.name.as_str(), last.rules.as_str()),
                ("", ""),
                "{text}"
            );
            assert_eq!(last.kept, 0);
            assert_eq!(last.left_out, u32::from(text.starts_with('/')), "{text}");
        }
        assert_eq!(shell.engine.rule_lists.len(), 7, "one each time");
    });
}

#[test]
fn a_shell_without_webkit_is_handed_no_list() {
    run(async {
        // Android's shell, and Windows': their engine asks about each request.
        let mut shell = FakeShell::start(&config(EngineKind::Chromium, "")).unwrap();
        let told = shell.guard_rules_told();
        shell.open_window().await;
        assert!(matches!(
            set(&mut shell, RULES).await,
            response::Kind::Ack(_)
        ));
        assert!(shell.engine.rule_lists.is_empty());
        assert_eq!(asked(&shell), ["web view"]);
        // The holder of the blocker is told all the same.
        assert_eq!(*told.borrow(), ["", RULES]);

        // And starting with rules, the same.
        let mut shell = FakeShell::start(&config(EngineKind::Chromium, RULES)).unwrap();
        shell.open_window().await;
        assert_eq!(asked(&shell), ["web view"]);
    });
    run(async {
        // A shell with both engines has WebKit: the Mac's, with the pack.
        let mut config = FakeShell::config(EngineKind::Chromium);
        config.engines.push(wt_proto::v1::EngineInfo {
            kind: EngineKind::Webkit as i32,
            version: "fake".to_owned(),
            picture_in_picture: true,
        });
        let mut shell = FakeShell::start(&config).unwrap();
        set(&mut shell, RULES).await;
        assert_eq!(shell.engine.rule_lists, [list_of(&[], RULES)]);
    });
}

#[test]
fn the_request_that_sets_the_rules_is_answered_when_the_shell_has_the_list_in_place() {
    run(async {
        let mut shell = FakeShell::fake();
        let told = shell.guard_rules_told();
        // The shell is slow with the list: it is compiling it.
        shell.hold_host = true;
        let request = shell.send(request::Kind::SetGuardRules(SetGuardRules {
            text: RULES.to_owned(),
        }));
        shell.settle().await;
        // The list was sent, and the holder of the blocker told, before anything waited.
        assert_eq!(asked(&shell), ["list"]);
        assert_eq!(*told.borrow(), ["", RULES]);
        assert!(shell.take_response(request).is_none(), "not answered yet");
        // And the rules are the rules already, to whoever asks.
        let asking = shell.send(request::Kind::QueryGuardRules(QueryGuardRules {}));
        shell.settle().await;
        assert!(matches!(
            shell.take_response(asking),
            Some(response::Kind::GuardRules(rules)) if rules.text == RULES
        ));

        shell.release_host();
        shell.settle().await;
        assert!(matches!(
            shell.take_response(request),
            Some(response::Kind::Ack(_))
        ));
        assert_eq!(shell.pending_host_requests(), 0);
    });
}

#[test]
fn a_core_that_starts_with_rules_hands_the_list_over_before_it_asks_for_a_web_view() {
    run(async {
        // Fake mode, with a suite's rules and a page every window opens.
        let mut shell = FakeShell::start(&config(EngineKind::Webkit, RULES)).unwrap();
        shell.engine.page("https://example.com/", "Example");
        // Nothing is asked of a shell that has sent nothing.
        shell.settle().await;
        assert!(shell.host_requests.is_empty());
        // The first thing it sends opens a window, whose tab needs a web view: the list
        // was asked for before it.
        shell.open_window().await;
        assert_eq!(asked(&shell), ["list", "web view"]);
        assert_eq!(shell.engine.rule_lists, [list_of(&[], RULES)]);
        // Once: what the shell sends next brings no list.
        shell.open_window().await;
        assert_eq!(asked(&shell), ["list", "web view", "web view"]);
        assert_eq!(shell.pending_host_requests(), 0);
    });
    run(async {
        // A person's rules, kept: handed over at the next start, at the first thing
        // the shell sends, whatever it is.
        let folder = tempfile::tempdir().unwrap();
        let mut shell = FakeShell::live(folder.path());
        set(&mut shell, RULES).await;
        drop(shell);
        let mut shell = FakeShell::live(folder.path());
        assert_eq!(rules(&mut shell).await, RULES);
        assert_eq!(asked(&shell), ["list"]);
        assert_eq!(shell.engine.rule_lists, [list_of(&[], RULES)]);

        // Taken away: the shell is told there is none; and at the start after that,
        // nothing.
        set(&mut shell, "").await;
        assert_eq!(shell.engine.rule_lists.last().unwrap().name, "");
        drop(shell);
        let mut shell = FakeShell::live(folder.path());
        assert_eq!(rules(&mut shell).await, "");
        assert!(shell.host_requests.is_empty());
    });
    run(async {
        // Rules none of which the list can say are no list to hand over at a start.
        let rules = "! A comment.\n/banner\\d+/\n";
        let mut shell = FakeShell::start(&config(EngineKind::Webkit, rules)).unwrap();
        shell.open_window().await;
        assert_eq!(asked(&shell), ["web view"]);
    });
}

#[test]
fn an_engine_that_will_not_take_the_list_changes_nothing_but_that() {
    run(async {
        let mut shell = FakeShell::fake();
        let told = shell.guard_rules_told();
        shell.engine.takes_no_rule_list = true;
        // The rules are set all the same: kept, said to whoever asks, and the holder
        // of the blocker told.
        assert!(matches!(
            set(&mut shell, RULES).await,
            response::Kind::Ack(_)
        ));
        assert_eq!(rules(&mut shell).await, RULES);
        assert_eq!(*told.borrow(), ["", RULES]);
        assert_eq!(shell.engine.rule_lists.len(), 1, "it was asked");
    });
    run(async {
        // And at a start: the core starts, and opens its window.
        let mut shell = FakeShell::start(&config(EngineKind::Webkit, RULES)).unwrap();
        shell.engine.takes_no_rule_list = true;
        let (_, _, subscription) = shell.open_window().await;
        assert_eq!(asked(&shell), ["list", "web view"]);
        assert_eq!(shell.window(subscription).tabs.len(), 1);
        assert_eq!(shell.pending_host_requests(), 0);
    });
}

#[test]
fn a_shell_that_never_answers_about_the_list_holds_the_request_no_longer_than_any_other() {
    run(async {
        let mut shell = FakeShell::start_with(
            &FakeShell::config(EngineKind::Webkit),
            Duration::from_secs(5),
        )
        .unwrap();
        shell.hold_host = true;
        let request = shell.send(request::Kind::SetGuardRules(SetGuardRules {
            text: RULES.to_owned(),
        }));
        shell.settle().await;
        assert!(shell.take_response(request).is_none(), "still waiting");
        assert_eq!(shell.pending_host_requests(), 1);

        tokio::time::sleep(Duration::from_secs(6)).await;
        shell.settle().await;
        // The rules were set: that is what is answered.
        assert!(matches!(
            shell.take_response(request),
            Some(response::Kind::Ack(_))
        ));
        assert_eq!(shell.pending_host_requests(), 0);
    });
    run(async {
        // And at a start, the list that is never answered about is waited for by
        // nothing: the window is opened behind it.
        let config = config(EngineKind::Webkit, RULES);
        let mut shell = FakeShell::start_with(&config, Duration::from_secs(5)).unwrap();
        shell.hold_host = true;
        let opening = shell.send(request::Kind::OpenWindow(
            wt_proto::v1::OpenWindow::default(),
        ));
        shell.settle().await;
        assert_eq!(asked(&shell), ["list", "web view"]);
        // The list, the web view, and the page it is to load: asked for at once.
        assert_eq!(shell.pending_host_requests(), 3);
        tokio::time::sleep(Duration::from_secs(6)).await;
        shell.settle().await;
        // The list and the web view have been given up: the list by itself, and not
        // as something the window waited for. What is left is the page's load, which
        // is waited for once the web view has been.
        assert_eq!(shell.pending_host_requests(), 1);
        tokio::time::sleep(Duration::from_secs(6)).await;
        shell.settle().await;
        assert!(shell.take_response(opening).is_some());
        assert_eq!(shell.pending_host_requests(), 0, "none is kept");
    });
}
