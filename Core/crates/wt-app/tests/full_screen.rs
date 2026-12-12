//! A page full screen (112), through the contract, against the scripted
//! engine: which tab a window says is full screen, and with what host; the
//! core's ask that a page whose tab is in sight no longer leave it; and when
//! it is all forgotten.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test's helpers fail the test the way its assertions do"
)]

use wt_proto::v1::{
    CloseWindow, CreateSpace, EngineEvent, OpenAddress, PageActivityChanged, SleepOthers, SplitTab,
    SubmitAddress, Subscribe, SwitchSpace, WindowTopic, engine_event, request, response, subscribe,
};
use wt_testkit::{FakeEngine, FakeShell, run};

const FILM: &str = "https://films.example.com/film";
const GAME: &str = "https://games.example.com/game";
const NEWS: &str = "https://news.example.com/";
/// Of another site than the others, which are all example.com's.
const ELSEWHERE: &str = "https://elsewhere.example.org/page";

fn web(shell: &mut FakeShell) {
    shell.engine.page(FILM, "A Film");
    shell.engine.page(GAME, "A Game");
    shell.engine.page(NEWS, "News");
    shell.engine.page(ELSEWHERE, "Elsewhere");
}

/// What a window says is full screen: the tab, and the host it names.
fn full_screen(shell: &FakeShell, subscription: u64) -> Option<(u64, String)> {
    shell
        .window(subscription)
        .full_screen
        .map(|full| (full.tab_id, full.host))
}

/// The web view of the tab a window has in front.
fn in_front(shell: &FakeShell, subscription: u64) -> u64 {
    shell
        .window(subscription)
        .tab
        .expect("a window has a tab")
        .web_view_id
}

/// The adapter says whether a web view's page is full screen.
async fn says(shell: &mut FakeShell, web_view: u64, full: bool) {
    shell.report(FakeEngine::full_screen(web_view, full));
    shell.settle().await;
}

fn ack(answer: &response::Kind) {
    assert!(matches!(answer, response::Kind::Ack(_)), "{answer:?}");
}

/// A window whose tab shows the film full screen: the window, the tab, its
/// web view and the subscription.
async fn a_film_full_screen(shell: &mut FakeShell) -> (u64, u64, u64, u64) {
    let (window, tab, subscription) = shell.open_window().await;
    shell.submit(tab, FILM).await;
    let view = in_front(shell, subscription);
    says(shell, view, true).await;
    (window, tab, view, subscription)
}

async fn subscribe_to(shell: &mut FakeShell, window: u64) -> u64 {
    let answer = shell
        .request(request::Kind::Subscribe(Subscribe {
            topic: Some(subscribe::Topic::Window(WindowTopic { window_id: window })),
        }))
        .await;
    let response::Kind::Subscribed(subscribed) = answer else {
        panic!("subscribed, not {answer:?}");
    };
    subscribed.subscription_id
}

/// Puts a tab beside another (084), and waits.
async fn split(shell: &mut FakeShell, tab: u64, beside: u64) {
    let answer = shell
        .request(request::Kind::SplitTab(SplitTab {
            tab_id: tab,
            beside_tab_id: beside,
        }))
        .await;
    assert!(matches!(answer, response::Kind::SplitMade(_)), "{answer:?}");
}

async fn switch_space(shell: &mut FakeShell, window: u64, space: u64) {
    ack(&shell
        .request(request::Kind::SwitchSpace(SwitchSpace {
            window_id: window,
            space_id: space,
        }))
        .await);
}

