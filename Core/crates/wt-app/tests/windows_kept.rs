//! Every window kept across a quit (096), through the contract, against the
//! scripted engine, over a store on disk started twice: every window that is
//! not private comes back, in the order they were opened, each with its tabs
//! of each Space it showed, its Groups, its splits and the tab in front, and
//! the Space it showed; the first window opened is told how many more wait.
//! A window closed while another is open is kept no longer; the last closed
//! is kept, and comes back in the next window opened. A private window is
//! never kept, and fake mode keeps nothing.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test's helpers fail the test the way its assertions do"
)]

use std::path::Path;

use wt_proto::v1::{
    CloseWindow, CreateSpace, OpenWindow, QueryAwake, SplitTab, Subscribe, SwitchSpace,
    WindowSnapshot, WindowTopic, request, response, subscribe,
};
use wt_testkit::{FakeShell, run};

fn page(name: &str) -> String {
    format!("https://{name}.example.com/")
}

const PAGES: [&str; 6] = ["mail", "board", "news", "story", "wiki", "notes"];

fn live(folder: &Path) -> FakeShell {
    let mut shell = FakeShell::live(folder);
    for name in PAGES {
        shell.engine.page(&page(name), name);
    }
    shell
}

async fn acked(shell: &mut FakeShell, kind: request::Kind) {
    let answer = shell.request(kind).await;
    assert!(matches!(answer, response::Kind::Ack(_)), "{answer:?}");
}

