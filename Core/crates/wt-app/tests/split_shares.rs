//! A divider that moves (092): each page's share of a split's width.
//! Through the contract, against the scripted engine: a split is made half
//! and half; the shares asked for come to a thousand, each at least a fifth,
//! as near as can be to what was asked; nothing else changes; what is
//! refused changes nothing; a split's shares are kept across a quit, and a
//! split kept before there were shares is half and half; an undo brings an
//! ended split back with its shares, and a split made anew is half and half.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test's helpers fail the test the way its assertions do"
)]

use std::path::Path;

use wt_proto::v1::{EndSplit, SetSplitShares, SplitTab, WindowSnapshot, request, response};
use wt_store::Store;
use wt_testkit::{FakeShell, run};

const MAIL: &str = "https://mail.example.com/";
const BOARD: &str = "https://board.example.com/";
const NEWS: &str = "https://news.example.com/";

fn web(shell: &mut FakeShell) {
    shell.engine.page(MAIL, "Mail");
    shell.engine.page(BOARD, "Board");
    shell.engine.page(NEWS, "News");
}

/// The app over the store in a folder: dropping it and starting another
/// there is a quit and a start.
fn start(folder: &Path) -> FakeShell {
    let mut shell = FakeShell::live(folder);
    web(&mut shell);
    shell
}

/// The pages a window is told it shows side by side, in order: each by its
/// title, with its share of the width.
fn shares(shell: &FakeShell, subscription: u64) -> Vec<(String, u32)> {
    shell
        .window(subscription)
        .panes
        .into_iter()
        .map(|pane| (pane.title, pane.share))
        .collect()
}

fn code(answer: response::Kind) -> (String, String) {
    match answer {
        response::Kind::Error(error) => (error.code, error.field),
        other => panic!("expected an error, got {other:?}"),
    }
}

fn acked(answer: &response::Kind) {
    assert!(matches!(answer, response::Kind::Ack(_)), "{answer:?}");
}

async fn ask(shell: &mut FakeShell, tab: u64, asked: &[u32]) -> response::Kind {
    shell
        .request(request::Kind::SetSplitShares(SetSplitShares {
            tab_id: tab,
            shares: asked.to_vec(),
        }))
        .await
}

/// Asks for shares, which is to be done.
async fn set(shell: &mut FakeShell, tab: u64, asked: &[u32]) {
    acked(&ask(shell, tab, asked).await);
}

/// Makes a split of a tab and another: the split's number.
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

/// A window with three tabs, Mail, Board and News, the last in front: the
/// window, its subscription, and the tabs.
async fn three_tabs(shell: &mut FakeShell) -> (u64, u64, [u64; 3]) {
    let (window, mail, subscription) = shell.open_window().await;
    shell.submit(mail, MAIL).await;
    let board = shell.open_tab(window, BOARD).await;
    let news = shell.open_tab(window, NEWS).await;
    (window, subscription, [mail, board, news])
}

#[test]
fn a_split_is_made_half_and_half() {
    run(async {
        let mut shell = FakeShell::fake();
        web(&mut shell);
        let (_, subscription, [mail, board, _]) = three_tabs(&mut shell).await;
        assert_eq!(shares(&shell, subscription), []);

        split(&mut shell, mail, board).await;

        assert_eq!(
            shares(&shell, subscription),
            [("Mail".to_owned(), 500), ("Board".to_owned(), 500)]
        );
    });
}

#[test]
fn the_shares_asked_for_come_to_a_thousand_each_at_least_a_fifth() {
    run(async {
        let mut shell = FakeShell::fake();
        web(&mut shell);
        let (_, subscription, [mail, board, _]) = three_tabs(&mut shell).await;
        split(&mut shell, mail, board).await;

        for (asked, said) in [
            (vec![600, 400], [600, 400]),
            // In any unit: the widths a shell drew, in points; thirds.
            (vec![840, 360], [700, 300]),
            (vec![2, 1], [667, 333]),
            (vec![1, 2], [333, 667]),
            // Each half a thousandth over: what rounding leaves over is
            // taken from the last.
            (vec![601, 1399], [301, 699]),
            // A page has at least a fifth of the width.
            (vec![999, 1], [800, 200]),
            (vec![0, 5], [200, 800]),
            // Shares as large as a share can be.
            (vec![u32::MAX, u32::MAX], [500, 500]),
        ] {
            set(&mut shell, mail, &asked).await;
            assert_eq!(
                shares(&shell, subscription),
                [("Mail".to_owned(), said[0]), ("Board".to_owned(), said[1])],
                "{asked:?}"
            );
        }

        // Asked of the other tab of the split, they are the same split's.
        set(&mut shell, board, &[3, 1]).await;
        assert_eq!(
            shares(&shell, subscription),
            [("Mail".to_owned(), 750), ("Board".to_owned(), 250)]
        );
    });
}