#[test]
fn a_page_full_screen_is_the_windows_with_the_host_of_the_page_that_committed() {
    run(async {
        let mut shell = FakeShell::fake();
        web(&mut shell);
        let (_, tab, subscription) = shell.open_window().await;
        shell.submit(tab, FILM).await;
        let view = in_front(&shell, subscription);
        assert_eq!(
            full_screen(&shell, subscription),
            None,
            "a page that is not"
        );

        says(&mut shell, view, true).await;
        assert_eq!(
            full_screen(&shell, subscription),
            Some((tab, "films.example.com".to_owned()))
        );
        // It says other things of itself, and that it is full screen still.
        shell.report(EngineEvent {
            web_view_id: view,
            kind: Some(engine_event::Kind::PageActivityChanged(
                PageActivityChanged {
                    plays_sound: true,
                    full_screen: true,
                    ..PageActivityChanged::default()
                },
            )),
        });
        shell.settle().await;
        assert_eq!(
            full_screen(&shell, subscription),
            Some((tab, "films.example.com".to_owned()))
        );
        // All it does as it now is, with no full screen in it: it is not.
        shell.report(FakeEngine::page_activity(view, true, false, false));
        shell.settle().await;
        assert_eq!(full_screen(&shell, subscription), None);
        says(&mut shell, view, true).await;

        // An address on its way, which has not committed, is never named: the
        // page full screen is the one that committed.
        shell.hold_host = true;
        shell.send(request::Kind::SubmitAddress(SubmitAddress {
            tab_id: tab,
            text: NEWS.to_owned(),
        }));
        shell.settle().await;
        assert_eq!(
            shell.window(subscription).tabs[0].host,
            "news.example.com",
            "the strip shows where the tab is going"
        );
        assert_eq!(
            full_screen(&shell, subscription),
            Some((tab, "films.example.com".to_owned()))
        );
        shell.release_host();
        shell.settle().await;
        assert_eq!(
            full_screen(&shell, subscription),
            None,
            "the news committed: it is not full screen"
        );

        // A page that leaves by itself is the window's no longer, and nothing
        // is asked of its engine.
        let view = in_front(&shell, subscription);
        says(&mut shell, view, true).await;
        assert!(full_screen(&shell, subscription).is_some());
        says(&mut shell, view, false).await;
        assert_eq!(full_screen(&shell, subscription), None);
        assert!(shell.engine.full_screen_left.is_empty());
    });
}

#[test]
fn a_tab_out_of_sight_is_asked_to_leave_once_until_its_page_says_again() {
    run(async {
        let mut shell = FakeShell::fake();
        web(&mut shell);
        let (window, film, view, subscription) = a_film_full_screen(&mut shell).await;

        // Another tab comes in front: the film's page is asked to leave, at
        // once, and the window says nothing is full screen.
        let news = shell.open_tab(window, NEWS).await;
        assert_eq!(shell.engine.full_screen_left, vec![view]);
        assert_eq!(full_screen(&shell, subscription), None);
        // Asked once: what comes next asks nothing more.
        shell.open_tab(window, GAME).await;
        ack(&shell.activate_tab(news).await);
        assert_eq!(shell.engine.full_screen_left, vec![view]);

        // The engine did not leave: what the page has not said is not taken as
        // said. Back in front, it is full screen still, as its page says.
        ack(&shell.activate_tab(film).await);
        assert_eq!(
            full_screen(&shell, subscription),
            Some((film, "films.example.com".to_owned()))
        );
        // Out of sight again, it has said nothing since it was asked: it is not
        // asked again.
        ack(&shell.activate_tab(news).await);
        assert_eq!(shell.engine.full_screen_left, vec![view]);
        // Its page says it is full screen still: it is asked again.
        says(&mut shell, view, true).await;
        assert_eq!(shell.engine.full_screen_left, vec![view, view]);
        // Its page says it has left: nothing more is asked, and back in front
        // it is not full screen.
        says(&mut shell, view, false).await;
        ack(&shell.activate_tab(film).await);
        ack(&shell.activate_tab(news).await);
        assert_eq!(shell.engine.full_screen_left, vec![view, view]);
        ack(&shell.activate_tab(film).await);
        assert_eq!(full_screen(&shell, subscription), None);
    });
}