/// Opens a window that is not private and subscribes to it: the window, its
/// tab, its subscription, and how many kept windows the core says wait still.
async fn open(shell: &mut FakeShell) -> (u64, u64, u64, u32) {
    let response::Kind::WindowOpened(opened) = shell
        .request(request::Kind::OpenWindow(OpenWindow {
            private_window: false,
            ..OpenWindow::default()
        }))
        .await
    else {
        panic!("OpenWindow answers WindowOpened");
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
    (
        opened.window_id,
        opened.tab_id,
        subscribed.subscription_id,
        opened.kept_waiting,
    )
}

async fn close(shell: &mut FakeShell, window: u64) {
    acked(
        shell,
        request::Kind::CloseWindow(CloseWindow { window_id: window }),
    )
    .await;
}

/// Makes a Space, and says its number.
async fn make_space(shell: &mut FakeShell, name: &str) -> u64 {
    let answer = shell
        .request(request::Kind::CreateSpace(CreateSpace {
            name: name.to_owned(),
            ..CreateSpace::default()
        }))
        .await;
    let response::Kind::SpaceCreated(made) = answer else {
        panic!("a Space, not {answer:?}");
    };
    made.space_id
}

async fn show(shell: &mut FakeShell, window: u64, space: u64) {
    acked(
        shell,
        request::Kind::SwitchSpace(SwitchSpace {
            window_id: window,
            space_id: space,
        }),
    )
    .await;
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

/// A row as a window is told it, without the numbers that are a run's: each
/// tab by its site, with `|` for one of a split and the name of the Group a
/// Site is in; the tab in front by its site; and the window's Space.
fn told(window: &WindowSnapshot) -> (Vec<String>, String, u64) {
    let group = |id: u64| {
        window
            .groups
            .iter()
            .find(|group| group.group_id == id)
            .map_or(String::new(), |group| format!(" in {}", group.name))
    };
    let site = |host: &str| {
        if host.is_empty() {
            "(empty)".to_owned()
        } else {
            host.to_owned()
        }
    };
    let tabs = window
        .tabs
        .iter()
        .map(|tab| {
            format!(
                "{}{}{}",
                site(&tab.host),
                if tab.split_id == 0 { "" } else { " |" },
                group(tab.group_id)
            )
        })
        .collect();
    let front = window
        .tab
        .as_ref()
        .and_then(|front| window.tabs.iter().find(|tab| tab.tab_id == front.tab_id))
        .map_or(String::new(), |tab| site(&tab.host));
    (tabs, front, window.space_id)
}

fn tabs(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}

#[test]
fn every_window_comes_back_in_order_with_its_spaces_tabs_group_and_split() {
    run(async {
        let folder = tempfile::tempdir().unwrap();
        let (first_space, work) = {
            let mut shell = live(folder.path());
            // The first window: mail and board in the first Space, with board
            // a Site in a Group and in front; and wiki in Work, which it shows.
            let (first, mail, subscription, waiting) = open(&mut shell).await;
            assert_eq!(waiting, 0, "nothing was kept: none waits");
            shell.submit(mail, &page("mail")).await;
            let board = shell.open_tab(first, &page("board")).await;
            let response::Kind::GroupMade(made) = shell.make_group(first, "Reading").await else {
                panic!("a Group");
            };
            let moved = shell.move_to_group(board, made.group_id).await;
            assert!(matches!(moved, response::Kind::Ack(_)), "{moved:?}");
            let first_space = shell.window(subscription).space_id;
            let work = make_space(&mut shell, "Work").await;
            show(&mut shell, first, work).await;
            let empty = shell.window(subscription).tab.unwrap().tab_id;
            shell.submit(empty, &page("wiki")).await;

            // The second window: news and story side by side, story in front,
            // in Work: a window opens in the Space the first shows (024).
            let (second, news, subscription, waiting) = open(&mut shell).await;
            assert_eq!(waiting, 0);
            shell.submit(news, &page("news")).await;
            let story = shell.open_tab(second, &page("story")).await;
            split(&mut shell, story, news).await;
            assert_eq!(
                told(&shell.window(subscription)).0,
                tabs(&["news.example.com |", "story.example.com |"])
            );
            (first_space, work)
        };

        // Quit, and start again.
        let mut shell = live(folder.path());
        let (first, _, subscription, waiting) = open(&mut shell).await;
        assert_eq!(waiting, 1, "the first window opened: one more waits");
        // Asleep (056): the first window's tabs of the Space it does not show, and the
        // tabs of the window that waits, none of which has been shown in this run.
        let response::Kind::AwakePage(awake) = shell
            .request(request::Kind::QueryAwake(QueryAwake { window_id: first }))
            .await
        else {
            panic!("QueryAwake answers AwakePage");
        };
        assert_eq!(awake.asleep, 4, "mail and board, and news and story");
        assert_eq!(
            told(&shell.window(subscription)),
            (
                tabs(&["wiki.example.com"]),
                "wiki.example.com".to_owned(),
                work
            ),
            "the first window, showing Work as it did"
        );
        show(&mut shell, first, first_space).await;
        assert_eq!(
            told(&shell.window(subscription)),
            (
                tabs(&["board.example.com in Reading", "mail.example.com"]),
                "board.example.com".to_owned(),
                first_space
            ),
            "its other Space as it was, the Site in its Group and in front"
        );

        let (_, _, subscription, waiting) = open(&mut shell).await;
        assert_eq!(waiting, 0, "every kept window has a window now");
        assert_eq!(
            told(&shell.window(subscription)),
            (
                tabs(&["news.example.com |", "story.example.com |"]),
                "story.example.com".to_owned(),
                work
            ),
            "the second window, its split as it was"
        );

        // A third is a new window: one empty tab, in the Space the first shows.
        let (_, _, subscription, waiting) = open(&mut shell).await;
        assert_eq!(waiting, 0);
        assert_eq!(
            told(&shell.window(subscription)),
            (tabs(&["(empty)"]), "(empty)".to_owned(), first_space)
        );
    });
}

#[test]
fn a_window_closed_while_another_is_open_is_kept_no_longer_and_the_last_closed_is_kept() {
    run(async {
        let folder = tempfile::tempdir().unwrap();
        {
            let mut shell = live(folder.path());
            let (first, mail, _, _) = open(&mut shell).await;
            shell.submit(mail, &page("mail")).await;
            let (_, news, _, _) = open(&mut shell).await;
            shell.submit(news, &page("news")).await;
            // The first closes while the second is open: it is kept no longer.
            close(&mut shell, first).await;
        }

        // One window comes back: the second's.
        let mut shell = live(folder.path());
        let (window, _, subscription, waiting) = open(&mut shell).await;
        assert_eq!(waiting, 0, "one window was kept");
        assert_eq!(
            told(&shell.window(subscription)).0,
            tabs(&["news.example.com"])
        );

        // Closed, and the last: kept, and the next window opened has it, in
        // this run.
        close(&mut shell, window).await;
        let (window, _, subscription, waiting) = open(&mut shell).await;
        assert_eq!(waiting, 0);
        assert_eq!(
            told(&shell.window(subscription)).0,
            tabs(&["news.example.com"]),
            "the last window closed comes back in the next opened"
        );

        // And in the next, closed before the quit.
        close(&mut shell, window).await;
        drop(shell);
        let mut shell = live(folder.path());
        let (_, _, subscription, waiting) = open(&mut shell).await;
        assert_eq!(waiting, 0);
        assert_eq!(
            told(&shell.window(subscription)).0,
            tabs(&["news.example.com"])
        );
    });
}

#[test]
fn a_private_window_is_never_kept() {
    run(async {
        let folder = tempfile::tempdir().unwrap();
        {
            let mut shell = live(folder.path());
            let (_, mail, _, _) = open(&mut shell).await;
            shell.submit(mail, &page("mail")).await;
            let (_, private, _) = shell.open_private_window().await;
            shell.submit(private, &page("story")).await;
        }
        let mut shell = live(folder.path());
        let (_, _, subscription, waiting) = open(&mut shell).await;
        assert_eq!(waiting, 0, "the private window was not kept");
        assert_eq!(
            told(&shell.window(subscription)).0,
            tabs(&["mail.example.com"])
        );
    });
}

#[test]
fn in_fake_mode_nothing_is_kept_and_none_waits() {
    run(async {
        let mut shell = FakeShell::fake();
        for name in PAGES {
            shell.engine.page(&page(name), name);
        }
        let (first, mail, _, waiting) = open(&mut shell).await;
        assert_eq!(waiting, 0);
        shell.submit(mail, &page("mail")).await;
        let (_, _, _, waiting) = open(&mut shell).await;
        assert_eq!(waiting, 0);
        // The first closed, and opened again: nothing was kept of it.
        close(&mut shell, first).await;
        let (_, _, subscription, waiting) = open(&mut shell).await;
        assert_eq!(waiting, 0);
        assert_eq!(told(&shell.window(subscription)).0.len(), 1);
    });
}