#[test]
fn nothing_else_changes_and_nothing_is_asked_of_the_shell() {
    run(async {
        let mut shell = FakeShell::fake();
        web(&mut shell);
        let (_, subscription, [mail, board, _]) = three_tabs(&mut shell).await;
        split(&mut shell, mail, board).await;
        let before = shell.window(subscription);
        let asked = shell.host_requests.len();

        set(&mut shell, mail, &[650, 350]).await;

        let after = shell.window(subscription);
        let in_use =
            |window: &WindowSnapshot| window.tab.as_ref().map(|tab| (tab.tab_id, tab.web_view_id));
        let row = |window: &WindowSnapshot| -> Vec<(u64, u64, bool)> {
            window
                .tabs
                .iter()
                .map(|tab| (tab.tab_id, tab.split_id, tab.asleep))
                .collect()
        };
        let pages = |window: &WindowSnapshot| -> Vec<(u64, u64)> {
            window
                .panes
                .iter()
                .map(|pane| (pane.tab_id, pane.web_view_id))
                .collect()
        };
        assert_eq!(
            in_use(&after),
            in_use(&before),
            "the page in use is as it was"
        );
        assert_eq!(row(&after), row(&before), "the row is as it was");
        assert_eq!(
            pages(&after),
            pages(&before),
            "the same pages, in the same order"
        );
        assert_eq!(
            after.undo_arrangement, before.undo_arrangement,
            "a share is nothing to undo"
        );
        assert_eq!(
            shell.host_requests.len(),
            asked,
            "nothing was asked of the shell: nothing loaded, made or closed"
        );
    });
}

#[test]
fn what_cannot_be_shared_is_refused_and_the_shares_are_what_they_were() {
    run(async {
        let mut shell = FakeShell::fake();
        web(&mut shell);
        let (_, subscription, [mail, board, news]) = three_tabs(&mut shell).await;
        split(&mut shell, mail, board).await;
        set(&mut shell, mail, &[600, 400]).await;

        for (tab, asked, said) in [
            (4242, vec![1, 1], ("tab.unknown", "tab_id")),
            (0, vec![1, 1], ("tab.unknown", "tab_id")),
            (news, vec![1, 1], ("split.none", "tab_id")),
            (mail, vec![1], ("split.shares", "shares")),
            (mail, vec![1, 1, 1], ("split.shares", "shares")),
            (mail, vec![], ("split.shares", "shares")),
            (mail, vec![0, 0], ("split.shares", "shares")),
        ] {
            let answer = ask(&mut shell, tab, &asked).await;
            assert_eq!(
                code(answer),
                (said.0.to_owned(), said.1.to_owned()),
                "{tab} {asked:?}"
            );
        }

        shell.activate_tab(mail).await;
        assert_eq!(
            shares(&shell, subscription),
            [("Mail".to_owned(), 600), ("Board".to_owned(), 400)]
        );
    });
}

#[test]
fn a_splits_shares_are_kept_and_a_split_kept_before_there_were_shares_is_half_and_half() {
    run(async {
        let folder = tempfile::tempdir().unwrap();
        let space = {
            let mut shell = start(folder.path());
            let (_, subscription, [mail, board, _]) = three_tabs(&mut shell).await;
            split(&mut shell, mail, board).await;
            set(&mut shell, board, &[700, 300]).await;
            shell.window(subscription).space_id
        };

        // After a quit, as they were.
        let mut shell = start(folder.path());
        let (_, _, subscription) = shell.open_window().await;
        assert_eq!(
            shares(&shell, subscription),
            [("Mail".to_owned(), 700), ("Board".to_owned(), 300)]
        );
        drop(shell);

        // A store that says no share of them, as one kept before there were
        // shares says: half and half.
        let mut store = Store::open(&folder.path().join("webtiger.sqlite")).unwrap();
        let space = wt_core::SpaceId(space);
        let mut tabs = store.saved_tabs(1, space).unwrap();
        assert_eq!(
            tabs.iter().map(|tab| tab.split_share).collect::<Vec<_>>(),
            [700, 300, 0]
        );
        for tab in &mut tabs {
            tab.split_share = 0;
        }
        store.save_tabs(1, space, &tabs).unwrap();
        drop(store);
        let mut shell = start(folder.path());
        let (_, _, subscription) = shell.open_window().await;
        assert_eq!(
            shares(&shell, subscription),
            [("Mail".to_owned(), 500), ("Board".to_owned(), 500)]
        );
    });
}

#[test]
fn an_ended_split_brought_back_by_an_undo_has_its_shares_and_one_made_anew_is_half_and_half() {
    run(async {
        let mut shell = FakeShell::fake();
        web(&mut shell);
        let (window, subscription, [mail, board, _]) = three_tabs(&mut shell).await;
        split(&mut shell, mail, board).await;
        set(&mut shell, mail, &[700, 300]).await;

        end_split(&mut shell, mail).await;
        assert_eq!(shares(&shell, subscription), []);
        acked(&shell.undo_arrangement(window).await);
        assert_eq!(
            shares(&shell, subscription),
            [("Mail".to_owned(), 700), ("Board".to_owned(), 300)],
            "brought back as it was"
        );

        end_split(&mut shell, mail).await;
        split(&mut shell, mail, board).await;
        assert_eq!(
            shares(&shell, subscription),
            [("Mail".to_owned(), 500), ("Board".to_owned(), 500)],
            "made anew"
        );
    });
}

#[test]
fn a_private_windows_split_has_shares_as_any() {
    run(async {
        let mut shell = FakeShell::fake();
        web(&mut shell);
        let (window, mail, subscription) = shell.open_private_window().await;
        shell.submit(mail, MAIL).await;
        let board = shell.open_tab(window, BOARD).await;
        split(&mut shell, mail, board).await;

        set(&mut shell, board, &[1, 3]).await;

        assert_eq!(
            shares(&shell, subscription),
            [("Mail".to_owned(), 250), ("Board".to_owned(), 750)]
        );
    });
}
