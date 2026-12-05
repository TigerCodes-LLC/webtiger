//! A tab put beside the pages the tab in front is shown with (095): a tab of
//! the row let go at a side of them. Through the contract, against the
//! scripted engine: of no split, the two are made one, the tab put beside
//! first or last, half and half, and in front; of a split of two, the tab is
//! its third page, first or last, and the split is shared evenly anew;
//! refused, changing nothing, for a tab there is none of, the tab in front
//! itself, a tab of another row, a split of three, and a tab of a split;
//! woken when it is asleep; undone as a split made; kept across a quit; and
//! in a private window.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test's helpers fail the test the way its assertions do"
)]

use std::path::Path;

use wt_proto::v1::{
    EndSplit, PutBeside, SetSplitShares, SplitTab, host_request, request, response,
};
use wt_testkit::{FakeShell, run};

const MAIL: &str = "https://mail.example.com/";
const BOARD: &str = "https://board.example.com/";
const NEWS: &str = "https://news.example.com/";
const STORY: &str = "https://news.example.com/story";
/// The minutes a tab is out of sight before it sleeps (053 D1).
const SLEEP_AFTER: usize = 30;

fn web(shell: &mut FakeShell) {
    shell.engine.page(MAIL, "Mail");
    shell.engine.page(BOARD, "Board");
    shell.engine.page(NEWS, "News");
    shell.engine.page(STORY, "A story");
}

/// The app over the store in a folder: dropping it and starting another
/// there is a quit and a start.
fn start(folder: &Path) -> FakeShell {
    let mut shell = FakeShell::live(folder);
    web(&mut shell);
    shell
}

fn name(title: &str) -> String {
    if title.is_empty() {
        "(empty)".to_owned()
    } else {
        title.to_owned()
    }
}

/// The tabs a window is told to draw, in order: each by its name, and `|`
/// where it is of a split.
fn row(shell: &FakeShell, subscription: u64) -> Vec<String> {
    shell
        .window(subscription)
        .tabs
        .into_iter()
        .map(|tab| {
            format!(
                "{}{}",
                name(&tab.title),
                if tab.split_id == 0 { "" } else { " |" }
            )
        })
        .collect()
}

/// The pages a window is told it shows side by side, in order: each by its
/// name, with `*` for the one in use, and its share of the width.
fn panes(shell: &FakeShell, subscription: u64) -> Vec<String> {
    let window = shell.window(subscription);
    let front = window.tab.as_ref().map_or(0, |tab| tab.tab_id);
    window
        .panes
        .into_iter()
        .map(|pane| {
            format!(
                "{}{} {}",
                name(&pane.title),
                if pane.tab_id == front { " *" } else { "" },
                pane.share,
            )
        })
        .collect()
}

/// The tabs of a window that are asleep, by their names.
fn asleep(shell: &FakeShell, subscription: u64) -> Vec<String> {
    shell
        .window(subscription)
        .tabs
        .into_iter()
        .filter(|tab| tab.asleep)
        .map(|tab| name(&tab.title))
        .collect()
}

/// What the shell was asked of web views' pages since `mark`, in order: a
/// load, or a wake from a state, each by its address.
fn woken(shell: &FakeShell, mark: usize) -> Vec<String> {
    shell
        .host_requests
        .iter()
        .skip(mark)
        .filter_map(|request| match request {
            host_request::Kind::WebViewLoad(load) => Some(format!("load {}", load.url)),
            host_request::Kind::WebViewRestore(restore) => Some(format!("restore {}", restore.url)),
            _ => None,
        })
        .collect()
}

/// The tab in front, by its name.
fn front(shell: &FakeShell, subscription: u64) -> String {
    name(&shell.window(subscription).tab.expect("a tab").title)
}

/// The pages the shell was asked to load, and the web views it was asked to
/// destroy.
fn work_done(shell: &FakeShell) -> (usize, usize) {
    let count = |wanted: fn(&host_request::Kind) -> bool| {
        shell
            .host_requests
            .iter()
            .filter(|request| wanted(request))
            .count()
    };
    (
        count(|request| matches!(request, host_request::Kind::WebViewLoad(_))),
        count(|request| matches!(request, host_request::Kind::WebViewDestroy(_))),
    )
}

fn code(answer: response::Kind) -> (String, String) {
    match answer {
        response::Kind::Error(error) => (error.code, error.field),
        other => panic!("expected an error, got {other:?}"),
    }
}

fn refused(code: &str, field: &str) -> (String, String) {
    (code.to_owned(), field.to_owned())
}

fn acked(answer: &response::Kind) {
    assert!(matches!(answer, response::Kind::Ack(_)), "{answer:?}");
}

async fn ask_put(shell: &mut FakeShell, tab: u64, front: u64, first: bool) -> response::Kind {
    shell
        .request(request::Kind::PutBeside(PutBeside {
            tab_id: tab,
            front_tab_id: front,
            first,
        }))
        .await
}

