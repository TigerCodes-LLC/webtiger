//! Split view (084): a split is there after a quit. Through the contract,
//! against the scripted engine and a store on disk: the tabs that were shown
//! together are shown together again, in the order they were drawn, and
//! both are loaded when the split is what the window shows; a split that
//! was out of sight comes back out of sight; and what a store that was
//! meddled with says of a split that is none is taken for none.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test's helpers fail the test the way its assertions do"
)]

use std::path::Path;

use wt_proto::v1::{SplitTab, host_request, request, response};
use wt_store::Store;
use wt_testkit::{FakeShell, run};

const MAIL: &str = "https://mail.example.com/";
const BOARD: &str = "https://board.example.com/";
const NEWS: &str = "https://news.example.com/";
const STORY: &str = "https://news.example.com/story";
const NOTES: &str = "https://notes.example.com/";

/// The app, started over the store in a folder: dropping it and starting
/// another there is a quit, or a crash, and a start.
fn start(folder: &Path) -> FakeShell {
    let mut shell = FakeShell::live(folder);
    shell.engine.page(MAIL, "Mail");
    shell.engine.page(BOARD, "Board");
    shell.engine.page(NEWS, "News");
    shell.engine.page(STORY, "A story");
    shell.engine.page(NOTES, "Notes");
    shell
}

/// The tabs a window is told to draw, in order: each by its name, `z`
/// asleep, and `|a`, `|b`… the split it is of, lettered as they are met.
fn row(shell: &FakeShell, subscription: u64) -> Vec<String> {
    let mut met: Vec<u64> = Vec::new();
    shell
        .window(subscription)
        .tabs
        .into_iter()
        .map(|tab| {
            let split = match tab.split_id {
                0 => String::new(),
                id => {
                    let place = met.iter().position(|one| *one == id).unwrap_or_else(|| {
                        met.push(id);
                        met.len() - 1
                    });
                    format!(
                        " |{}",
                        char::from(b'a' + u8::try_from(place).expect("few splits"))
                    )
                }
            };
            format!("{}{}{split}", tab.title, if tab.asleep { " z" } else { "" })
        })
        .collect()
}

/// The pages a window is told it shows side by side: each by its name, `*`
/// the one in use, `-` one with no web view.
fn panes(shell: &FakeShell, subscription: u64) -> Vec<String> {
    let window = shell.window(subscription);
    let front = window.tab.as_ref().map_or(0, |tab| tab.tab_id);
    window
        .panes
        .into_iter()
        .map(|pane| {
            format!(
                "{}{}{}",
                pane.title,
                if pane.tab_id == front { " *" } else { "" },
                if pane.web_view_id == 0 { " -" } else { "" },
            )
        })
        .collect()
}

/// The addresses the shell was asked to load, sorted.
fn loads(shell: &FakeShell) -> Vec<String> {
    let mut asked: Vec<String> = shell
        .host_requests
        .iter()
        .filter_map(|request| match request {
            host_request::Kind::WebViewLoad(load) => Some(load.url.clone()),
            host_request::Kind::WebViewRestore(restore) => Some(restore.url.clone()),
            _ => None,
        })
        .collect();
    asked.sort();
    asked
}

fn acked(answer: &response::Kind) {
    assert!(matches!(answer, response::Kind::Ack(_)), "{answer:?}");
}

async fn split(shell: &mut FakeShell, tab: u64, beside: u64) {
    let answer = shell
        .request(request::Kind::SplitTab(SplitTab {
            tab_id: tab,
            beside_tab_id: beside,
        }))
        .await;
    assert!(matches!(answer, response::Kind::SplitMade(_)), "{answer:?}");
}

/// A window with four tabs, Mail, Board, News and A story, the last in
/// front.
async fn four_tabs(shell: &mut FakeShell) -> (u64, [u64; 4]) {
    let (window, mail, subscription) = shell.open_window().await;
    shell.submit(mail, MAIL).await;
    let board = shell.open_tab(window, BOARD).await;
    let news = shell.open_tab(window, NEWS).await;
    let story = shell.open_tab(window, STORY).await;
    (subscription, [mail, board, news, story])
}

