//! Three pages (093): a split of two given a third page. Through the
//! contract, against the scripted engine: "Split View" asked again gives a
//! split of two a third page after the page in use, shared evenly anew, and a
//! tab of the row can be put beside instead; a fourth page is refused, and so
//! is a tab of another split; a page that leaves a split of three leaves two,
//! sharing the width as they shared it, and when it was the one in use the
//! page after it comes in front, or the one before it; a tab chosen while
//! typing in an empty third page takes its place; an undo takes the third
//! page away; a split of three is kept across a quit; and all three pages of
//! a split that is shown are in sight.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test's helpers fail the test the way its assertions do"
)]

use std::path::Path;

use wt_proto::v1::{
    CreateSpace, MoveTabToSpace, SetSplitShares, SplitTab, host_request, request, response,
};
use wt_testkit::{FakeShell, run};

const MAIL: &str = "https://mail.example.com/";
const BOARD: &str = "https://board.example.com/";
const NEWS: &str = "https://news.example.com/";
const STORY: &str = "https://news.example.com/story";
const NOTES: &str = "https://notes.example.com/";

/// The minutes a tab is out of sight before it sleeps (053 D1).
const SLEEP_AFTER: usize = 30;

fn web(shell: &mut FakeShell) {
    shell.engine.page(MAIL, "Mail");
    shell.engine.page(BOARD, "Board");
    shell.engine.page(NEWS, "News");
    shell.engine.page(STORY, "A story");
    shell.engine.page(NOTES, "Notes");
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

/// The tabs a window is told to draw, in order: each by its name, `S` when
/// it is a Site, `z` asleep, and `|a`, `|b`… the split it is of, the splits
/// lettered in the order they are first met along the row.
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
            format!(
                "{}{}{}{split}",
                name(&tab.title),
                if tab.kept { " S" } else { "" },
                if tab.asleep { " z" } else { "" },
            )
        })
        .collect()
}

/// The pages a window is told it shows side by side, in order: each by its
/// name, with `*` for the one in use, `-` for one with no web view, and its
/// share of the width.
fn panes(shell: &FakeShell, subscription: u64) -> Vec<String> {
    let window = shell.window(subscription);
    let front = window.tab.as_ref().map_or(0, |tab| tab.tab_id);
    window
        .panes
        .into_iter()
        .map(|pane| {
            format!(
                "{}{}{} {}",
                name(&pane.title),
                if pane.tab_id == front { " *" } else { "" },
                if pane.web_view_id == 0 { " -" } else { "" },
                pane.share,
            )
        })
        .collect()
}

/// How many pages the shell was asked to load.
fn loads(shell: &FakeShell) -> usize {
    shell
        .host_requests
        .iter()
        .filter(|request| matches!(request, host_request::Kind::WebViewLoad(_)))
        .count()
}

