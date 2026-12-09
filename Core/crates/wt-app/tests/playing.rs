//! What is playing (110), through the contract, against the scripted
//! engine: which tab a window says is playing, the person's pause and play,
//! what the engine is asked, and when it is all forgotten.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test's helpers fail the test the way its assertions do"
)]

use wt_proto::v1::{
    CreateSpace, OpenAddress, PauseSound, PlaySound, SleepOthers, Subscribe, SwitchSpace,
    WindowTopic, host_request, request, response, subscribe,
};
use wt_testkit::{FakeEngine, FakeShell, png, run};

const SONG: &str = "https://music.example.com/song";
const FILM: &str = "https://films.example.com/film";
const NEWS: &str = "https://news.example.com/";

fn web(shell: &mut FakeShell) {
    shell.engine.page(SONG, "A Song");
    shell.engine.page(FILM, "A Film");
    shell.engine.page(NEWS, "News");
}

/// What a window says is playing: the tab, and whether it is paused.
fn playing(shell: &FakeShell, subscription: u64) -> Option<(u64, bool)> {
    shell
        .window(subscription)
        .playing
        .map(|playing| (playing.tab.expect("the tab").tab_id, playing.paused))
}

/// The web view of the tab a window has in front.
fn in_front(shell: &FakeShell, subscription: u64) -> u64 {
    shell
        .window(subscription)
        .tab
        .expect("a window has a tab")
        .web_view_id
}

/// The adapter says whether a web view's page plays sound, and nothing else.
async fn plays(shell: &mut FakeShell, web_view: u64, sound: bool) {
    shell.report(FakeEngine::page_activity(web_view, sound, false, false));
    shell.settle().await;
}

async fn pause(shell: &mut FakeShell, tab: u64) -> response::Kind {
    shell
        .request(request::Kind::PauseSound(PauseSound { tab_id: tab }))
        .await
}