/// Puts a tab beside the pages of another, which is to be done: the split's
/// number, and the tab that is in front.
async fn put(shell: &mut FakeShell, tab: u64, front: u64, first: bool) -> (u64, u64) {
    match ask_put(shell, tab, front, first).await {
        response::Kind::SplitMade(made) => (made.split_id, made.tab_id),
        other => panic!("expected a split, got {other:?}"),
    }
}

/// Makes a split of a tab and another, as "Split View" with a tab named.
async fn split(shell: &mut FakeShell, tab: u64, beside: u64) -> u64 {
    match shell
        .request(request::Kind::SplitTab(SplitTab {
            tab_id: tab,
            beside_tab_id: beside,
        }))
        .await
    {
        response::Kind::SplitMade(made) => made.split_id,
        other => panic!("expected a split, got {other:?}"),
    }
}

async fn end_split(shell: &mut FakeShell, tab: u64) {
    acked(
        &shell
            .request(request::Kind::EndSplit(EndSplit { tab_id: tab }))
            .await,
    );
}

/// Asks for shares for the split a tab is of, which is to be done.
async fn share(shell: &mut FakeShell, tab: u64, shares: &[u32]) {
    acked(
        &shell
            .request(request::Kind::SetSplitShares(SetSplitShares {
                tab_id: tab,
                shares: shares.to_vec(),
            }))
            .await,
    );
}

/// A window with four tabs, Mail, Board, News and A story, the last in
/// front.
async fn four_tabs(shell: &mut FakeShell) -> (u64, u64, [u64; 4]) {
    web(shell);
    let (window, mail, subscription) = shell.open_window().await;
    shell.submit(mail, MAIL).await;
    let board = shell.open_tab(window, BOARD).await;
    let news = shell.open_tab(window, NEWS).await;
    let story = shell.open_tab(window, STORY).await;
    (window, subscription, [mail, board, news, story])
}

#[test]
fn a_tab_put_beside_one_of_no_split_is_drawn_first_or_last_half_and_half_and_in_front() {
    run(async {
        let mut shell = FakeShell::fake();
        let (_, subscription, [mail, board, news, story]) = four_tabs(&mut shell).await;
        let work = work_done(&shell);

        // Board let go at the end of the page in front: drawn after it, half
        // and half, and the one in use. The row's order is as it was.
        let (made, in_front) = put(&mut shell, board, story, false).await;
        assert_eq!(in_front, board);
        assert_eq!(panes(&shell, subscription), ["A story 500", "Board * 500"]);
        assert_eq!(front(&shell, subscription), "Board");
        assert_eq!(
            row(&shell, subscription),
            ["Mail", "Board |", "News", "A story |"]
        );
        assert_eq!(shell.window(subscription).undo_arrangement, "split.made");
        // Nothing was loaded for it, nor put away: both pages were there.
        assert_eq!(work_done(&shell), work);

        // Ended, and Mail let go at the start of the page in front: drawn
        // first, and the one in use; a split of its own.
        end_split(&mut shell, board).await;
        acked(&shell.activate_tab(news).await);
        let (other, in_front) = put(&mut shell, mail, news, true).await;
        assert_eq!(in_front, mail);
        assert_ne!(other, made);
        assert_eq!(panes(&shell, subscription), ["Mail * 500", "News 500"]);
        assert_eq!(
            row(&shell, subscription),
            ["Mail |", "Board", "News |", "A story"]
        );
    });
}

#[test]
fn a_tab_put_beside_a_split_of_two_is_its_third_page_first_or_last_shared_evenly_anew() {
    run(async {
        let mut shell = FakeShell::fake();
        let (_, subscription, [mail, board, news, story]) = four_tabs(&mut shell).await;
        let made = split(&mut shell, mail, board).await;
        share(&mut shell, mail, &[700, 300]).await;
        assert_eq!(panes(&shell, subscription), ["Mail * 700", "Board 300"]);

        // News let go at the start: the first of three, a third each, the
        // split the one it was, and News the one in use.
        let (same, in_front) = put(&mut shell, news, mail, true).await;
        assert_eq!((same, in_front), (made, news));
        assert_eq!(
            panes(&shell, subscription),
            ["News * 333", "Mail 333", "Board 334"]
        );

        // Of a split of two whose page in use is the first, a tab let go at
        // the end is drawn after the last, not after the page in use.
        end_split(&mut shell, news).await;
        split(&mut shell, mail, board).await;
        put(&mut shell, story, mail, false).await;
        assert_eq!(
            panes(&shell, subscription),
            ["Mail 333", "Board 333", "A story * 334"]
        );
        assert_eq!(front(&shell, subscription), "A story");
    });
}