#[test]
fn another_space_shown_asks_too_and_a_tab_beside_or_over_the_front_is_in_sight() {
    run(async {
        let mut shell = FakeShell::fake();
        web(&mut shell);
        let (window, film, view, subscription) = a_film_full_screen(&mut shell).await;
        let first_space = shell.window(subscription).space_id;

        // The window shows another Space: the film is out of sight, and asked.
        let answer = shell
            .request(request::Kind::CreateSpace(CreateSpace {
                name: "Games".to_owned(),
                share_logins_with: 0,
                colour: String::new(),
                icon: String::new(),
            }))
            .await;
        let response::Kind::SpaceCreated(made) = answer else {
            panic!("a Space, not {answer:?}");
        };
        switch_space(&mut shell, window, made.space_id).await;
        assert_eq!(shell.engine.full_screen_left, vec![view]);
        says(&mut shell, view, false).await;
        switch_space(&mut shell, window, first_space).await;
        assert_eq!(shell.window(subscription).space_id, first_space);

        // Two pages side by side: the one that is not in use is in sight, and
        // asked nothing.
        let news = shell.open_tab(window, NEWS).await;
        split(&mut shell, news, film).await;
        says(&mut shell, view, true).await;
        ack(&shell.activate_tab(news).await);
        ack(&shell.activate_tab(film).await);
        assert_eq!(
            full_screen(&shell, subscription),
            Some((film, "films.example.com".to_owned()))
        );
        assert_eq!(shell.engine.full_screen_left, vec![view]);
    });
}

#[test]
fn a_previews_page_is_in_sight_and_goes_with_the_preview() {
    run(async {
        let mut shell = FakeShell::fake();
        web(&mut shell);
        let (window, film, view, subscription) = a_film_full_screen(&mut shell).await;

        // A link of the film's Site to another site opens a Preview over the
        // window (100): its page is in sight, and the window says it, as the
        // one full screen last. The film under it is in sight still.
        ack(&shell.keep_tab(film).await);
        shell.report(FakeEngine::preview_requested(
            view,
            ELSEWHERE,
            "https://films.example.com",
        ));
        shell.settle().await;
        let preview = shell
            .window(subscription)
            .preview
            .expect("a Preview over the window");
        says(&mut shell, preview.web_view_id, true).await;
        assert_eq!(
            full_screen(&shell, subscription),
            Some((preview.tab_id, "elsewhere.example.org".to_owned()))
        );
        assert!(shell.engine.full_screen_left.is_empty());

        // It closes: its page goes with it, and nothing is asked of it.
        ack(&shell.close_preview(window).await);
        assert_eq!(
            full_screen(&shell, subscription),
            Some((film, "films.example.com".to_owned()))
        );
        assert!(shell.engine.full_screen_left.is_empty());
    });
}

#[test]
fn full_screen_is_forgotten_when_the_page_goes_on_its_renderer_goes_or_the_tab_sleeps_or_closes() {
    run(async {
        let mut shell = FakeShell::fake();
        web(&mut shell);
        let (window, film, view, subscription) = a_film_full_screen(&mut shell).await;

        // Another page commits in the tab: it is not full screen, and out of
        // sight nothing is asked of it.
        shell.submit(film, GAME).await;
        assert_eq!(full_screen(&shell, subscription), None);
        let news = shell.open_tab(window, NEWS).await;
        assert!(shell.engine.full_screen_left.is_empty());

        // Its renderer goes.
        ack(&shell.activate_tab(film).await);
        says(&mut shell, view, true).await;
        shell.report(FakeEngine::renderer_gone(view));
        shell.settle().await;
        assert_eq!(full_screen(&shell, subscription), None);
        ack(&shell.activate_tab(news).await);
        assert!(shell.engine.full_screen_left.is_empty());

        // Asked to leave, it does not say it has: put to sleep, it has no web
        // view and no page, and is asked nothing more.
        ack(&shell.activate_tab(film).await);
        shell.submit(film, FILM).await;
        let view = in_front(&shell, subscription);
        says(&mut shell, view, true).await;
        ack(&shell.activate_tab(news).await);
        assert_eq!(shell.engine.full_screen_left, vec![view]);
        ack(&shell
            .request(request::Kind::SleepOthers(SleepOthers {
                window_id: window,
            }))
            .await);
        assert!(!shell.engine.web_views.contains_key(&view), "asleep");
        says(&mut shell, view, true).await;
        assert_eq!(shell.engine.full_screen_left, vec![view]);

        // Closed: its page went with its web view, and nothing is asked.
        let game = shell.open_tab(window, GAME).await;
        let game_view = in_front(&shell, subscription);
        says(&mut shell, game_view, true).await;
        ack(&shell.close_tab(game).await);
        assert_eq!(shell.engine.full_screen_left, vec![view]);
        assert_eq!(full_screen(&shell, subscription), None);
    });
}