/// The tab in front, by its name.
fn front(shell: &FakeShell, subscription: u64) -> String {
    name(&shell.window(subscription).tab.expect("a tab").title)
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

async fn ask_split(shell: &mut FakeShell, tab: u64, beside: u64) -> response::Kind {
    shell
        .request(request::Kind::SplitTab(SplitTab {
            tab_id: tab,
            beside_tab_id: beside,
        }))
        .await
}

/// Makes a split of a tab and another (0: an empty one is opened), or gives
/// the tab's split another page: the split's number, and the tab that is in
/// front.
async fn split(shell: &mut FakeShell, tab: u64, beside: u64) -> (u64, u64) {
    match ask_split(shell, tab, beside).await {
        response::Kind::SplitMade(made) => (made.split_id, made.tab_id),
        other => panic!("expected a split, got {other:?}"),
    }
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

async fn minutes(shell: &mut FakeShell, count: usize) {
    for _ in 0..count {
        shell.a_minute_passes().await;
    }
}

#[test]
fn split_view_asked_again_gives_a_split_of_two_a_third_page_after_the_page_in_use() {
    run(async {
        let mut shell = FakeShell::fake();
        let (_, subscription, [mail, board, _, _]) = four_tabs(&mut shell).await;
        let (made, _) = split(&mut shell, mail, board).await;
        assert_eq!(panes(&shell, subscription), ["Mail * 500", "Board 500"]);
        let loaded = loads(&shell);

        // Asked again of the page in use, the first: an empty tab beside it,
        // after it, which is the tab in front, and the split shared evenly
        // anew. It is the split there was.
        let (again, empty) = split(&mut shell, mail, 0).await;
        assert_eq!(again, made);
        assert_eq!(
            panes(&shell, subscription),
            ["Mail 333", "(empty) * - 333", "Board 334"]
        );
        assert_eq!(shell.window(subscription).tab.unwrap().tab_id, empty);
        // In the row, after the tab that was in front.
        assert_eq!(
            row(&shell, subscription),
            ["Mail |a", "(empty) |a", "Board |a", "News", "A story"]
        );
        // Nothing was loaded for it.
        assert_eq!(loads(&shell), loaded);

        // Asked of the last page in use: the new page is last.
        let mut shell = FakeShell::fake();
        let (_, subscription, [mail, board, _, _]) = four_tabs(&mut shell).await;
        split(&mut shell, mail, board).await;
        acked(&shell.activate_tab(board).await);
        split(&mut shell, board, 0).await;
        assert_eq!(
            panes(&shell, subscription),
            ["Mail 333", "Board 333", "(empty) * - 334"]
        );
        assert_eq!(
            row(&shell, subscription),
            ["Mail |a", "Board |a", "(empty) |a", "News", "A story"]
        );

        // A private window's split is a split as any (037).
        let (private, first, private_subscription) = shell.open_private_window().await;
        shell.submit(first, NEWS).await;
        let second = shell.open_tab(private, STORY).await;
        split(&mut shell, first, second).await;
        split(&mut shell, first, 0).await;
        assert_eq!(
            panes(&shell, private_subscription),
            ["News 333", "(empty) * - 333", "A story 334"]
        );
    });
}

#[test]
fn a_tab_of_the_row_put_beside_a_split_of_two_is_its_third_page() {
    run(async {
        let mut shell = FakeShell::fake();
        let (_, subscription, [mail, board, news, story]) = four_tabs(&mut shell).await;
        split(&mut shell, mail, board).await;
        let loaded = loads(&shell);

        // Put beside the second, which comes in front: the third page is
        // after it. Each tab stays where it is in the row, and no tab is
        // opened.
        let (_, in_front) = split(&mut shell, board, news).await;
        assert_eq!(in_front, board);
        assert_eq!(
            panes(&shell, subscription),
            ["Mail 333", "Board * 333", "News 334"]
        );
        assert_eq!(
            row(&shell, subscription),
            ["Mail |a", "Board |a", "News |a", "A story"]
        );
        assert_eq!(loads(&shell), loaded);

        // Put beside the first: between the two there were.
        let mut shell = FakeShell::fake();
        let (_, subscription, [mail, board, _, _]) = four_tabs(&mut shell).await;
        split(&mut shell, mail, board).await;
        split(&mut shell, mail, story).await;
        assert_eq!(
            panes(&shell, subscription),
            ["Mail * 333", "A story 333", "Board 334"]
        );
    });
}

#[test]
fn a_fourth_page_and_a_tab_of_another_split_are_refused_and_change_nothing() {
    run(async {
        let mut shell = FakeShell::fake();
        let (window, subscription, [mail, board, news, story]) = four_tabs(&mut shell).await;
        let notes = shell.open_tab(window, NOTES).await;
        acked(&shell.activate_tab(mail).await);
        split(&mut shell, mail, board).await;
        split(&mut shell, mail, news).await;
        let (before_panes, before_tabs) = (
            panes(&shell, subscription),
            shell.window(subscription).row_tabs,
        );

        // Three are the most (D1): no fourth, named or opened, beside any of
        // the three; and no tab is opened for one.
        for tab in [mail, board, news] {
            assert_eq!(
                code(ask_split(&mut shell, tab, story).await),
                refused("split.full", "tab_id")
            );
            assert_eq!(
                code(ask_split(&mut shell, tab, 0).await),
                refused("split.full", "tab_id")
            );
        }

        // A tab of another split is not put beside a split of two, nor one
        // of the split itself; and of a split of three, it is the split's
        // being full that is said.
        assert_eq!(panes(&shell, subscription), before_panes);
        assert_eq!(shell.window(subscription).row_tabs, before_tabs);
        split(&mut shell, story, notes).await;
        acked(&shell.activate_tab(mail).await);
        assert_eq!(
            row(&shell, subscription),
            ["Mail |a", "Board |a", "News |a", "A story |b", "Notes |b"]
        );
        assert_eq!(
            code(ask_split(&mut shell, story, mail).await),
            refused("split.already", "tab_id")
        );
        assert_eq!(
            code(ask_split(&mut shell, story, notes).await),
            refused("split.already", "tab_id")
        );
        assert_eq!(
            code(ask_split(&mut shell, mail, story).await),
            refused("split.full", "tab_id")
        );
        assert_eq!(
            row(&shell, subscription),
            ["Mail |a", "Board |a", "News |a", "A story |b", "Notes |b"]
        );
        assert_eq!(panes(&shell, subscription), before_panes);
        assert_eq!(shell.window(subscription).row_tabs, before_tabs);
    });
}

#[test]
fn a_page_that_leaves_a_split_of_three_leaves_two_sharing_the_width_as_they_shared_it() {
    run(async {
        let mut shell = FakeShell::fake();
        let (window, subscription, [mail, board, news, story]) = four_tabs(&mut shell).await;
        split(&mut shell, mail, board).await;
        split(&mut shell, board, news).await;
        share(&mut shell, mail, &[500, 300, 200]).await;
        acked(&shell.activate_tab(mail).await);
        assert_eq!(
            panes(&shell, subscription),
            ["Mail * 500", "Board 300", "News 200"]
        );

        // Closed: the other two share the width as they shared it between
        // them, 500 to 200 (D4); the page in use stays in use.
        acked(&shell.close_tab(board).await);
        assert_eq!(panes(&shell, subscription), ["Mail * 714", "News 286"]);
        assert_eq!(row(&shell, subscription), ["Mail |a", "News |a", "A story"]);

        // Moved to another Space (090): the same.
        split(&mut shell, mail, story).await;
        share(&mut shell, mail, &[200, 300, 500]).await;
        assert_eq!(
            panes(&shell, subscription),
            ["Mail * 200", "A story 300", "News 500"]
        );
        let made = shell
            .request(request::Kind::CreateSpace(CreateSpace {
                name: "Work".to_owned(),
                ..CreateSpace::default()
            }))
            .await;
        let response::Kind::SpaceCreated(work) = made else {
            panic!("CreateSpace answers SpaceCreated, not {made:?}");
        };
        acked(
            &shell
                .request(request::Kind::MoveTabToSpace(MoveTabToSpace {
                    tab_id: news,
                    space_id: work.space_id,
                }))
                .await,
        );
        assert_eq!(panes(&shell, subscription), ["Mail * 400", "A story 600"]);

        // A Site closed sleeps and stays in the row (039): it is shown with
        // nothing any more, and the other two share as they shared.
        let board = shell.open_tab(window, BOARD).await;
        acked(&shell.keep_tab(board).await);
        acked(&shell.activate_tab(mail).await);
        split(&mut shell, mail, board).await;
        assert_eq!(
            panes(&shell, subscription),
            ["Mail * 333", "Board 333", "A story 334"]
        );
        acked(&shell.close_tab(board).await);
        assert_eq!(panes(&shell, subscription), ["Mail * 499", "A story 501"]);
        assert_eq!(
            row(&shell, subscription),
            ["Board S z", "Mail |a", "A story |a"]
        );
    });
}

#[test]
fn when_the_page_in_use_leaves_the_page_after_it_comes_in_front_or_the_one_before() {
    run(async {
        let mut shell = FakeShell::fake();
        let (window, subscription, [mail, board, news, story]) = four_tabs(&mut shell).await;
        split(&mut shell, mail, board).await;
        split(&mut shell, mail, news).await;
        assert_eq!(
            panes(&shell, subscription),
            ["Mail * 333", "News 333", "Board 334"]
        );

        // The middle one, in use: the page after it (D5), and not the tab
        // after it in the row.
        acked(&shell.activate_tab(news).await);
        acked(&shell.close_tab(news).await);
        assert_eq!(front(&shell, subscription), "Board");
        assert_eq!(panes(&shell, subscription), ["Mail 499", "Board * 501"]);

        // The last, in use: the page before it.
        split(&mut shell, board, story).await;
        acked(&shell.activate_tab(story).await);
        acked(&shell.close_tab(story).await);
        assert_eq!(front(&shell, subscription), "Board");
        // (The two had a third each, and share the width evenly.)
        assert_eq!(panes(&shell, subscription), ["Mail 500", "Board * 500"]);

        // The first, in use: the page after it, which is now first.
        let notes = shell.open_tab(window, NOTES).await;
        acked(&shell.activate_tab(board).await);
        split(&mut shell, board, notes).await;
        acked(&shell.activate_tab(mail).await);
        acked(&shell.close_tab(mail).await);
        assert_eq!(front(&shell, subscription), "Board");
        assert_eq!(panes(&shell, subscription), ["Board * 499", "Notes 501"]);
    });
}

#[test]
fn a_tab_chosen_while_typing_in_an_empty_third_page_takes_its_place() {
    run(async {
        let mut shell = FakeShell::fake();
        let (window, subscription, [mail, board, news, story]) = four_tabs(&mut shell).await;
        split(&mut shell, mail, board).await;
        split(&mut shell, mail, 0).await;
        assert_eq!(
            panes(&shell, subscription),
            ["Mail 333", "(empty) * - 333", "Board 334"]
        );

        // A tab of no split: shown in the empty tab's place (084 D8), with
        // its share, and the empty tab goes.
        acked(&shell.choose_tab(news).await);
        assert_eq!(
            panes(&shell, subscription),
            ["Mail 333", "News * 333", "Board 334"]
        );
        assert_eq!(
            row(&shell, subscription),
            ["Mail |a", "Board |a", "News |a", "A story"]
        );

        // A tab of another split: it comes in front with its own pages, and
        // the empty tab goes; the split it was of goes on with two.
        let notes = shell.open_tab(window, NOTES).await;
        split(&mut shell, story, notes).await;
        acked(&shell.close_tab(news).await);
        acked(&shell.activate_tab(mail).await);
        split(&mut shell, mail, 0).await;
        acked(&shell.choose_tab(story).await);
        assert_eq!(front(&shell, subscription), "A story");
        assert_eq!(panes(&shell, subscription), ["A story * 500", "Notes 500"]);
        assert_eq!(
            row(&shell, subscription),
            ["Mail |a", "Board |a", "A story |b", "Notes |b"]
        );
        acked(&shell.activate_tab(mail).await);
        assert_eq!(panes(&shell, subscription), ["Mail * 499", "Board 501"]);
    });
}

#[test]
fn giving_a_split_a_third_page_is_undone_and_its_shares_come_back() {
    run(async {
        let mut shell = FakeShell::fake();
        let (window, subscription, [mail, board, _, _]) = four_tabs(&mut shell).await;
        split(&mut shell, mail, board).await;
        share(&mut shell, mail, &[600, 400]).await;
        acked(&shell.undo_arrangement(window).await);
        assert_eq!(shell.window(subscription).undo_arrangement, "");
        split(&mut shell, mail, board).await;
        share(&mut shell, mail, &[600, 400]).await;

        split(&mut shell, mail, 0).await;
        assert_eq!(shell.window(subscription).undo_arrangement, "split.made");
        acked(&shell.undo_arrangement(window).await);

        // The split as it was, with its shares, and the row in the order it
        // was in; the empty tab stays, a tab that has come since (044), after
        // the rest, and is no page of it.
        assert_eq!(
            row(&shell, subscription),
            ["Mail |a", "Board |a", "News", "A story", "(empty)"]
        );
        acked(&shell.activate_tab(mail).await);
        assert_eq!(panes(&shell, subscription), ["Mail * 600", "Board 400"]);
        // What is left to undo is the split's making.
        assert_eq!(shell.window(subscription).undo_arrangement, "split.made");
    });
}

#[test]
fn a_split_of_three_is_kept_across_a_quit() {
    run(async {
        let folder = tempfile::tempdir().unwrap();
        {
            let mut shell = start(folder.path());
            let (window, mail, _) = shell.open_window().await;
            shell.submit(mail, MAIL).await;
            let board = shell.open_tab(window, BOARD).await;
            let news = shell.open_tab(window, NEWS).await;
            acked(&shell.activate_tab(mail).await);
            split(&mut shell, mail, board).await;
            split(&mut shell, board, news).await;
            share(&mut shell, mail, &[500, 250, 250]).await;
        }
        let mut shell = start(folder.path());
        let (_, _, subscription) = shell.open_window().await;
        assert_eq!(
            panes(&shell, subscription),
            ["Mail 500", "Board * 250", "News 250"]
        );
        assert_eq!(
            row(&shell, subscription),
            ["Mail |a", "Board |a", "News |a"]
        );
    });
}

#[test]
fn all_three_pages_of_a_split_that_is_shown_are_in_sight() {
    run(async {
        let mut shell = FakeShell::fake();
        let (_, subscription, [mail, board, news, _]) = four_tabs(&mut shell).await;
        split(&mut shell, mail, board).await;
        split(&mut shell, board, news).await;

        // Long after a tab out of sight sleeps: the three that are shown are
        // awake, and the tab out of sight sleeps.
        minutes(&mut shell, 3 * SLEEP_AFTER).await;
        assert_eq!(
            row(&shell, subscription),
            ["Mail |a", "Board |a", "News |a", "A story z"]
        );
        assert_eq!(shell.engine.web_views.len(), 3);
    });
}