async fn play(shell: &mut FakeShell, tab: u64) -> response::Kind {
    shell
        .request(request::Kind::PlaySound(PlaySound { tab_id: tab }))
        .await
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

/// A window whose tab plays the song: the window, the tab, its web view and
/// the subscription.
async fn a_song_playing(shell: &mut FakeShell) -> (u64, u64, u64, u64) {
    let (window, tab, subscription) = shell.open_window().await;
    shell.submit(tab, SONG).await;
    let view = in_front(shell, subscription);
    plays(shell, view, true).await;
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

#[test]
fn nothing_is_playing_until_a_page_says_so_and_the_tab_whose_sound_began_last_is_the_windows() {
    run(async {
        let mut shell = FakeShell::fake();
        web(&mut shell);
        let (window, song, subscription) = shell.open_window().await;
        shell.submit(song, SONG).await;
        let song_view = in_front(&shell, subscription);
        assert_eq!(
            playing(&shell, subscription),
            None,
            "a page that plays nothing"
        );

        shell.report(FakeEngine::icon_received(song_view, &png(16, 16, 1), SONG));
        plays(&mut shell, song_view, true).await;
        assert_eq!(playing(&shell, subscription), Some((song, false)));
        let said = shell.window(subscription).playing.expect("playing");
        let tab = said.tab.expect("the tab");
        let strip = shell.window(subscription).tabs.remove(0);
        assert_eq!(
            (tab.title.as_str(), tab.icon_id),
            ("A Song", strip.icon_id),
            "the tab as the strip shows it, its icon too"
        );
        assert_ne!(tab.icon_id, 0);
        assert_eq!(said.space_id, shell.window(subscription).space_id);

        // A film begins in another tab: it began last, and is the window's.
        let film = shell.open_tab(window, FILM).await;
        let film_view = in_front(&shell, subscription);
        plays(&mut shell, film_view, true).await;
        assert_eq!(playing(&shell, subscription), Some((film, false)));
        // The song's page says something else of itself (it was typed in), and
        // that it plays still: it has not begun again.
        shell.report(FakeEngine::page_activity(song_view, true, false, true));
        shell.settle().await;
        assert_eq!(playing(&shell, subscription), Some((film, false)));
        // The film stops by itself: the song plays still, and is the window's.
        plays(&mut shell, film_view, false).await;
        assert_eq!(playing(&shell, subscription), Some((song, false)));
        // The song begins again after the film: it began last.
        plays(&mut shell, film_view, true).await;
        plays(&mut shell, song_view, false).await;
        plays(&mut shell, song_view, true).await;
        assert_eq!(playing(&shell, subscription), Some((song, false)));
        // Everything stops: nothing is playing.
        plays(&mut shell, song_view, false).await;
        plays(&mut shell, film_view, false).await;
        assert_eq!(playing(&shell, subscription), None);

        // Said again as it was, nothing is told again.
        let told = shell.snapshots(subscription).len();
        plays(&mut shell, song_view, false).await;
        assert_eq!(shell.snapshots(subscription).len(), told);
    });
}

#[test]
fn a_tab_of_another_space_is_the_windows_and_another_windows_is_never() {
    run(async {
        let mut shell = FakeShell::fake();
        web(&mut shell);
        let (window, _, subscription) = shell.open_window().await;
        let first_space = shell.window(subscription).space_id;
        let answer = shell
            .request(request::Kind::CreateSpace(CreateSpace {
                name: "Music".to_owned(),
                share_logins_with: 0,
                colour: String::new(),
                icon: String::new(),
            }))
            .await;
        let response::Kind::SpaceCreated(made) = answer else {
            panic!("a Space, not {answer:?}");
        };
        let switched = shell
            .request(request::Kind::SwitchSpace(SwitchSpace {
                window_id: window,
                space_id: made.space_id,
            }))
            .await;
        ack(&switched);
        let song = shell.open_tab(window, SONG).await;
        let view = in_front(&shell, subscription);
        plays(&mut shell, view, true).await;
        assert_eq!(playing(&shell, subscription), Some((song, false)));

        // The window shows its first Space again: the song is still what is playing,
        // in the Space it is in.
        let back = shell
            .request(request::Kind::SwitchSpace(SwitchSpace {
                window_id: window,
                space_id: first_space,
            }))
            .await;
        ack(&back);
        assert_eq!(shell.window(subscription).space_id, first_space);
        let said = shell.window(subscription).playing.expect("playing");
        assert_eq!(said.tab.expect("the tab").tab_id, song);
        assert_eq!(said.space_id, made.space_id);

        // Another window says nothing of it.
        let (_, _, other) = shell.open_window().await;
        assert_eq!(playing(&shell, other), None);
        assert_eq!(playing(&shell, subscription), Some((song, false)));
    });
}

#[test]
fn pause_marks_the_tab_paused_at_once_and_asks_its_engine_and_the_row_stays_when_the_page_goes_quiet()
 {
    run(async {
        let mut shell = FakeShell::fake();
        web(&mut shell);
        let (window, song, view, subscription) = a_song_playing(&mut shell).await;
        let told = shell.snapshots(subscription).len();

        // Sent, with the engine's answer held back: the window says it is paused
        // already, and the engine was asked at once.
        shell.hold_host = true;
        let asked = shell.send(request::Kind::PauseSound(PauseSound { tab_id: song }));
        shell.settle().await;
        assert_eq!(playing(&shell, subscription), Some((song, true)));
        assert!(
            shell.snapshots(subscription).len() > told,
            "the window is told at once"
        );
        assert!(
            shell.take_response(asked).is_none(),
            "answered once the engine has"
        );
        assert!(
            matches!(
                shell.host_requests.last(),
                Some(host_request::Kind::WebViewSound(sound)) if sound.web_view_id == view && sound.pause
            ),
            "its engine is asked to pause"
        );
        shell.release_host();
        shell.settle().await;
        ack(&shell.take_response(asked).expect("answered"));
        assert_eq!(shell.engine.sounds, [(view, true)]);

        // The page says it plays nothing now: the row stays, paused.
        plays(&mut shell, view, false).await;
        assert_eq!(playing(&shell, subscription), Some((song, true)));

        // Paused again: answered, and nothing more is asked.
        ack(&pause(&mut shell, song).await);
        assert_eq!(shell.engine.sounds, [(view, true)]);
        assert_eq!(playing(&shell, subscription), Some((song, true)));

        // A film begins in another tab after it: the film is the window's, and
        // the paused song's page saying again that it plays nothing changes
        // that not. When the film stops by itself, the song is the window's
        // again, paused.
        let film = shell.open_tab(window, FILM).await;
        let film_view = in_front(&shell, subscription);
        plays(&mut shell, film_view, true).await;
        assert_eq!(playing(&shell, subscription), Some((film, false)));
        shell.report(FakeEngine::page_activity(view, false, false, true));
        shell.settle().await;
        assert_eq!(playing(&shell, subscription), Some((film, false)));
        plays(&mut shell, film_view, false).await;
        assert_eq!(playing(&shell, subscription), Some((song, true)));
    });
}

#[test]
fn play_asks_the_engine_and_the_tab_plays_until_its_page_says_otherwise() {
    run(async {
        let mut shell = FakeShell::fake();
        web(&mut shell);
        let (_, song, view, subscription) = a_song_playing(&mut shell).await;
        ack(&pause(&mut shell, song).await);
        plays(&mut shell, view, false).await;

        // Played again: asked of the engine, and said as playing at once.
        ack(&play(&mut shell, song).await);
        assert_eq!(shell.engine.sounds, [(view, true), (view, false)]);
        assert_eq!(playing(&shell, subscription), Some((song, false)));
        // The page plays: it is playing.
        plays(&mut shell, view, true).await;
        assert_eq!(playing(&shell, subscription), Some((song, false)));

        // Paused and played again, and the page says it plays nothing (a player
        // gone, or one the engine would not start): the row goes.
        ack(&pause(&mut shell, song).await);
        plays(&mut shell, view, false).await;
        ack(&play(&mut shell, song).await);
        assert_eq!(playing(&shell, subscription), Some((song, false)));
        plays(&mut shell, view, false).await;
        assert_eq!(playing(&shell, subscription), None);
        // And there is nothing to play again.
        assert_eq!(
            refused(play(&mut shell, song).await),
            ("sound.none".to_owned(), "tab_id".to_owned())
        );
    });
}

#[test]
fn a_pause_in_the_page_itself_takes_the_row_away_and_a_sound_that_plays_again_is_not_paused() {
    run(async {
        let mut shell = FakeShell::fake();
        web(&mut shell);
        let (_, song, view, subscription) = a_song_playing(&mut shell).await;
        // Paused by the page's own controls, or its own script: nothing plays.
        plays(&mut shell, view, false).await;
        assert_eq!(playing(&shell, subscription), None);
        assert_eq!(
            refused(pause(&mut shell, song).await),
            ("sound.none".to_owned(), "tab_id".to_owned())
        );

        // Paused from the window, then played from the page itself: it plays, and
        // is no longer paused. Played from the window then, nothing is asked.
        plays(&mut shell, view, true).await;
        ack(&pause(&mut shell, song).await);
        plays(&mut shell, view, false).await;
        plays(&mut shell, view, true).await;
        assert_eq!(playing(&shell, subscription), Some((song, false)));
        let asked = shell.engine.sounds.len();
        assert_eq!(
            refused(play(&mut shell, song).await),
            ("sound.none".to_owned(), "tab_id".to_owned())
        );
        assert_eq!(shell.engine.sounds.len(), asked);
    });
}

#[test]
fn a_paused_tab_is_forgotten_when_its_page_goes_on_its_renderer_goes_or_it_sleeps_or_closes() {
    run(async {
        let mut shell = FakeShell::fake();
        web(&mut shell);
        let (window, song, view, subscription) = a_song_playing(&mut shell).await;

        // Another page commits in the tab: nothing is playing, nor paused.
        ack(&pause(&mut shell, song).await);
        plays(&mut shell, view, false).await;
        shell.submit(song, NEWS).await;
        assert_eq!(playing(&shell, subscription), None);
        assert_eq!(
            refused(play(&mut shell, song).await),
            ("sound.none".to_owned(), "tab_id".to_owned())
        );

        // Its renderer goes.
        plays(&mut shell, view, true).await;
        ack(&pause(&mut shell, song).await);
        shell.report(FakeEngine::renderer_gone(view));
        shell.settle().await;
        assert_eq!(playing(&shell, subscription), None);

        // A paused tab out of sight sleeps as any tab that plays nothing (D5).
        shell.submit(song, SONG).await;
        let view = in_front(&shell, subscription);
        plays(&mut shell, view, true).await;
        ack(&pause(&mut shell, song).await);
        plays(&mut shell, view, false).await;
        let news = shell.open_tab(window, NEWS).await;
        assert_eq!(playing(&shell, subscription), Some((song, true)));
        let slept = shell
            .request(request::Kind::SleepOthers(SleepOthers {
                window_id: window,
            }))
            .await;
        ack(&slept);
        assert_eq!(playing(&shell, subscription), None, "asleep, its row goes");
        assert_eq!(
            refused(pause(&mut shell, song).await),
            ("sound.none".to_owned(), "tab_id".to_owned()),
            "an asleep tab plays nothing"
        );

        // Closed.
        let news_view = in_front(&shell, subscription);
        plays(&mut shell, news_view, true).await;
        ack(&pause(&mut shell, news).await);
        assert_eq!(playing(&shell, subscription), Some((news, true)));
        ack(&shell.close_tab(news).await);
        assert_eq!(playing(&shell, subscription), None);
    });
}

#[test]
fn refusals_change_nothing_and_ask_nothing() {
    run(async {
        let mut shell = FakeShell::fake();
        web(&mut shell);
        let (_, tab, subscription) = shell.open_window().await;
        shell.submit(tab, NEWS).await;
        let told = shell.snapshots(subscription).len();
        assert_eq!(
            refused(pause(&mut shell, 4242).await),
            ("tab.unknown".to_owned(), "tab_id".to_owned())
        );
        assert_eq!(
            refused(play(&mut shell, 4242).await),
            ("tab.unknown".to_owned(), "tab_id".to_owned())
        );
        assert_eq!(
            refused(pause(&mut shell, tab).await),
            ("sound.none".to_owned(), "tab_id".to_owned()),
            "a page that plays nothing"
        );
        assert_eq!(
            refused(play(&mut shell, tab).await),
            ("sound.none".to_owned(), "tab_id".to_owned()),
            "a tab that was not paused"
        );
        assert!(shell.engine.sounds.is_empty());
        assert_eq!(shell.snapshots(subscription).len(), told);
    });
}

#[test]
fn what_the_engine_does_not_do_is_taken_back() {
    run(async {
        let mut shell = FakeShell::fake();
        web(&mut shell);
        let (_, song, view, subscription) = a_song_playing(&mut shell).await;
        shell.engine.cannot_pause = true;
        // Not paused: the window does not say it is.
        assert_eq!(refused(pause(&mut shell, song).await).0, "host.unsupported");
        assert_eq!(playing(&shell, subscription), Some((song, false)));

        // Paused where the engine could, and not played again where it cannot:
        // paused still.
        shell.engine.cannot_pause = false;
        ack(&pause(&mut shell, song).await);
        plays(&mut shell, view, false).await;
        shell.engine.cannot_pause = true;
        assert_eq!(refused(play(&mut shell, song).await).0, "host.unsupported");
        assert_eq!(playing(&shell, subscription), Some((song, true)));

        // Asked to play, and the page says it plays (by its own controls) before
        // the engine has answered, which it then does not: what the page said
        // stands.
        shell.hold_host = true;
        let asked = shell.send(request::Kind::PlaySound(PlaySound { tab_id: song }));
        shell.settle().await;
        plays(&mut shell, view, true).await;
        shell.release_host();
        shell.settle().await;
        assert_eq!(
            refused(shell.take_response(asked).expect("answered")).0,
            "host.unsupported"
        );
        assert_eq!(playing(&shell, subscription), Some((song, false)));
    });
}

#[test]
fn a_private_windows_tabs_are_its_own_and_a_quick_window_says_nothing() {
    run(async {
        let mut shell = FakeShell::fake();
        web(&mut shell);
        let (window, tab, subscription) = shell.open_window().await;
        shell.submit(tab, NEWS).await;

        // A private window's song is the private window's alone.
        let (_, private_tab, private) = shell.open_private_window().await;
        shell.submit(private_tab, SONG).await;
        let private_view = in_front(&shell, private);
        plays(&mut shell, private_view, true).await;
        assert_eq!(playing(&shell, private), Some((private_tab, false)));
        assert_eq!(playing(&shell, subscription), None);

        // A Quick window's page plays: neither it nor the window it came from
        // says so. It is for one link, and in no row.
        let answer = shell
            .request(request::Kind::OpenAddress(OpenAddress {
                window_id: window,
                url: FILM.to_owned(),
                draws_quick_window: true,
            }))
            .await;
        let response::Kind::QuickWindowOpened(opened) = answer else {
            panic!("a Quick window, not {answer:?}");
        };
        let quick = subscribe_to(&mut shell, opened.window_id).await;
        let quick_view = in_front(&shell, quick);
        plays(&mut shell, quick_view, true).await;
        assert_eq!(playing(&shell, quick), None);
        assert_eq!(playing(&shell, subscription), None);
    });
}
