//! Split view (084): every tab of a split that is shown is in sight.
//! Through the contract, against the scripted engine, with the time passed
//! by the test: none of them sleeps or is tidied for not being the one in
//! use; a split brought back wakes all its tabs; and a tab's state is kept
//! when its split leaves the window, and not while it is shown beside the
//! tab in front.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test's helpers fail the test the way its assertions do"
)]

use std::rc::Rc;

use wt_core::{Clock, ManualClock, Timestamp};
use wt_proto::v1::{SplitTab, host_request, request, response};
use wt_testkit::{FakeShell, run};

const MAIL: &str = "https://mail.example.com/";
const BOARD: &str = "https://board.example.com/";
const NEWS: &str = "https://news.example.com/";
const STORY: &str = "https://news.example.com/story";

/// The minutes a tab is out of sight before it sleeps (053 D1).
const SLEEP_AFTER: usize = 30;
const HOUR: i64 = 3_600_000;
/// A Space's time before a tab out of sight is tidied (049), in seconds.
const HALF_A_DAY: u32 = 12 * 3_600;

fn web(shell: &mut FakeShell) {
    shell.engine.page(MAIL, "Mail");
    shell.engine.page(BOARD, "Board");
    shell.engine.page(NEWS, "News");
    shell.engine.page(STORY, "A story");
}

