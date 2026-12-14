//! Picture in picture (111), through the contract, against the scripted
//! engine: the core's asks as a tab is left and shown again, and who it takes
//! to have put a video there; the person's own ask and its refusals; what
//! keeps a tab awake, and when it is all forgotten; and what a window says of
//! it.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test's helpers fail the test the way its assertions do"
)]

use wt_proto::v1::{
    CreateSpace, EngineEvent, EngineKind, KeepAwake, OpenAddress, PageActivityChanged,
    PictureInPicture, SleepOthers, SplitTab, Subscribe, SwitchSpace, WindowTopic, engine_event,
    request, response, subscribe,
};
use wt_testkit::{FakeEngine, FakeShell, run};

const FILM: &str = "https://films.example.com/film";
const GAME: &str = "https://games.example.com/game";
const NEWS: &str = "https://news.example.com/";

fn web(shell: &mut FakeShell) {
    shell.engine.page(FILM, "A Film");
    shell.engine.page(GAME, "A Game");
    shell.engine.page(NEWS, "News");
}

/// What a window's command bar is offered: the tab, and whether its video is
/// in picture in picture.
fn picture(shell: &FakeShell, subscription: u64) -> Option<(u64, bool)> {
    shell
        .window(subscription)
        .picture
        .map(|picture| (picture.tab_id, picture.shown))
}

/// The web view of the tab a window has in front.
fn in_front(shell: &FakeShell, subscription: u64) -> u64 {
    shell
        .window(subscription)
        .tab
        .expect("a window has a tab")
        .web_view_id
}

/// Whether a window's strip says a tab is kept awake by its video in picture
/// in picture.
fn kept_for_picture(shell: &FakeShell, subscription: u64, tab: u64) -> bool {
    shell
        .window(subscription)
        .tabs
        .iter()
        .find(|summary| summary.tab_id == tab)
        .expect("the tab is in the strip")
        .keeps_awake
        .contains(&(KeepAwake::Picture as i32))
}

/// The adapter says whether a web view's page plays a film, heard, and
/// whether a film of it is in picture in picture.
async fn plays(shell: &mut FakeShell, web_view: u64, film: bool, in_picture: bool) {
    shell.report(EngineEvent {
        web_view_id: web_view,
        kind: Some(engine_event::Kind::PageActivityChanged(
            PageActivityChanged {
                plays_sound: film,
                plays_video: film,
                in_picture,
                ..PageActivityChanged::default()
            },
        )),
    });
    shell.settle().await;
}

/// The adapter says of a web view's page only what it says of its video:
/// one that plays without sound, or one in picture in picture and paused.
async fn says_video(shell: &mut FakeShell, web_view: u64, plays: bool, in_picture: bool) {
    shell.report(FakeEngine::video(web_view, plays, in_picture));
    shell.settle().await;
}

/// The person asks for a tab's video to go into picture in picture, or to
/// come back.
async fn ask(shell: &mut FakeShell, tab: u64, enter: bool) -> response::Kind {
    shell
        .request(request::Kind::PictureInPicture(PictureInPicture {
            tab_id: tab,
            enter,
        }))
        .await
}

async fn sleep_others(shell: &mut FakeShell, window: u64) {
    ack(&shell
        .request(request::Kind::SleepOthers(SleepOthers {
            window_id: window,
        }))
        .await);
}

fn ack(answer: &response::Kind) {
    assert!(matches!(answer, response::Kind::Ack(_)), "{answer:?}");
}

/// The code and the field of a refusal.
fn refused(answer: response::Kind) -> (String, String) {
    match answer {
        response::Kind::Error(error) => (error.code, error.field),
        other => panic!("a refusal, not {other:?}"),
    }
}

