//! The default browser (109), through the contract: what the shell says of
//! the system, whether the first run's question is asked over a window and
//! the command bar's command offered, and the person's answer, which is
//! kept.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test's helpers fail the test the way its assertions do"
)]

use wt_proto::v1::{
    ChooseSearchEngine, DeclineDefaultBrowser, DefaultBrowserState, EngineKind, FakeOptions,
    MakeDefaultBrowser, OpenAddress, SayDefaultBrowser, Subscribe, WindowTopic, request, response,
    subscribe,
};
use wt_testkit::{FakeShell, run};

/// Nothing to ask and nothing to offer: what a window says by saying nothing.
const NEITHER: (bool, bool) = (false, false);
/// The command offered, and the question not asked.
const OFFERED: (bool, bool) = (false, true);
/// The question asked over the window, and the command offered.
const ASKED: (bool, bool) = (true, true);

/// A shell in fake mode at a first run: nobody has answered anything.
fn first_run() -> FakeShell {
    let mut config = FakeShell::config(EngineKind::Webkit);
    config.fake = Some(FakeOptions {
        first_run: true,
        ..Default::default()
    });
    FakeShell::start(&config).expect("fake mode starts")
}

/// The shell says what the system says.
async fn say(shell: &mut FakeShell, state: DefaultBrowserState) -> response::Kind {
    say_as(shell, state as i32).await
}

/// The same, with the state as the contract carries it.
async fn say_as(shell: &mut FakeShell, state: i32) -> response::Kind {
    shell
        .request(request::Kind::SayDefaultBrowser(SayDefaultBrowser {
            state,
        }))
        .await
}

/// Make Default, by the question or the command.
async fn make(shell: &mut FakeShell) -> response::Kind {
    shell
        .request(request::Kind::MakeDefaultBrowser(MakeDefaultBrowser {}))
        .await
}

/// Not Now.
async fn decline(shell: &mut FakeShell) -> response::Kind {
    shell
        .request(request::Kind::DeclineDefaultBrowser(
            DeclineDefaultBrowser {},
        ))
        .await
}

/// The first run's question of where searches go, answered (020).
async fn choose_search(shell: &mut FakeShell) {
    let answer = shell
        .request(request::Kind::ChooseSearchEngine(ChooseSearchEngine {
            id: "duckduckgo".to_owned(),
        }))
        .await;
    assert!(matches!(answer, response::Kind::Ack(_)), "{answer:?}");
}

/// What a window last said of the default browser: whether the question is
/// asked over it, and whether the command is offered.
fn said(shell: &FakeShell, subscription: u64) -> (bool, bool) {
    shell
        .window(subscription)
        .default_browser
        .map_or(NEITHER, |view| (view.ask, view.offer))
}

fn acked(answer: &response::Kind) -> bool {
    matches!(answer, response::Kind::Ack(_))
}

fn error_code(answer: response::Kind) -> String {
    match answer {
        response::Kind::Error(error) => error.code,
        other => panic!("expected an error, got {other:?}"),
    }
}

#[test]
fn nothing_is_asked_or_offered_until_the_shell_has_said() {
    run(async {
        let mut shell = first_run();
        let (_, _, window) = shell.open_window().await;
        choose_search(&mut shell).await;

        assert_eq!(said(&shell, window), NEITHER, "nothing said: unavailable");
        assert_eq!(
            error_code(make(&mut shell).await),
            "default_browser.unavailable"
        );

        assert!(acked(
            &say(&mut shell, DefaultBrowserState::NotDefault).await
        ));
        assert_eq!(
            said(&shell, window),
            ASKED,
            "the refusal answered nothing, and the window is told"
        );
    });
}

#[test]
fn at_a_first_run_the_question_waits_for_where_searches_go() {
    run(async {
        let mut shell = first_run();
        let (_, _, window) = shell.open_window().await;
        say(&mut shell, DefaultBrowserState::NotDefault).await;

        assert_eq!(
            said(&shell, window),
            OFFERED,
            "the search question comes first"
        );

        choose_search(&mut shell).await;
        assert_eq!(said(&shell, window), ASKED, "and this one after it");
    });
}

#[test]
fn it_is_asked_and_offered_only_where_webtiger_is_not_the_default_and_may_ask() {
    run(async {
        let mut shell = first_run();
        let (_, _, window) = shell.open_window().await;
        choose_search(&mut shell).await;

        say(&mut shell, DefaultBrowserState::IsDefault).await;
        assert_eq!(said(&shell, window), NEITHER, "it is the default");
        assert_eq!(
            error_code(make(&mut shell).await),
            "default_browser.already"
        );

        say(&mut shell, DefaultBrowserState::Unavailable).await;
        assert_eq!(said(&shell, window), NEITHER, "the system lets it not ask");
        assert_eq!(
            error_code(make(&mut shell).await),
            "default_browser.unavailable"
        );

        say(&mut shell, DefaultBrowserState::NotDefault).await;
        assert_eq!(
            said(&shell, window),
            ASKED,
            "no refusal answered the question"
        );

        // A state of a later contract's: taken as unavailable.
        say_as(&mut shell, 42).await;
        assert_eq!(
            said(&shell, window),
            NEITHER,
            "a state the core does not know"
        );
        say(&mut shell, DefaultBrowserState::Unspecified).await;
        assert_eq!(said(&shell, window), NEITHER, "nothing said");
    });
}