/// The tabs a window is told to draw, in order: each by its name, and `z`
/// when it is asleep.
fn row(shell: &FakeShell, subscription: u64) -> Vec<String> {
    shell
        .window(subscription)
        .tabs
        .into_iter()
        .map(|tab| format!("{}{}", tab.title, if tab.asleep { " z" } else { "" }))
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

fn acked(answer: &response::Kind) {
    assert!(matches!(answer, response::Kind::Ack(_)), "{answer:?}");
}

async fn minutes(shell: &mut FakeShell, count: usize) {
    for _ in 0..count {
        shell.a_minute_passes().await;
    }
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
fn no_tab_of_a_split_that_is_shown_sleeps_and_one_out_of_sight_sleeps_in_all_its_tabs() {
    run(async {
        let mut shell = FakeShell::fake();
        let (_, subscription, [mail, board, news, _]) = four_tabs(&mut shell).await;
        split(&mut shell, mail, board).await;
        assert_eq!(panes(&shell, subscription), ["Mail *", "Board"]);

        // Half an hour, and long after: the two that are shown are awake,
        // the one in use and the other alike. The tabs out of sight sleep.
        minutes(&mut shell, 3 * SLEEP_AFTER).await;
        assert_eq!(
            row(&shell, subscription),
            ["Mail", "Board", "News z", "A story z"]
        );
        assert_eq!(panes(&shell, subscription), ["Mail *", "Board"]);
        assert_eq!(shell.engine.web_views.len(), 2);

        // Another tab in front: the split is out of sight in both its tabs,
        // and each sleeps by its own time, which began as it left.
        acked(&shell.activate_tab(news).await);
        assert_eq!(
            row(&shell, subscription),
            ["Mail", "Board", "News", "A story z"]
        );
        minutes(&mut shell, SLEEP_AFTER - 1).await;
        assert_eq!(
            row(&shell, subscription),
            ["Mail", "Board", "News", "A story z"]
        );
        minutes(&mut shell, 1).await;
        assert_eq!(
            row(&shell, subscription),
            ["Mail z", "Board z", "News", "A story z"]
        );
        assert_eq!(shell.engine.web_views.len(), 1);
    });
}

#[test]
fn a_split_brought_back_wakes_all_its_tabs() {
    run(async {
        let mut shell = FakeShell::fake();
        let (_, subscription, [mail, board, news, story]) = four_tabs(&mut shell).await;
        split(&mut shell, mail, board).await;
        acked(&shell.activate_tab(news).await);
        minutes(&mut shell, SLEEP_AFTER).await;
        assert_eq!(
            row(&shell, subscription),
            ["Mail z", "Board z", "News", "A story z"]
        );

        // By the tab that was not the one in use: both wake, each where it
        // was, and each pane has a web view of its own.
        let mark = shell.host_requests.len();
        acked(&shell.activate_tab(board).await);
        assert_eq!(
            row(&shell, subscription),
            ["Mail", "Board", "News", "A story z"]
        );
        assert_eq!(panes(&shell, subscription), ["Mail", "Board *"]);
        let mut asked = woken(&shell, mark);
        asked.sort();
        assert_eq!(
            asked,
            [format!("restore {BOARD}"), format!("restore {MAIL}")]
        );

        // A split made with a tab that is asleep wakes it too.
        let mark = shell.host_requests.len();
        acked(&shell.activate_tab(news).await);
        split(&mut shell, news, story).await;
        assert_eq!(panes(&shell, subscription), ["News *", "A story"]);
        assert_eq!(woken(&shell, mark), [format!("restore {STORY}")]);
    });
}

#[test]
fn a_tabs_state_is_asked_for_when_its_split_leaves_the_window_and_not_while_it_is_shown() {
    run(async {
        let mut shell = FakeShell::fake();
        let (_, subscription, [mail, board, news, _]) = four_tabs(&mut shell).await;
        split(&mut shell, mail, board).await;
        let shown: Vec<u64> = shell
            .window(subscription)
            .panes
            .iter()
            .map(|pane| pane.web_view_id)
            .collect();
        let asked_before = shell.engine.states_asked.len();

        // The one in use changes, within the split: neither has left the
        // window, and no state is asked for (051).
        acked(&shell.activate_tab(board).await);
        acked(&shell.activate_tab(mail).await);
        assert_eq!(shell.engine.states_asked.len(), asked_before);

        // Another tab in front: both have left, and each is asked for its
        // state, the one that was in use and the other alike.
        acked(&shell.activate_tab(news).await);
        let mut asked: Vec<u64> = shell.engine.states_asked[asked_before..].to_vec();
        asked.sort_unstable();
        let mut expected = shown.clone();
        expected.sort_unstable();
        assert_eq!(asked, expected);
    });
}

#[test]
fn a_tab_shown_beside_the_tab_in_front_is_not_tidied() {
    run(async {
        let clock = Rc::new(ManualClock::new(Timestamp(1_700_000_000_000)));
        let mut shell = FakeShell::fake_at(Rc::clone(&clock) as Rc<dyn Clock>);
        let (_, subscription, [mail, board, news, _]) = four_tabs(&mut shell).await;
        split(&mut shell, mail, board).await;
        let space = shell.window(subscription).space_id;
        acked(&shell.set_tidying(space, HALF_A_DAY).await);

        // Thirteen hours with the split shown: the two tabs out of sight
        // are tidied (049). The tab beside the one in use is in sight, and
        // stays.
        clock.advance_millis(13 * HOUR);
        shell.a_minute_passes().await;
        assert_eq!(row(&shell, subscription), ["Mail", "Board"]);
        assert_eq!(panes(&shell, subscription), ["Mail *", "Board"]);
        let _ = news;

        // The split out of sight: its tabs' times begin as they leave, for
        // each of them.
        let fresh = shell
            .open_tab(shell_window(&shell, subscription), NEWS)
            .await;
        shell.a_minute_passes().await;
        clock.advance_millis(11 * HOUR);
        shell.a_minute_passes().await;
        assert_eq!(row(&shell, subscription), ["Mail", "Board", "News"]);
        clock.advance_millis(2 * HOUR);
        shell.a_minute_passes().await;
        assert_eq!(row(&shell, subscription), ["News"]);
        assert_eq!(panes(&shell, subscription), [] as [&str; 0]);
        let _ = fresh;
    });
}

/// The window a subscription is to.
fn shell_window(shell: &FakeShell, subscription: u64) -> u64 {
    shell.window(subscription).window_id
}