#[test]
fn what_is_refused_changes_nothing() {
    run(async {
        let mut shell = FakeShell::fake();
        let (_, subscription, [mail, board, news, story]) = four_tabs(&mut shell).await;
        let (_, other, _) = shell.open_window().await;
        split(&mut shell, mail, board).await;
        acked(&shell.activate_tab(story).await);
        let row_was = row(&shell, subscription);
        let work = work_done(&shell);

        // A tab there is none of, either one.
        assert_eq!(
            code(ask_put(&mut shell, 999, story, true).await),
            refused("tab.unknown", "tab_id")
        );
        assert_eq!(
            code(ask_put(&mut shell, news, 999, true).await),
            refused("tab.unknown", "front_tab_id")
        );
        // The tab in front beside itself.
        assert_eq!(
            code(ask_put(&mut shell, story, story, false).await),
            refused("split.same_tab", "tab_id")
        );
        // A tab of another row: another window's.
        assert_eq!(
            code(ask_put(&mut shell, other, story, false).await),
            refused("split.another_row", "tab_id")
        );
        // A tab of a split: it is shown with its own.
        assert_eq!(
            code(ask_put(&mut shell, board, story, false).await),
            refused("split.already", "tab_id")
        );
        assert_eq!(row(&shell, subscription), row_was);
        assert_eq!(front(&shell, subscription), "A story");
        assert_eq!(work_done(&shell), work);

        // A split of three: three are the most (093).
        split(&mut shell, mail, news).await;
        assert_eq!(panes(&shell, subscription).len(), 3);
        let row_three = row(&shell, subscription);
        let work_three = work_done(&shell);
        assert_eq!(
            code(ask_put(&mut shell, story, mail, true).await),
            refused("split.full", "tab_id")
        );
        assert_eq!(row(&shell, subscription), row_three);
        assert_eq!(front(&shell, subscription), "Mail");
        assert_eq!(work_done(&shell), work_three);
    });
}

#[test]
fn a_tab_put_beside_that_is_asleep_is_woken() {
    run(async {
        let mut shell = FakeShell::fake();
        let (_, subscription, [mail, _, _, story]) = four_tabs(&mut shell).await;
        // Half an hour out of sight: every tab but the one in front sleeps.
        for _ in 0..SLEEP_AFTER {
            shell.a_minute_passes().await;
        }
        assert_eq!(asleep(&shell, subscription), ["Mail", "Board", "News"]);

        // Mail put beside it is woken where it was, and nothing else.
        let mark = shell.host_requests.len();
        put(&mut shell, mail, story, true).await;
        assert_eq!(woken(&shell, mark), [format!("restore {MAIL}")]);
        assert_eq!(asleep(&shell, subscription), ["Board", "News"]);
        assert_eq!(panes(&shell, subscription), ["Mail * 500", "A story 500"]);
    });
}

#[test]
fn an_undo_takes_the_tab_put_beside_out_of_the_split() {
    run(async {
        let mut shell = FakeShell::fake();
        let (window, subscription, [mail, board, news, story]) = four_tabs(&mut shell).await;
        // Of no split: undone, no split, and every tab in the row still.
        put(&mut shell, board, story, true).await;
        acked(&shell.undo_arrangement(window).await);
        assert_eq!(panes(&shell, subscription), [] as [&str; 0]);
        assert_eq!(
            row(&shell, subscription),
            ["Mail", "Board", "News", "A story"]
        );

        // Of a split of two: undone, the two there were, sharing as they did.
        split(&mut shell, mail, news).await;
        share(&mut shell, mail, &[600, 400]).await;
        put(&mut shell, story, mail, false).await;
        assert_eq!(panes(&shell, subscription).len(), 3);
        acked(&shell.undo_arrangement(window).await);
        // (An undo leaves the tab in front as it is: A story, of no split now.)
        assert_eq!(front(&shell, subscription), "A story");
        acked(&shell.activate_tab(mail).await);
        assert_eq!(panes(&shell, subscription), ["Mail * 600", "News 400"]);
        assert_eq!(shell.window(subscription).undo_arrangement, "split.made");
    });
}

#[test]
fn a_split_made_so_is_kept_across_a_quit() {
    run(async {
        let folder = tempfile::tempdir().unwrap();
        let mut shell = start(folder.path());
        let (_, subscription, [_, board, _, story]) = four_tabs(&mut shell).await;
        put(&mut shell, board, story, true).await;
        assert_eq!(panes(&shell, subscription), ["Board * 500", "A story 500"]);
        drop(shell);

        let mut shell = start(folder.path());
        let (_, _, subscription) = shell.open_window().await;
        assert_eq!(panes(&shell, subscription), ["Board * 500", "A story 500"]);
    });
}

#[test]
fn a_private_windows_tabs_are_put_beside_as_any() {
    run(async {
        let mut shell = FakeShell::fake();
        web(&mut shell);
        let (private, first, subscription) = shell.open_private_window().await;
        shell.submit(first, NEWS).await;
        let second = shell.open_tab(private, STORY).await;
        put(&mut shell, first, second, false).await;
        assert_eq!(panes(&shell, subscription), ["A story 500", "News * 500"]);
    });
}