#[test]
fn not_now_answers_the_question_and_the_command_stays() {
    run(async {
        let mut shell = first_run();
        let (_, _, window) = shell.open_window().await;
        choose_search(&mut shell).await;
        say(&mut shell, DefaultBrowserState::NotDefault).await;

        assert!(acked(&decline(&mut shell).await));

        assert_eq!(said(&shell, window), OFFERED);
    });
}

#[test]
fn make_default_answers_the_question_and_what_the_system_then_says_is_said_by_the_shell() {
    run(async {
        let mut shell = first_run();
        let (_, _, window) = shell.open_window().await;
        choose_search(&mut shell).await;
        say(&mut shell, DefaultBrowserState::NotDefault).await;

        assert!(acked(&make(&mut shell).await));
        assert_eq!(
            said(&shell, window),
            OFFERED,
            "answered; the core does not wait for the system"
        );

        say(&mut shell, DefaultBrowserState::IsDefault).await;
        assert_eq!(
            said(&shell, window),
            NEITHER,
            "the person said yes to the system"
        );

        say(&mut shell, DefaultBrowserState::NotDefault).await;
        assert_eq!(
            said(&shell, window),
            OFFERED,
            "changed back in the system's settings: offered, and never asked again"
        );
        assert!(acked(&make(&mut shell).await), "the command asks again");
    });
}

#[test]
fn every_window_is_told_and_a_quick_window_of_neither() {
    run(async {
        let mut shell = first_run();
        let (window, tab, first) = shell.open_window().await;
        let (_, _, private) = shell.open_private_window().await;
        choose_search(&mut shell).await;

        say(&mut shell, DefaultBrowserState::NotDefault).await;
        assert_eq!([said(&shell, first), said(&shell, private)], [ASKED, ASKED]);

        decline(&mut shell).await;
        assert_eq!(
            [said(&shell, first), said(&shell, private)],
            [OFFERED, OFFERED]
        );

        // A Quick window (101), for an address from another app.
        shell.engine.page("https://mail.example.com/", "Mail");
        shell
            .engine
            .page("https://news.example.net/story", "A Story");
        shell.submit(tab, "https://mail.example.com/").await;
        let answer = shell
            .request(request::Kind::OpenAddress(OpenAddress {
                window_id: window,
                url: "https://news.example.net/story".to_owned(),
                draws_quick_window: true,
            }))
            .await;
        let response::Kind::QuickWindowOpened(opened) = answer else {
            panic!("a Quick window, not {answer:?}");
        };
        let response::Kind::Subscribed(subscribed) = shell
            .request(request::Kind::Subscribe(Subscribe {
                topic: Some(subscribe::Topic::Window(WindowTopic {
                    window_id: opened.window_id,
                })),
            }))
            .await
        else {
            panic!("subscribed");
        };
        let quick = shell.window(subscribed.subscription_id);
        assert!(quick.quick_window);
        assert_eq!(
            quick.default_browser, None,
            "a Quick window says nothing of it"
        );
    });
}

#[test]
fn fake_mode_takes_the_question_as_answered_unless_it_is_a_first_run() {
    run(async {
        let mut shell = FakeShell::fake();
        let (_, _, window) = shell.open_window().await;

        say(&mut shell, DefaultBrowserState::NotDefault).await;

        assert_eq!(said(&shell, window), OFFERED, "nobody is there to be asked");
    });
}

#[test]
fn the_answer_is_kept_when_the_app_starts_again() {
    run(async {
        for answered_by_make in [true, false] {
            let folder = tempfile::tempdir().unwrap();
            {
                let mut shell = FakeShell::live(folder.path());
                let (_, _, window) = shell.open_window().await;
                choose_search(&mut shell).await;
                say(&mut shell, DefaultBrowserState::NotDefault).await;
                assert_eq!(said(&shell, window), ASKED, "a store nobody answered in");
                if answered_by_make {
                    make(&mut shell).await;
                } else {
                    decline(&mut shell).await;
                }
            }

            let mut shell = FakeShell::live(folder.path());
            let (_, _, window) = shell.open_window().await;
            assert_eq!(
                said(&shell, window),
                NEITHER,
                "nothing said yet in this run"
            );

            say(&mut shell, DefaultBrowserState::NotDefault).await;
            assert_eq!(said(&shell, window), OFFERED, "nobody is asked twice");
        }
    });
}