#[test]
fn a_split_that_was_shown_is_shown_again_after_a_quit_with_both_its_pages_loaded() {
    run(async {
        let folder = tempfile::tempdir().unwrap();
        let mut shell = start(folder.path());
        let (subscription, [mail, _, news, _]) = four_tabs(&mut shell).await;
        // News, and Mail beside it: drawn in that order, though Mail is
        // before News in the row.
        split(&mut shell, news, mail).await;
        assert_eq!(panes(&shell, subscription), ["News *", "Mail"]);
        // A crash: nothing is closed, nothing is said.
        drop(shell);

        let mut shell = start(folder.path());
        let (_, _, subscription) = shell.open_window().await;
        // The same two, in the same order, the same one in use; and the row
        // as it was. Both are in sight, and both are loaded: the tabs out of
        // sight sleep on, as ever (009).
        assert_eq!(
            row(&shell, subscription),
            ["Mail |a", "Board z", "News |a", "A story z"]
        );
        assert_eq!(panes(&shell, subscription), ["News *", "Mail"]);
        assert_eq!(loads(&shell), [MAIL, NEWS]);
    });
}

#[test]
fn a_split_that_was_out_of_sight_comes_back_out_of_sight_and_wakes_when_it_is_shown() {
    run(async {
        let folder = tempfile::tempdir().unwrap();
        let mut shell = start(folder.path());
        let (subscription, [mail, board, news, story]) = four_tabs(&mut shell).await;
        split(&mut shell, mail, board).await;
        split(&mut shell, news, story).await;
        assert_eq!(
            row(&shell, subscription),
            ["Mail |a", "Board |a", "News |b", "A story |b"]
        );
        drop(shell);

        // Two splits, each its own: the one that was shown is shown, and
        // the other is asleep in both its tabs.
        let mut shell = start(folder.path());
        let (_, _, subscription) = shell.open_window().await;
        assert_eq!(
            row(&shell, subscription),
            ["Mail z |a", "Board z |a", "News |b", "A story |b"]
        );
        assert_eq!(panes(&shell, subscription), ["News *", "A story"]);
        assert_eq!(loads(&shell), [NEWS, STORY]);

        // Brought in front by either of its tabs, it wakes in both.
        let board = shell.window(subscription).tabs[1].tab_id;
        acked(&shell.activate_tab(board).await);
        assert_eq!(panes(&shell, subscription), ["Mail", "Board *"]);
        assert_eq!(loads(&shell), [BOARD, MAIL, NEWS, STORY]);
    });
}

#[test]
fn a_split_that_was_ended_or_lost_a_tab_is_none_after_a_quit() {
    run(async {
        let folder = tempfile::tempdir().unwrap();
        let mut shell = start(folder.path());
        let (subscription, [mail, board, news, story]) = four_tabs(&mut shell).await;
        split(&mut shell, mail, board).await;
        split(&mut shell, news, story).await;
        // One ended by closing a tab of it, which leaves the other in front.
        acked(&shell.close_tab(story).await);
        assert_eq!(row(&shell, subscription), ["Mail |a", "Board |a", "News"]);
        drop(shell);

        let mut shell = start(folder.path());
        let (_, _, subscription) = shell.open_window().await;
        assert_eq!(
            row(&shell, subscription),
            ["Mail z |a", "Board z |a", "News"]
        );
        assert_eq!(panes(&shell, subscription), [] as [&str; 0]);
        assert_eq!(loads(&shell), [NEWS]);
    });
}

#[test]
fn what_a_meddled_store_says_of_a_split_that_is_none_is_taken_for_none() {
    run(async {
        let folder = tempfile::tempdir().unwrap();
        let mut shell = start(folder.path());
        let (subscription, _) = four_tabs(&mut shell).await;
        let window = shell.window(subscription).window_id;
        shell.open_tab(window, NOTES).await;
        let space = shell.window(subscription).space_id;
        drop(shell);

        // A split of one tab; and one of four, of which the places say the
        // order: A story, Mail, Notes, Board.
        let mut store = Store::open(&folder.path().join("webtiger.sqlite")).unwrap();
        let space = wt_core::SpaceId(space);
        let mut tabs = store.saved_tabs(1, space).unwrap();
        assert_eq!(tabs.len(), 5);
        (tabs[0].split, tabs[0].split_place) = (7, 2);
        (tabs[1].split, tabs[1].split_place) = (7, 4);
        (tabs[2].split, tabs[2].split_place) = (3, 1);
        (tabs[3].split, tabs[3].split_place) = (7, 1);
        (tabs[4].split, tabs[4].split_place) = (7, 3);
        store.save_tabs(1, space, &tabs).unwrap();
        drop(store);

        // One tab is no split. Of four, the first three as they are drawn
        // are one: three pages are the most (093).
        let mut shell = start(folder.path());
        let (_, _, subscription) = shell.open_window().await;
        assert_eq!(
            row(&shell, subscription),
            ["Mail |a", "Board z", "News z", "A story |a", "Notes |a"]
        );
        assert_eq!(panes(&shell, subscription), ["A story", "Mail", "Notes *"]);
    });
}