/// A window whose tab plays the film in its page, heard: the window, the
/// tab, its web view and the subscription.
async fn a_film_playing(shell: &mut FakeShell) -> (u64, u64, u64, u64) {
    let (window, tab, subscription) = shell.open_window().await;
    shell.submit(tab, FILM).await;
    let view = in_front(shell, subscription);
    plays(shell, view, true, false).await;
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

async fn a_space(shell: &mut FakeShell, name: &str) -> u64 {
    let answer = shell
        .request(request::Kind::CreateSpace(CreateSpace {
            name: name.to_owned(),
            share_logins_with: 0,
            colour: String::new(),
            icon: String::new(),
        }))
        .await;
    let response::Kind::SpaceCreated(made) = answer else {
        panic!("a Space, not {answer:?}");
    };
    made.space_id
}

#[test]
fn leaving_a_tab_whose_film_plays_puts_it_in_picture_and_showing_it_again_brings_it_back() {
    run(async {
        let mut shell = FakeShell::fake();
        web(&mut shell);
        let (window, film, view, subscription) = a_film_playing(&mut shell).await;
        assert_eq!(
            picture(&shell, subscription),
            Some((film, false)),
            "offered to the command bar"
        );
        assert!(
            shell.engine.picture_asks.is_empty(),
            "nothing asked while it is shown"
        );

        // Another tab comes in front: the film is asked into picture in
        // picture, at once, and once.
        let news = shell.open_tab(window, NEWS).await;
        assert_eq!(shell.engine.picture_asks, vec![(view, true)]);
        assert_eq!(picture(&shell, subscription), None, "the news plays none");
        shell.open_tab(window, GAME).await;
        ack(&shell.activate_tab(news).await);
        assert_eq!(shell.engine.picture_asks, vec![(view, true)]);
        // Shown again and left again before its page has said anything: the
        // ask waits on the page, and is not made again.
        ack(&shell.activate_tab(film).await);
        ack(&shell.activate_tab(news).await);
        assert_eq!(shell.engine.picture_asks, vec![(view, true)]);

        // Its page says the film is there: the tab is kept awake for it.
        plays(&mut shell, view, true, true).await;
        assert!(kept_for_picture(&shell, subscription, film));

        // Shown again: the core put it there, and asks it back, once.
        ack(&shell.activate_tab(film).await);
        assert_eq!(shell.engine.picture_asks, vec![(view, true), (view, false)]);
        assert_eq!(picture(&shell, subscription), Some((film, true)));
        ack(&shell.activate_tab(film).await);
        assert_eq!(shell.engine.picture_asks, vec![(view, true), (view, false)]);
        // Back in the page, as its page says.
        plays(&mut shell, view, true, false).await;
        assert!(!kept_for_picture(&shell, subscription, film));
        assert_eq!(picture(&shell, subscription), Some((film, false)));

        // Brought back as the core asked, not by the person: left again, it
        // is sent again.
        ack(&shell.activate_tab(news).await);
        assert_eq!(
            shell.engine.picture_asks,
            vec![(view, true), (view, false), (view, true)]
        );

        // There again, and brought back by the system's window's own button
        // while its tab is out of sight: not the person's bringing back of
        // D5, which is done in the tab; the next leaving sends it again.
        plays(&mut shell, view, true, true).await;
        plays(&mut shell, view, true, false).await;
        ack(&shell.activate_tab(film).await);
        ack(&shell.activate_tab(news).await);
        assert_eq!(shell.engine.picture_asks.len(), 4);
    });
}

#[test]
fn a_page_with_no_film_or_a_silent_one_or_one_there_already_is_asked_nothing() {
    run(async {
        let mut shell = FakeShell::fake();
        web(&mut shell);
        let (window, film, view, subscription) = a_film_playing(&mut shell).await;

        // A page that plays only sound has no film to put there.
        shell.report(FakeEngine::page_activity(view, true, false, false));
        shell.settle().await;
        assert_eq!(picture(&shell, subscription), None);
        let news = shell.open_tab(window, NEWS).await;
        ack(&shell.activate_tab(film).await);
        assert!(shell.engine.picture_asks.is_empty());

        // A film that plays without sound, as a page's moving background does:
        // offered to the command bar, and not sent at a leaving.
        says_video(&mut shell, view, true, false).await;
        assert_eq!(picture(&shell, subscription), Some((film, false)));
        ack(&shell.activate_tab(news).await);
        assert!(shell.engine.picture_asks.is_empty());
        // Out of sight, the page sends it there itself, as a film may ask to
        // go there as its page is hidden: the leaving put it there, and the
        // tab shown again brings it back.
        says_video(&mut shell, view, true, true).await;
        ack(&shell.activate_tab(film).await);
        assert_eq!(shell.engine.picture_asks, vec![(view, false)]);
        says_video(&mut shell, view, true, false).await;

        // The page put its film there itself, while its tab was shown: leaving
        // asks nothing, and nor does showing it again: it is the page's.
        plays(&mut shell, view, true, true).await;
        ack(&shell.activate_tab(news).await);
        ack(&shell.activate_tab(film).await);
        assert_eq!(shell.engine.picture_asks, vec![(view, false)]);
        assert_eq!(picture(&shell, subscription), Some((film, true)));
    });
}

#[test]
fn another_space_shown_asks_too_and_a_tab_beside_the_one_in_front_is_shown() {
    run(async {
        let mut shell = FakeShell::fake();
        web(&mut shell);
        let (window, film, view, subscription) = a_film_playing(&mut shell).await;
        let first_space = shell.window(subscription).space_id;

        // The window shows another Space: the film is left, and asked.
        let games = a_space(&mut shell, "Games").await;
        switch_space(&mut shell, window, games).await;
        assert_eq!(shell.engine.picture_asks, vec![(view, true)]);
        // Its engine did nothing: shown again, there is nothing to bring back.
        switch_space(&mut shell, window, first_space).await;
        assert_eq!(shell.engine.picture_asks, vec![(view, true)]);

        // Its page says it plays in the page still, and another tab comes in
        // front: it is asked again.
        plays(&mut shell, view, true, false).await;
        let news = shell.open_tab(window, NEWS).await;
        assert_eq!(shell.engine.picture_asks, vec![(view, true), (view, true)]);
        plays(&mut shell, view, true, false).await;

        // Two pages side by side: the one not in use is shown, and asked
        // nothing.
        split(&mut shell, news, film).await;
        ack(&shell.activate_tab(film).await);
        ack(&shell.activate_tab(news).await);
        assert_eq!(shell.engine.picture_asks, vec![(view, true), (view, true)]);
    });
}

#[test]
fn the_persons_ask_is_the_engines_to_do_and_its_refusals_change_nothing() {
    run(async {
        let mut shell = FakeShell::fake();
        web(&mut shell);
        let (window, film, view, subscription) = a_film_playing(&mut shell).await;

        // Into picture in picture: asked, and nothing taken as done until its
        // page says.
        ack(&ask(&mut shell, film, true).await);
        assert_eq!(shell.engine.picture_asks, vec![(view, true)]);
        assert_eq!(picture(&shell, subscription), Some((film, false)));
        plays(&mut shell, view, true, true).await;
        assert_eq!(picture(&shell, subscription), Some((film, true)));
        // There already: nothing more is asked.
        ack(&ask(&mut shell, film, true).await);
        assert_eq!(shell.engine.picture_asks, vec![(view, true)]);
        // Paused there, it is offered still: to be brought back.
        says_video(&mut shell, view, false, true).await;
        assert_eq!(picture(&shell, subscription), Some((film, true)));

        // The person put it there: leaving and coming back ask nothing (D2).
        let news = shell.open_tab(window, NEWS).await;
        ack(&shell.activate_tab(film).await);
        assert_eq!(shell.engine.picture_asks, vec![(view, true)]);
        // Brought back by the person.
        ack(&ask(&mut shell, film, false).await);
        assert_eq!(shell.engine.picture_asks, vec![(view, true), (view, false)]);
        plays(&mut shell, view, true, false).await;

        // Refusals change nothing, and ask nothing.
        let told = shell.snapshots(subscription).len();
        assert_eq!(
            refused(ask(&mut shell, 4242, true).await),
            ("tab.unknown".to_owned(), "tab_id".to_owned())
        );
        assert_eq!(
            refused(ask(&mut shell, film, false).await),
            ("video.none".to_owned(), "tab_id".to_owned()),
            "none there to bring back"
        );
        assert_eq!(
            refused(ask(&mut shell, news, true).await),
            ("video.none".to_owned(), "tab_id".to_owned()),
            "the news plays none"
        );
        assert_eq!(shell.snapshots(subscription).len(), told);
        assert_eq!(shell.engine.picture_asks, vec![(view, true), (view, false)]);

        // The film stops, and its tab is put to sleep: asleep, it has no page,
        // and plays nothing.
        plays(&mut shell, view, false, false).await;
        ack(&shell.activate_tab(news).await);
        sleep_others(&mut shell, window).await;
        assert!(!shell.engine.web_views.contains_key(&view), "asleep");
        assert_eq!(
            refused(ask(&mut shell, film, true).await),
            ("video.none".to_owned(), "tab_id".to_owned())
        );

        // An engine with no picture in picture: its refusal is the person's,
        // and nothing is taken as done.
        shell.engine.no_picture = true;
        let game = shell.open_tab(window, GAME).await;
        let game_view = in_front(&shell, subscription);
        plays(&mut shell, game_view, true, false).await;
        let (code, _) = refused(ask(&mut shell, game, true).await);
        assert_eq!(code, "host.unsupported");
        assert_eq!(
            shell.engine.picture_asks,
            vec![(view, true), (view, false), (game_view, true)]
        );
        assert_eq!(picture(&shell, subscription), Some((game, false)));
    });
}

#[test]
fn a_film_the_person_brought_back_while_its_tab_was_shown_is_not_sent_at_the_next_leaving() {
    run(async {
        let mut shell = FakeShell::fake();
        web(&mut shell);
        let (window, film, view, subscription) = a_film_playing(&mut shell).await;

        // The person sends it there and brings it back while its tab is shown.
        ack(&ask(&mut shell, film, true).await);
        plays(&mut shell, view, true, true).await;
        ack(&ask(&mut shell, film, false).await);
        plays(&mut shell, view, true, false).await;
        assert_eq!(shell.engine.picture_asks, vec![(view, true), (view, false)]);

        // The next leaving does not send it again (D5); the one after does.
        let news = shell.open_tab(window, NEWS).await;
        assert_eq!(shell.engine.picture_asks, vec![(view, true), (view, false)]);
        ack(&shell.activate_tab(film).await);
        ack(&shell.activate_tab(news).await);
        assert_eq!(
            shell.engine.picture_asks,
            vec![(view, true), (view, false), (view, true)]
        );

        // The person comes straight back, before the system's window has
        // opened: the film that then goes there went as the core asked, and
        // is brought back.
        ack(&shell.activate_tab(film).await);
        assert_eq!(shell.engine.picture_asks.len(), 3);
        plays(&mut shell, view, true, true).await;
        assert_eq!(
            shell.engine.picture_asks,
            vec![(view, true), (view, false), (view, true), (view, false)]
        );
        // Back, as the core asked: the next leaving sends it.
        plays(&mut shell, view, true, false).await;
        ack(&shell.activate_tab(news).await);
        assert_eq!(shell.engine.picture_asks.len(), 5);

        // Its page says something else before the tab is shown again: the
        // core's ask has been answered. Then the page puts its film there by
        // itself, and brings it back, while its tab is shown: the page's, and
        // left there; and the page's own way back is the person's, so the
        // next leaving does not send it.
        plays(&mut shell, view, true, false).await;
        ack(&shell.activate_tab(film).await);
        plays(&mut shell, view, true, true).await;
        assert_eq!(shell.engine.picture_asks.len(), 5, "the page's, left there");
        assert_eq!(picture(&shell, subscription), Some((film, true)));
        plays(&mut shell, view, true, false).await;
        ack(&shell.activate_tab(news).await);
        assert_eq!(
            shell.engine.picture_asks.len(),
            5,
            "not sent at this leaving"
        );
    });
}

#[test]
fn picture_in_picture_keeps_its_tab_awake_and_goes_with_its_page() {
    run(async {
        let mut shell = FakeShell::fake();
        web(&mut shell);
        let (window, film, view, subscription) = a_film_playing(&mut shell).await;
        let news = shell.open_tab(window, NEWS).await;
        assert_eq!(shell.engine.picture_asks, vec![(view, true)]);

        // In picture in picture, and paused there: nothing but that keeps the
        // tab awake, and it is not put to sleep with the others.
        says_video(&mut shell, view, false, true).await;
        assert!(kept_for_picture(&shell, subscription, film));
        sleep_others(&mut shell, window).await;
        assert!(shell.engine.web_views.contains_key(&view), "awake");

        // A link of the page's goes to another page, out of sight: the film
        // went with the page before, and the tab shown again asks nothing
        // back.
        for event in shell.engine.goes_to(view, GAME) {
            shell.report(event);
        }
        shell.settle().await;
        assert!(!kept_for_picture(&shell, subscription, film));
        ack(&shell.activate_tab(film).await);
        assert_eq!(shell.engine.picture_asks, vec![(view, true)]);

        // The new page's film goes there as the core asked, and its renderer
        // goes: the tab shown again has nothing to bring back.
        plays(&mut shell, view, true, false).await;
        ack(&shell.activate_tab(news).await);
        assert_eq!(shell.engine.picture_asks, vec![(view, true), (view, true)]);
        plays(&mut shell, view, true, true).await;
        shell.report(FakeEngine::renderer_gone(view));
        shell.settle().await;
        assert!(!kept_for_picture(&shell, subscription, film));
        ack(&shell.activate_tab(film).await);
        assert_eq!(shell.engine.picture_asks.len(), 2, "nothing to bring back");

        // A tab whose film the core put there is closed: nothing is asked.
        let game = shell.open_tab(window, GAME).await;
        let game_view = in_front(&shell, subscription);
        plays(&mut shell, game_view, true, false).await;
        ack(&shell.activate_tab(news).await);
        assert_eq!(shell.engine.picture_asks.len(), 3);
        plays(&mut shell, game_view, true, true).await;
        ack(&shell.close_tab(game).await);
        assert_eq!(shell.engine.picture_asks.len(), 3);
        assert_eq!(picture(&shell, subscription), None);
    });
}

#[test]
fn what_was_asked_and_done_goes_with_the_page_as_another_commits() {
    run(async {
        let mut shell = FakeShell::fake();
        web(&mut shell);
        let (window, film, view, subscription) = a_film_playing(&mut shell).await;

        // The person sends the film there and brings it back while its tab is
        // shown; then a link of the page's goes to another page, which plays
        // a film too: the person's bringing back went with the page before,
        // and the next leaving sends the new one.
        ack(&ask(&mut shell, film, true).await);
        plays(&mut shell, view, true, true).await;
        ack(&ask(&mut shell, film, false).await);
        plays(&mut shell, view, true, false).await;
        for event in shell.engine.goes_to(view, GAME) {
            shell.report(event);
        }
        shell.settle().await;
        plays(&mut shell, view, true, false).await;
        shell.open_tab(window, NEWS).await;
        assert_eq!(
            shell.engine.picture_asks,
            vec![(view, true), (view, false), (view, true)]
        );

        // The core's ask is not answered before the page goes to another, out
        // of sight. Shown again, the new page's film goes there by itself:
        // the page's, and left there.
        for event in shell.engine.goes_to(view, FILM) {
            shell.report(event);
        }
        shell.settle().await;
        ack(&shell.activate_tab(film).await);
        plays(&mut shell, view, true, true).await;
        assert_eq!(shell.engine.picture_asks.len(), 3, "the page's, left there");
        assert_eq!(picture(&shell, subscription), Some((film, true)));
    });
}

#[test]
fn a_private_windows_tab_is_as_any_other_and_a_quick_window_offers_none() {
    run(async {
        let mut shell = FakeShell::fake();
        web(&mut shell);
        let (window, _, _) = shell.open_window().await;

        // A private window's tab, left, is asked as any other's (D6).
        let (private_window, private_tab, private) = shell.open_private_window().await;
        shell.submit(private_tab, FILM).await;
        let private_view = in_front(&shell, private);
        plays(&mut shell, private_view, true, false).await;
        assert_eq!(picture(&shell, private), Some((private_tab, false)));
        shell.open_tab(private_window, NEWS).await;
        assert_eq!(shell.engine.picture_asks, vec![(private_view, true)]);

        // A Quick window's page is offered no picture in picture, nor said to
        // go there as the app is left, and its tab is in no row: nothing is
        // asked of it.
        let answer = shell
            .request(request::Kind::OpenAddress(OpenAddress {
                window_id: window,
                url: GAME.to_owned(),
                draws_quick_window: true,
            }))
            .await;
        let response::Kind::QuickWindowOpened(opened) = answer else {
            panic!("a Quick window, not {answer:?}");
        };
        let quick = subscribe_to(&mut shell, opened.window_id).await;
        let quick_view = in_front(&shell, quick);
        plays(&mut shell, quick_view, true, false).await;
        assert_eq!(picture(&shell, quick), None);
        shell.report(EngineEvent {
            web_view_id: quick_view,
            kind: Some(engine_event::Kind::PageActivityChanged(
                PageActivityChanged {
                    full_screen: true,
                    plays_video: true,
                    ..PageActivityChanged::default()
                },
            )),
        });
        shell.settle().await;
        assert!(!shell.window(quick).picture_on_leave);
        shell.open_tab(window, NEWS).await;
        assert_eq!(shell.engine.picture_asks, vec![(private_view, true)]);
    });
}

#[test]
fn a_tab_whose_engine_has_no_picture_in_picture_is_offered_none_and_asked_nothing() {
    run(async {
        // Android's System WebView, as its shell says (D9); and WebKit, were a
        // shell to say so of it: what the shell says decides, not the kind.
        let android = FakeShell::config(EngineKind::Chromium);
        let mut webkit = FakeShell::config(EngineKind::Webkit);
        webkit.engines[0].picture_in_picture = false;
        for config in [android, webkit] {
            let mut shell = FakeShell::start(&config).expect("fake mode starts");
            web(&mut shell);
            let (window, film, view, subscription) = a_film_playing(&mut shell).await;
            assert_eq!(
                picture(&shell, subscription),
                None,
                "nothing for the command bar"
            );

            // Left, shown again and left again: nothing is asked of the engine.
            let news = shell.open_tab(window, NEWS).await;
            ack(&shell.activate_tab(film).await);
            ack(&shell.activate_tab(news).await);
            assert!(
                shell.engine.picture_asks.is_empty(),
                "{:?}",
                shell.engine.picture_asks
            );

            // A video there all the same (the page's own doing): not offered,
            // and nothing is asked as its tab is shown again.
            plays(&mut shell, view, true, true).await;
            ack(&shell.activate_tab(film).await);
            assert_eq!(picture(&shell, subscription), None);
            assert!(shell.engine.picture_asks.is_empty());

            // The window still says when the app is to go into picture in
            // picture as it is left (D3): a film full screen that plays.
            shell.report(EngineEvent {
                web_view_id: view,
                kind: Some(engine_event::Kind::PageActivityChanged(
                    PageActivityChanged {
                        full_screen: true,
                        plays_video: true,
                        ..PageActivityChanged::default()
                    },
                )),
            });
            shell.settle().await;
            assert!(shell.window(subscription).picture_on_leave);
        }
    });
}

#[test]
fn a_window_says_when_the_app_is_to_go_into_picture_in_picture_as_it_is_left() {
    run(async {
        let mut shell = FakeShell::fake();
        web(&mut shell);
        let (window, film, view, subscription) = a_film_playing(&mut shell).await;
        let on_leave = |shell: &FakeShell| shell.window(subscription).picture_on_leave;
        let full = |video: bool| EngineEvent {
            web_view_id: view,
            kind: Some(engine_event::Kind::PageActivityChanged(
                PageActivityChanged {
                    full_screen: true,
                    plays_video: video,
                    ..PageActivityChanged::default()
                },
            )),
        };
        assert!(!on_leave(&shell), "a film in the page");

        // The film full screen, and playing (D3).
        shell.report(full(true));
        shell.settle().await;
        assert!(on_leave(&shell));
        // Full screen, with no film that plays.
        shell.report(full(false));
        shell.settle().await;
        assert!(!on_leave(&shell));
        shell.report(full(true));
        shell.settle().await;
        assert!(on_leave(&shell));

        // Another tab in front: the page the window shows has none.
        let news = shell.open_tab(window, NEWS).await;
        assert!(!on_leave(&shell));
        ack(&shell.activate_tab(film).await);
        shell.report(full(true));
        shell.settle().await;
        assert!(on_leave(&shell));
        ack(&shell.activate_tab(news).await);
        assert!(!on_leave(&shell));
    });
}