#[test]
fn the_last_to_go_full_screen_is_the_windows_and_each_window_says_its_own() {
    run(async {
        let mut shell = FakeShell::fake();
        web(&mut shell);
        let (window, film, film_view, subscription) = a_film_full_screen(&mut shell).await;

        // Beside it, another page goes full screen after it: that is the one.
        // (The game's tab came in front first, and the film, out of sight, was
        // asked to leave; its page has not said it did, and beside the game it
        // is in sight again, and full screen as its page says.)
        let game = shell.open_tab(window, GAME).await;
        let game_view = in_front(&shell, subscription);
        assert_eq!(shell.engine.full_screen_left, vec![film_view]);
        split(&mut shell, game, film).await;
        says(&mut shell, game_view, true).await;
        assert_eq!(
            full_screen(&shell, subscription),
            Some((game, "games.example.com".to_owned()))
        );
        says(&mut shell, game_view, false).await;
        assert_eq!(
            full_screen(&shell, subscription),
            Some((film, "films.example.com".to_owned()))
        );
        assert_eq!(shell.engine.full_screen_left, vec![film_view]);

        // Another window says nothing of it, and its own page is its own.
        let (other_window, other_tab, other) = shell.open_window().await;
        assert_eq!(full_screen(&shell, other), None);
        shell.submit(other_tab, NEWS).await;
        let other_view = in_front(&shell, other);
        says(&mut shell, other_view, true).await;
        assert_eq!(
            full_screen(&shell, other),
            Some((other_tab, "news.example.com".to_owned()))
        );
        assert_eq!(
            full_screen(&shell, subscription),
            Some((film, "films.example.com".to_owned()))
        );

        // A private window's page is as any other's (D1).
        let (_, private_tab, private) = shell.open_private_window().await;
        shell.submit(private_tab, GAME).await;
        let private_view = in_front(&shell, private);
        says(&mut shell, private_view, true).await;
        assert_eq!(
            full_screen(&shell, private),
            Some((private_tab, "games.example.com".to_owned()))
        );

        // And a Quick window's page is the Quick window's, not the window's
        // it came from.
        let answer = shell
            .request(request::Kind::OpenAddress(OpenAddress {
                window_id: window,
                url: NEWS.to_owned(),
                draws_quick_window: true,
            }))
            .await;
        let response::Kind::QuickWindowOpened(opened) = answer else {
            panic!("a Quick window, not {answer:?}");
        };
        let quick = subscribe_to(&mut shell, opened.window_id).await;
        let quick_tab = shell.window(quick).tab.expect("its tab");
        says(&mut shell, quick_tab.web_view_id, true).await;
        assert_eq!(
            full_screen(&shell, quick),
            Some((quick_tab.tab_id, "news.example.com".to_owned()))
        );
        assert_eq!(
            full_screen(&shell, subscription),
            Some((film, "films.example.com".to_owned()))
        );
        assert_eq!(
            shell.engine.full_screen_left,
            vec![film_view],
            "nothing more: all in sight"
        );

        // A window that closes takes its pages with it, the one full screen
        // too: nothing is asked of its engine, which destroys its web view.
        ack(&shell
            .request(request::Kind::CloseWindow(CloseWindow {
                window_id: other_window,
            }))
            .await);
        assert!(!shell.engine.web_views.contains_key(&other_view));
        assert_eq!(shell.engine.full_screen_left, vec![film_view]);
    });
}
