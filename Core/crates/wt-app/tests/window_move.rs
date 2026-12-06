//! A tab moved to another window (097), through the contract, against the
//! scripted engine: to the row of the Space that window shows, in front,
//! with its page alive where the logins are the same, and loaded anew where
//! they are not; where it was let go; what a Site and a tab of a split become;
//! the window it left showing what closing it would have left; what is
//! refused, changing nothing; a window opened with a tab of another; and a
//! move kept across a quit.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test's helpers fail the test the way its assertions do"
)]

use std::path::Path;

use wt_proto::v1::{
    CreateSpace, MoveTabToWindow, OpenWindow, RowPart, SplitTab, Subscribe, SwitchSpace,
    WindowSnapshot, WindowTopic, host_request, move_tab_to_window, request, response, subscribe,
};
use wt_testkit::{FakeShell, run};

fn page(name: &str) -> String {
    format!("https://{name}.example.com/")
}

const PAGES: [&str; 6] = ["mail", "board", "news", "story", "wiki", "notes"];

fn web(shell: &mut FakeShell) {
    for name in PAGES {
        shell.engine.page(&page(name), name);
    }
}

fn live(folder: &Path) -> FakeShell {
    let mut shell = FakeShell::live(folder);
    web(&mut shell);
    shell
}

fn acked(answer: &response::Kind) {
    assert!(matches!(answer, response::Kind::Ack(_)), "{answer:?}");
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

/// Opens a window that is not private, or one with a tab of another, and
/// subscribes to it: the window, its tab and its subscription.
async fn open(shell: &mut FakeShell, moved: u64) -> (u64, u64, u64) {
    let answer = shell
        .request(request::Kind::OpenWindow(OpenWindow {
            private_window: false,
            moved_tab_id: moved,
        }))
        .await;
    let response::Kind::WindowOpened(opened) = answer else {
        panic!("OpenWindow answers WindowOpened, not {answer:?}");
    };
    let response::Kind::Subscribed(subscribed) = shell
        .request(request::Kind::Subscribe(Subscribe {
            topic: Some(subscribe::Topic::Window(WindowTopic {
                window_id: opened.window_id,
            })),
        }))
        .await
    else {
        panic!("Subscribe answers Subscribed");
    };
    (opened.window_id, opened.tab_id, subscribed.subscription_id)
}

async fn move_to(
    shell: &mut FakeShell,
    tab: u64,
    window: u64,
    to: Option<move_tab_to_window::To>,
) -> response::Kind {
    shell
        .request(request::Kind::MoveTabToWindow(MoveTabToWindow {
            tab_id: tab,
            window_id: window,
            to,
        }))
        .await
}

/// A row as a window is told it: each tab by its site, `*` for the one in
/// front, ` z` for one asleep, ` site` for a Site, ` |` for one of a split,
/// and the name of the Group a Site is in.
fn row(window: &WindowSnapshot) -> Vec<String> {
    let front = window.tab.as_ref().map_or(0, |tab| tab.tab_id);
    let group = |id: u64| {
        window
            .groups
            .iter()
            .find(|group| group.group_id == id)
            .map_or(String::new(), |group| format!(" in {}", group.name))
    };
    window
        .tabs
        .iter()
        .map(|tab| {
            format!(
                "{}{}{}{}{}{}",
                if tab.host.is_empty() {
                    "(empty)"
                } else {
                    tab.host.as_str()
                },
                if tab.tab_id == front { " *" } else { "" },
                if tab.asleep { " z" } else { "" },
                if tab.kept { " site" } else { "" },
                if tab.split_id == 0 { "" } else { " |" },
                group(tab.group_id)
            )
        })
        .collect()
}

fn names(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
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

/// Two windows: the first with mail, board and news, news in front; the
/// second with story.
async fn two_windows(shell: &mut FakeShell) -> ([u64; 2], [u64; 2], [u64; 4]) {
    web(shell);
    let (first, mail, first_subscription) = open(shell, 0).await;
    shell.submit(mail, &page("mail")).await;
    let board = shell.open_tab(first, &page("board")).await;
    let news = shell.open_tab(first, &page("news")).await;
    let (second, story, second_subscription) = open(shell, 0).await;
    shell.submit(story, &page("story")).await;
    (
        [first, second],
        [first_subscription, second_subscription],
        [mail, board, news, story],
    )
}

#[test]
fn a_tab_moved_with_the_same_logins_comes_alive_and_in_front_and_the_window_it_left_shows_what_is_left()
 {
    run(async {
        let mut shell = FakeShell::fake();
        let ([first, second], [first_sub, second_sub], [_, board, news, story]) =
            two_windows(&mut shell).await;
        let work = work_done(&shell);

        // Board, behind in the first window: to the end of the second's tabs,
        // in front there, its page as it was.
        acked(&move_to(&mut shell, board, second, None).await);
        assert_eq!(
            row(&shell.window(second_sub)),
            names(&["story.example.com", "board.example.com *"])
        );
        assert_eq!(
            row(&shell.window(first_sub)),
            names(&["mail.example.com", "news.example.com *"])
        );
        assert_eq!(
            work_done(&shell),
            work,
            "nothing loaded, and no web view closed"
        );

        // News, in front in the first window, let go before story: there,
        // and in front; the first window shows what closing it would leave.
        acked(
            &move_to(
                &mut shell,
                news,
                second,
                Some(move_tab_to_window::To::BeforeTabId(story)),
            )
            .await,
        );
        assert_eq!(
            row(&shell.window(second_sub)),
            names(&[
                "news.example.com *",
                "story.example.com",
                "board.example.com"
            ])
        );
        assert_eq!(
            row(&shell.window(first_sub)),
            names(&["mail.example.com *"])
        );

        // Moved to the window it is in: done, and nothing changes.
        let before = row(&shell.window(second_sub));
        acked(&move_to(&mut shell, story, second, None).await);
        assert_eq!(row(&shell.window(second_sub)), before);
        assert_eq!(work_done(&shell), work);
        let _ = first;
    });
}

#[test]
fn a_tab_moved_to_a_window_of_other_logins_leaves_its_page_and_loads_its_address_anew() {
    run(async {
        let mut shell = FakeShell::fake();
        let ([_, second], [_, second_sub], [_, board, _, _]) = two_windows(&mut shell).await;
        let answer = shell
            .request(request::Kind::CreateSpace(CreateSpace {
                name: "Work".to_owned(),
                ..CreateSpace::default()
            }))
            .await;
        let response::Kind::SpaceCreated(work) = answer else {
            panic!("a Space, not {answer:?}");
        };
        acked(
            &shell
                .request(request::Kind::SwitchSpace(SwitchSpace {
                    window_id: second,
                    space_id: work.space_id,
                }))
                .await,
        );
        let (loaded, destroyed) = work_done(&shell);

        // Work has its own logins: nothing of board's page comes, and in front
        // there it loads its address anew. Work was new to the window: its
        // row's empty tab stays, and board is after it, as a tab moved to a
        // Space is (090).
        acked(&move_to(&mut shell, board, second, None).await);
        assert_eq!(
            work_done(&shell),
            (loaded + 1, destroyed + 1),
            "its web view closed, and its address loaded again"
        );
        assert_eq!(
            row(&shell.window(second_sub)),
            names(&["(empty)", "board.example.com *"]),
            "in Work, in front"
        );
    });
}

#[test]
fn a_site_leaves_its_group_and_a_tab_of_a_split_its_showing_and_a_place_makes_it_what_it_makes_it()
{
    run(async {
        let mut shell = FakeShell::fake();
        let ([first, second], [first_sub, second_sub], [mail, board, news, story]) =
            two_windows(&mut shell).await;
        // Board a Site in a Group of the first window; mail and news a split.
        let response::Kind::GroupMade(made) = shell.make_group(first, "Reading").await else {
            panic!("a Group");
        };
        acked(&shell.move_to_group(board, made.group_id).await);
        let answer = shell
            .request(request::Kind::SplitTab(SplitTab {
                tab_id: mail,
                beside_tab_id: news,
            }))
            .await;
        assert!(matches!(answer, response::Kind::SplitMade(_)), "{answer:?}");

        // The Site arrives a Site, in no Group: the Group is the first row's.
        acked(&move_to(&mut shell, board, second, None).await);
        assert_eq!(
            row(&shell.window(second_sub)),
            names(&["board.example.com * site", "story.example.com"])
        );
        assert_eq!(shell.window(second_sub).tabs[0].group_id, 0, "of no Group");
        // A tab of the split leaves the showing: the other is by itself.
        acked(
            &move_to(
                &mut shell,
                news,
                second,
                Some(move_tab_to_window::To::EndOf(RowPart::Sites.into())),
            )
            .await,
        );
        assert_eq!(
            row(&shell.window(first_sub)),
            names(&["mail.example.com *"]),
            "no split is left"
        );
        // Let go at the end of the Sites: it is a Site there, after board.
        assert_eq!(
            row(&shell.window(second_sub)),
            names(&[
                "board.example.com site",
                "news.example.com * site",
                "story.example.com"
            ])
        );
        let _ = story;
    });
}

#[test]
fn what_is_refused_changes_nothing() {
    run(async {
        let mut shell = FakeShell::fake();
        let ([first, second], [first_sub, second_sub], [mail, board, _, story]) =
            two_windows(&mut shell).await;
        let (private, private_tab, _) = shell.open_private_window().await;
        let rows = (
            row(&shell.window(first_sub)),
            row(&shell.window(second_sub)),
        );

        assert_eq!(
            code(move_to(&mut shell, 999, second, None).await),
            refused("tab.unknown", "tab_id")
        );
        assert_eq!(
            code(move_to(&mut shell, board, 999, None).await),
            refused("window.unknown", "window_id")
        );
        // A private window's tab, and a move into a private window.
        assert_eq!(
            code(move_to(&mut shell, private_tab, second, None).await),
            refused("tab.private", "tab_id")
        );
        assert_eq!(
            code(move_to(&mut shell, board, private, None).await),
            refused("tab.private", "tab_id")
        );
        // A place that is no tab of that row; a Group there is none of.
        assert_eq!(
            code(
                move_to(
                    &mut shell,
                    board,
                    second,
                    Some(move_tab_to_window::To::BeforeTabId(mail))
                )
                .await
            ),
            refused("move.other_row", "before_tab_id")
        );
        assert_eq!(
            code(
                move_to(
                    &mut shell,
                    board,
                    second,
                    Some(move_tab_to_window::To::EndOfGroupId(999))
                )
                .await
            ),
            refused("group.unknown", "end_of_group_id")
        );
        assert_eq!(
            (
                row(&shell.window(first_sub)),
                row(&shell.window(second_sub))
            ),
            rows
        );
        let _ = (first, story);
    });
}

#[test]
fn a_window_opened_with_a_tab_of_another_has_it_alone_and_in_front() {
    run(async {
        let mut shell = FakeShell::fake();
        let ([first, _], [first_sub, _], [_, board, _, _]) = two_windows(&mut shell).await;
        let work = work_done(&shell);
        let (_, tab, subscription) = open(&mut shell, board).await;
        assert_eq!(tab, board);
        assert_eq!(
            row(&shell.window(subscription)),
            names(&["board.example.com *"])
        );
        assert_eq!(
            shell.window(subscription).space_id,
            shell.window(first_sub).space_id,
            "showing the tab's Space"
        );
        assert_eq!(
            row(&shell.window(first_sub)),
            names(&["mail.example.com", "news.example.com *"])
        );
        assert_eq!(work_done(&shell), work, "its page came with it");

        // Refused, opening nothing: a tab there is none of; a private window
        // opened so; a private window's tab.
        let answer = shell
            .request(request::Kind::OpenWindow(OpenWindow {
                private_window: false,
                moved_tab_id: 999,
            }))
            .await;
        assert_eq!(code(answer), refused("tab.unknown", "moved_tab_id"));
        let answer = shell
            .request(request::Kind::OpenWindow(OpenWindow {
                private_window: true,
                moved_tab_id: board,
            }))
            .await;
        assert_eq!(code(answer), refused("tab.private", "moved_tab_id"));
        let (_, private_tab, _) = shell.open_private_window().await;
        let answer = shell
            .request(request::Kind::OpenWindow(OpenWindow {
                private_window: false,
                moved_tab_id: private_tab,
            }))
            .await;
        assert_eq!(code(answer), refused("tab.private", "moved_tab_id"));
        let _ = first;
    });
}

#[test]
fn a_tab_moved_is_kept_in_the_window_it_went_to_and_a_window_opened_with_one_is_kept() {
    run(async {
        let folder = tempfile::tempdir().unwrap();
        {
            let mut shell = live(folder.path());
            let ([_, second], _, [mail, board, _, _]) = two_windows(&mut shell).await;
            acked(&move_to(&mut shell, board, second, None).await);
            // And a window of mail's own.
            open(&mut shell, mail).await;
        }
        let mut shell = live(folder.path());
        let (_, _, first_sub) = open(&mut shell, 0).await;
        let (_, _, second_sub) = open(&mut shell, 0).await;
        let (_, _, third_sub) = open(&mut shell, 0).await;
        assert_eq!(
            row(&shell.window(first_sub)),
            names(&["news.example.com *"]),
            "the first window without either"
        );
        assert_eq!(
            row(&shell.window(second_sub)),
            names(&["story.example.com z", "board.example.com *"]),
            "the second with board, in front"
        );
        assert_eq!(
            row(&shell.window(third_sub)),
            names(&["mail.example.com *"]),
            "and mail's window, kept as any"
        );
    });
}
