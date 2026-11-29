//! A person's rules, counted (079), through the contract: what the core says
//! of the rules says how many of their lines are rules in force on the
//! shell's engine, and how many cannot be used; of the rules that are kept,
//! whoever set them; and asking changes nothing and asks nobody anything.
//!
//! The count here is the fake shell's stand-in for one (`rule_count_of`):
//! what is tested is what the core does with a count, and which engine it
//! asks it for. The blocker's own count is `wt-guard`'s to test, and a core
//! as an app runs it says it in `wt-ffi`'s tests.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test's helpers fail the test the way its assertions do"
)]

use wt_proto::v1::{EngineKind, FakeOptions, QueryGuardRules, SetGuardRules, request, response};
use wt_testkit::{FakeShell, run};

/// A comment, a rule, a blank line, an exception, a rule a list cannot say,
/// and a line that cannot be used.
const RULES: &str = "! mine\n||ads.tracker.example.net^\n\n@@||ads.tracker.example.net/consent.js$script\n/banner[0-9]+/\nexample.com##.box\n";

async fn set(shell: &mut FakeShell, text: &str) -> response::Kind {
    shell
        .request(request::Kind::SetGuardRules(SetGuardRules {
            text: text.to_owned(),
        }))
        .await
}

/// What the core says of the rules: the text, how many lines are rules in
/// force, and how many cannot be used.
async fn said(shell: &mut FakeShell) -> (String, u32, u32) {
    let answer = shell
        .request(request::Kind::QueryGuardRules(QueryGuardRules {}))
        .await;
    let response::Kind::GuardRules(rules) = answer else {
        panic!("the rules, not {answer:?}");
    };
    (rules.text, rules.in_force, rules.unused)
}

/// Fake mode with an engine, and a suite's rules to start with.
fn config(engine: EngineKind, rules: &str) -> wt_proto::v1::CoreConfig {
    let mut config = FakeShell::config(engine);
    config.fake = Some(FakeOptions {
        guard_rules: rules.to_owned(),
        ..FakeOptions::default()
    });
    config
}

/// An engine that asks about each request, and one that reads the rules as a
/// list; with how many of [`RULES`]' lines are in force on each, and how
/// many cannot be used.
const ENGINES: [(EngineKind, (u32, u32)); 2] =
    [(EngineKind::Chromium, (3, 1)), (EngineKind::Webkit, (2, 2))];

#[test]
fn the_rules_are_said_with_how_many_are_in_force_on_the_shells_engine() {
    run(async {
        for (engine, (in_force, unused)) in ENGINES {
            let mut shell = FakeShell::start(&config(engine, "")).unwrap();
            assert_eq!(
                said(&mut shell).await,
                (String::new(), 0, 0),
                "none at first"
            );

            assert!(matches!(
                set(&mut shell, RULES).await,
                response::Kind::Ack(_)
            ));
            assert_eq!(
                said(&mut shell).await,
                (RULES.to_owned(), in_force, unused),
                "{engine:?}"
            );

            // Other rules in their place: their own count. And none is none.
            assert!(matches!(
                set(&mut shell, "||other.example.net^\n").await,
                response::Kind::Ack(_)
            ));
            assert_eq!(
                said(&mut shell).await,
                ("||other.example.net^\n".to_owned(), 1, 0)
            );
            assert!(matches!(
                set(&mut shell, "! only a comment\n\n").await,
                response::Kind::Ack(_)
            ));
            assert_eq!(
                said(&mut shell).await,
                ("! only a comment\n\n".to_owned(), 0, 0)
            );
            assert!(matches!(set(&mut shell, "").await, response::Kind::Ack(_)));
            assert_eq!(said(&mut shell).await, (String::new(), 0, 0));
        }
    });
}

#[test]
fn the_count_is_of_the_rules_that_are_kept_and_not_of_a_text_that_was_refused() {
    run(async {
        let mut shell = FakeShell::start(&config(EngineKind::Chromium, "")).unwrap();
        assert!(matches!(
            set(&mut shell, RULES).await,
            response::Kind::Ack(_)
        ));
        // A text over the limit, every line of it a rule: refused, and
        // nothing of it is counted.
        let too_long = "||ads.example.net^\n".repeat(262_144 / 19 + 1);
        assert!(too_long.len() > 262_144);
        let answer = set(&mut shell, &too_long).await;
        let response::Kind::Error(error) = answer else {
            panic!("a refusal, not {answer:?}");
        };
        assert_eq!(error.code, "guard.rules_too_long");
        assert_eq!(said(&mut shell).await, (RULES.to_owned(), 3, 1));
    });
}

#[test]
fn a_suites_rules_are_counted_where_a_persons_would_be() {
    run(async {
        for (engine, (in_force, unused)) in ENGINES {
            // The rules a fake core starts with: counted with nothing set.
            let mut shell = FakeShell::start(&config(engine, RULES)).unwrap();
            assert_eq!(
                said(&mut shell).await,
                (RULES.to_owned(), in_force, unused),
                "{engine:?}"
            );
        }
    });
}

#[test]
fn asking_for_the_rules_asks_the_shell_for_nothing_and_changes_nothing() {
    run(async {
        let mut shell = FakeShell::start(&config(EngineKind::Webkit, "")).unwrap();
        assert!(matches!(
            set(&mut shell, RULES).await,
            response::Kind::Ack(_)
        ));
        let asked_of_the_shell = shell.host_requests.len();
        let first = said(&mut shell).await;
        let second = said(&mut shell).await;
        assert_eq!(first, second, "said the same each time");
        assert_eq!(
            shell.host_requests.len(),
            asked_of_the_shell,
            "counting hands no list over, and asks the shell for nothing"
        );
    });
}
