//! Split view (084): tabs of a row shown side by side. Through the
//! contract, against the scripted engine: what a split is made of, what a
//! window is told to draw, which tab is in use, what ends a split, and what
//! is refused.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test's helpers fail the test the way its assertions do"
)]

use wt_proto::v1::{
    CreateSpace, EndSplit, ProceedPastCertificate, SplitTab, StepTab, SwitchSpace,
    address_view::Security, host_request, request, response, step_tab,
};
use wt_testkit::{FakeShell, run};

const MAIL: &str = "https://mail.example.com/";
const BOARD: &str = "https://board.example.com/";
const NEWS: &str = "https://news.example.com/";
const STORY: &str = "https://news.example.com/story";
const ROUTER: &str = "https://router.example.com/";

fn web(shell: &mut FakeShell) {
    shell.engine.page(MAIL, "Mail");
    shell.engine.page(BOARD, "Board");
    shell.engine.page(NEWS, "News");
    shell.engine.page(STORY, "A story");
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
/// name, with `*` for the one in use (the tab in front), and `-` for one
/// with no web view.
fn panes(shell: &FakeShell, subscription: u64) -> Vec<String> {
    let window = shell.window(subscription);
    let front = window.tab.as_ref().map_or(0, |tab| tab.tab_id);
    window
        .panes
        .into_iter()
        .map(|pane| {
            format!(
                "{}{}{}",
                name(&pane.title),
                if pane.tab_id == front { " *" } else { "" },
                if pane.web_view_id == 0 { " -" } else { "" },
            )
        })
        .collect()
}

/// The tab in front, by its name.
fn front(shell: &FakeShell, subscription: u64) -> String {
    name(&shell.window(subscription).tab.expect("a tab").title)
}

/// How many pages the shell was asked to load, and web views to destroy.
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

/// Makes a split of a tab and another (0: an empty one is opened): the
/// split's number, and the tab that is in front.
async fn split(shell: &mut FakeShell, tab: u64, beside: u64) -> (u64, u64) {
    match ask_split(shell, tab, beside).await {
        response::Kind::SplitMade(made) => (made.split_id, made.tab_id),
        other => panic!("expected a split, got {other:?}"),
    }
}

async fn end_split(shell: &mut FakeShell, tab: u64) -> response::Kind {
    shell
        .request(request::Kind::EndSplit(EndSplit { tab_id: tab }))
        .await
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
fn a_split_is_two_tabs_of_a_row_shown_side_by_side_whenever_either_is_in_front() {
    run(async {
        let mut shell = FakeShell::fake();
        let (_, subscription, [mail, board, news, story]) = four_tabs(&mut shell).await;
        assert_eq!(
            row(&shell, subscription),
            ["Mail", "Board", "News", "A story"]
        );
        assert_eq!(
            panes(&shell, subscription),
            [] as [&str; 0],
            "a tab alone is no pane"
        );
        let before = work_done(&shell);

        // Mail, with News beside it: they need not be next to each other in
        // the row, and they stay where they were in it. Mail comes in front,
        // and is the one in use.
        let (made, in_front) = split(&mut shell, mail, news).await;
        assert_ne!(made, 0);
        assert_eq!(in_front, mail);
        assert_eq!(
            row(&shell, subscription),
            ["Mail |a", "Board", "News |a", "A story"]
        );
        assert_eq!(front(&shell, subscription), "Mail");
        assert_eq!(panes(&shell, subscription), ["Mail *", "News"]);
        // Each pane is its tab's own page, in its own web view, at its own address.
        let window = shell.window(subscription);
        let shown: Vec<(u64, String)> = window
            .panes
            .iter()
            .map(|pane| (pane.tab_id, pane.address.clone().unwrap_or_default().url))
            .collect();
        assert_eq!(shown, [(mail, MAIL.to_owned()), (news, NEWS.to_owned())]);
        assert_ne!(window.panes[0].web_view_id, window.panes[1].web_view_id);
        assert_eq!(
            window.tabs[0].split_id, made,
            "the row says the split by its number"
        );

        // The other brought in front: the same two, in the same order, and
        // it is the one in use.
        acked(&shell.activate_tab(news).await);
        assert_eq!(front(&shell, subscription), "News");
        assert_eq!(panes(&shell, subscription), ["Mail", "News *"]);

        // A tab of no split brought in front is shown alone. The split is as
        // it was, out of sight.
        acked(&shell.activate_tab(story).await);
        assert_eq!(panes(&shell, subscription), [] as [&str; 0]);
        assert_eq!(
            row(&shell, subscription),
            ["Mail |a", "Board", "News |a", "A story"]
        );
        assert_eq!(
            shell.window(subscription).tabs[2].split_id,
            made,
            "by the same number"
        );

        // And either of its tabs brought back shows both.
        acked(&shell.activate_tab(mail).await);
        assert_eq!(panes(&shell, subscription), ["Mail *", "News"]);

        // None of it loaded a page or destroyed a web view.
        assert_eq!(work_done(&shell), before);
        let _ = board;
    });
}

#[test]
fn with_no_other_named_an_empty_tab_is_opened_beside_and_is_the_one_in_use() {
    run(async {
        let mut shell = FakeShell::fake();
        let (_, subscription, [mail, _, _, _]) = four_tabs(&mut shell).await;

        // After the tab it is beside, as a new tab is; empty, with no web
        // view; in front, where the address field is typed in.
        let (_, fresh) = split(&mut shell, mail, 0).await;
        assert_eq!(
            row(&shell, subscription),
            ["Mail |a", "(empty) |a", "Board", "News", "A story"]
        );
        assert_eq!(front(&shell, subscription), "(empty)");
        assert_eq!(shell.window(subscription).tab.expect("a tab").tab_id, fresh);
        assert_eq!(panes(&shell, subscription), ["Mail", "(empty) * -"]);

        // It becomes any page, as an empty tab does.
        shell.submit(fresh, BOARD).await;
        assert_eq!(panes(&shell, subscription), ["Mail", "Board *"]);
    });
}

#[test]
fn an_empty_tab_opened_beside_a_site_is_among_the_tabs_that_are_no_sites() {
    run(async {
        let mut shell = FakeShell::fake();
        let (_, subscription, [mail, board, _, _]) = four_tabs(&mut shell).await;
        acked(&shell.keep_tab(mail).await);
        acked(&shell.keep_tab(board).await);
        assert_eq!(
            row(&shell, subscription),
            ["Mail S", "Board S", "News", "A story"]
        );

        // The row keeps its parts (041): the Sites first. The empty tab is
        // the first of the tabs that are none, and is shown beside the Site
        // all the same.
        split(&mut shell, mail, 0).await;
        assert_eq!(
            row(&shell, subscription),
            ["Mail S |a", "Board S", "(empty) |a", "News", "A story"]
        );
        assert_eq!(panes(&shell, subscription), ["Mail", "(empty) * -"]);
    });
}

#[test]
fn what_is_no_split_is_refused_and_changes_nothing() {
    run(async {
        let mut shell = FakeShell::fake();
        let (_, subscription, [mail, board, news, story]) = four_tabs(&mut shell).await;
        let (_, other, _) = shell.open_window().await;
        split(&mut shell, mail, board).await;
        acked(&shell.activate_tab(story).await);
        let row_was = row(&shell, subscription);
        let tabs_were = shell.window(subscription).row_tabs;
        let work = work_done(&shell);
        let refused = |code_is: &str, field: &str| (code_is.to_owned(), field.to_owned());

        // A tab there is none of, on either side.
        assert_eq!(
            code(ask_split(&mut shell, 999, news).await),
            refused("tab.unknown", "tab_id")
        );
        assert_eq!(
            code(ask_split(&mut shell, news, 999).await),
            refused("tab.unknown", "beside_tab_id")
        );
        // A tab beside itself.
        assert_eq!(
            code(ask_split(&mut shell, news, news).await),
            refused("split.same_tab", "tab_id")
        );
        // A tab of another row: another window's here.
        assert_eq!(
            code(ask_split(&mut shell, news, other).await),
            refused("split.another_row", "tab_id")
        );
        // A tab that is of a split already, on either side, or with an empty
        // tab to be opened: two pages are the most (D2), and no tab is
        // opened for a split that is not made.
        assert_eq!(
            code(ask_split(&mut shell, mail, news).await),
            refused("split.already", "tab_id")
        );
        assert_eq!(
            code(ask_split(&mut shell, news, board).await),
            refused("split.already", "tab_id")
        );
        assert_eq!(
            code(ask_split(&mut shell, board, 0).await),
            refused("split.already", "tab_id")
        );
        // Ending the split of a tab there is none of, and of a tab of none.
        assert_eq!(
            code(end_split(&mut shell, 999).await),
            refused("tab.unknown", "tab_id")
        );
        assert_eq!(
            code(end_split(&mut shell, news).await),
            refused("split.none", "tab_id")
        );

        assert_eq!(row(&shell, subscription), row_was);
        assert_eq!(shell.window(subscription).row_tabs, tabs_were);
        assert_eq!(front(&shell, subscription), "A story");
        assert_eq!(work_done(&shell), work);
    });
}

#[test]
fn ending_a_split_leaves_its_tabs_in_the_row_and_the_one_in_use_in_front() {
    run(async {
        let mut shell = FakeShell::fake();
        let (_, subscription, [mail, board, _, _]) = four_tabs(&mut shell).await;
        let (first, _) = split(&mut shell, mail, board).await;
        acked(&shell.activate_tab(board).await);
        let work = work_done(&shell);

        // By either of its tabs.
        acked(&end_split(&mut shell, mail).await);
        assert_eq!(
            row(&shell, subscription),
            ["Mail", "Board", "News", "A story"]
        );
        assert_eq!(front(&shell, subscription), "Board");
        assert_eq!(panes(&shell, subscription), [] as [&str; 0]);
        assert_eq!(work_done(&shell), work, "its tabs are tabs as they were");

        // And they can be shown together again: another split, by another number.
        let (second, _) = split(&mut shell, board, mail).await;
        assert_ne!(second, first);
        // In the order they were named: Board, and Mail beside it.
        assert_eq!(panes(&shell, subscription), ["Board *", "Mail"]);
        assert_eq!(
            row(&shell, subscription),
            ["Mail |a", "Board |a", "News", "A story"]
        );
    });
}

#[test]
fn closing_a_tab_of_a_split_ends_it_and_the_other_is_in_front() {
    run(async {
        let mut shell = FakeShell::fake();
        let (_, subscription, [mail, board, news, story]) = four_tabs(&mut shell).await;

        // The one in use is closed: the other comes in front, and not the
        // tab after the one that went (D7).
        split(&mut shell, mail, story).await;
        assert_eq!(panes(&shell, subscription), ["Mail *", "A story"]);
        acked(&shell.close_tab(mail).await);
        assert_eq!(row(&shell, subscription), ["Board", "News", "A story"]);
        assert_eq!(front(&shell, subscription), "A story");
        assert_eq!(panes(&shell, subscription), [] as [&str; 0]);

        // The other one is closed: the one in use stays in front, alone.
        split(&mut shell, story, board).await;
        assert_eq!(panes(&shell, subscription), ["A story *", "Board"]);
        acked(&shell.close_tab(board).await);
        assert_eq!(row(&shell, subscription), ["News", "A story"]);
        assert_eq!(front(&shell, subscription), "A story");
        assert_eq!(panes(&shell, subscription), [] as [&str; 0]);

        // A Site that is closed sleeps, and stays in its row (039): it is
        // shown with nothing any more, and the tab it was shown with is in
        // front, and not the tab after the Site.
        let window = shell.window(subscription).window_id;
        let mail = shell.open_tab(window, MAIL).await;
        acked(&shell.keep_tab(news).await);
        split(&mut shell, news, mail).await;
        assert_eq!(
            row(&shell, subscription),
            ["News S |a", "A story", "Mail |a"]
        );
        acked(&shell.close_tab(news).await);
        assert_eq!(row(&shell, subscription), ["News S z", "A story", "Mail"]);
        assert_eq!(front(&shell, subscription), "Mail");
        assert_eq!(panes(&shell, subscription), [] as [&str; 0]);
    });
}

#[test]
fn two_splits_of_a_row_are_each_their_own() {
    run(async {
        let mut shell = FakeShell::fake();
        let (window, subscription, [mail, board, news, story]) = four_tabs(&mut shell).await;
        let (one, _) = split(&mut shell, mail, board).await;
        let (two, _) = split(&mut shell, news, story).await;
        assert_ne!(one, two);
        assert_eq!(
            row(&shell, subscription),
            ["Mail |a", "Board |a", "News |b", "A story |b"]
        );
        assert_eq!(panes(&shell, subscription), ["News *", "A story"]);
        acked(&shell.activate_tab(board).await);
        assert_eq!(panes(&shell, subscription), ["Mail", "Board *"]);

        // A step along the row goes from tab to tab, as ever: within a
        // split it changes the one in use, and past its end it shows the
        // next tab, with whatever that is shown with.
        let step = StepTab {
            window_id: window,
            to: step_tab::To::Next.into(),
            place: 0,
        };
        acked(&shell.request(request::Kind::StepTab(step)).await);
        assert_eq!(panes(&shell, subscription), ["News *", "A story"]);
        acked(&shell.request(request::Kind::StepTab(step)).await);
        assert_eq!(panes(&shell, subscription), ["News", "A story *"]);

        // One ended: the other is as it was.
        acked(&end_split(&mut shell, news).await);
        assert_eq!(
            row(&shell, subscription),
            ["Mail |a", "Board |a", "News", "A story"]
        );
        acked(&shell.activate_tab(mail).await);
        assert_eq!(panes(&shell, subscription), ["Mail *", "Board"]);
    });
}

#[test]
fn a_site_of_a_shut_group_that_is_shown_in_a_split_is_not_out_of_the_way() {
    run(async {
        let mut shell = FakeShell::fake();
        let (window, subscription, [mail, board, news, story]) = four_tabs(&mut shell).await;
        let response::Kind::GroupMade(work) = shell.make_group(window, "Work").await else {
            panic!("expected a Group");
        };
        acked(&shell.keep_tab(mail).await);
        acked(&shell.keep_tab(board).await);
        acked(&shell.move_to_group(mail, work.group_id).await);
        acked(&shell.move_to_group(board, work.group_id).await);
        acked(&shell.shut_group(work.group_id, true).await);
        // Shut, its Sites are out of the way (041).
        assert_eq!(row(&shell, subscription), ["News", "A story"]);

        // A story, with Mail beside it: Mail is in sight, and so in the row
        // a window draws, though its Group is shut. Board is not.
        split(&mut shell, story, mail).await;
        assert_eq!(
            row(&shell, subscription),
            ["Mail S |a", "News", "A story |a"]
        );
        assert_eq!(panes(&shell, subscription), ["A story *", "Mail"]);

        // Another tab in front: the split is out of sight, and so is the
        // Site of the shut Group. The other tab of the split still says it
        // is of one.
        acked(&shell.activate_tab(news).await);
        assert_eq!(row(&shell, subscription), ["News", "A story |a"]);
        // Back to it, by the tab that is in the row: both again.
        acked(&shell.activate_tab(story).await);
        assert_eq!(
            row(&shell, subscription),
            ["Mail S |a", "News", "A story |a"]
        );
        let _ = board;
    });
}

#[test]
fn a_pane_never_shows_as_secure_a_page_whose_certificate_was_gone_on_past() {
    run(async {
        let mut shell = FakeShell::fake();
        web(&mut shell);
        shell
            .engine
            .untrusted(ROUTER, "Router", "net.tls.untrusted");
        let (window, mail, subscription) = shell.open_window().await;
        shell.submit(mail, MAIL).await;
        let router = shell.open_tab(window, ROUTER).await;
        let answer = shell
            .request(request::Kind::ProceedPastCertificate(
                ProceedPastCertificate { tab_id: router },
            ))
            .await;
        acked(&answer);
        // In front, it is said as it is (026).
        let in_front = shell.window(subscription).tab.expect("a tab");
        assert_eq!(in_front.title, "Router");
        assert_eq!(
            in_front.address.expect("an address").security(),
            Security::Insecure
        );

        // Beside another page, and not the one in use: said the same. The
        // address a pane shows is the one the field would show.
        split(&mut shell, mail, router).await;
        assert_eq!(panes(&shell, subscription), ["Mail *", "Router"]);
        let marks: Vec<Security> = shell
            .window(subscription)
            .panes
            .into_iter()
            .map(|pane| pane.address.expect("an address").security())
            .collect();
        assert_eq!(marks, [Security::Secure, Security::Insecure]);
    });
}

#[test]
fn a_private_windows_tabs_and_a_row_that_is_not_shown_are_split_as_any() {
    run(async {
        let mut shell = FakeShell::fake();
        let (window, subscription, [mail, board, _, _]) = four_tabs(&mut shell).await;

        // A private window (037): its row is a row.
        let (private, first, private_subscription) = shell.open_private_window().await;
        shell.submit(first, NEWS).await;
        let second = shell.open_tab(private, STORY).await;
        split(&mut shell, first, second).await;
        assert_eq!(panes(&shell, private_subscription), ["News *", "A story"]);
        // And nothing of it is the other window's.
        assert_eq!(panes(&shell, subscription), [] as [&str; 0]);
        assert_eq!(
            row(&shell, subscription),
            ["Mail", "Board", "News", "A story"]
        );

        // A row its window is not showing (024): the split is made in it,
        // and is what the window shows when it shows that Space again.
        let home = shell.window(subscription).space_id;
        let made = shell
            .request(request::Kind::CreateSpace(CreateSpace {
                name: "Work".to_owned(),
                ..CreateSpace::default()
            }))
            .await;
        let response::Kind::SpaceCreated(work) = made else {
            panic!("expected a Space, got {made:?}");
        };
        let switch = |space: u64| {
            request::Kind::SwitchSpace(SwitchSpace {
                window_id: window,
                space_id: space,
            })
        };
        acked(&shell.request(switch(work.space_id)).await);
        assert_eq!(row(&shell, subscription), ["(empty)"]);
        split(&mut shell, mail, board).await;
        assert_eq!(
            row(&shell, subscription),
            ["(empty)"],
            "the row that is shown is as it was"
        );
        assert_eq!(panes(&shell, subscription), [] as [&str; 0]);
        acked(&shell.request(switch(home)).await);
        assert_eq!(
            row(&shell, subscription),
            ["Mail |a", "Board |a", "News", "A story"]
        );
        assert_eq!(panes(&shell, subscription), ["Mail *", "Board"]);
    });
}

#[test]
fn a_tab_chosen_while_typing_in_a_splits_empty_tab_is_shown_in_its_place() {
    run(async {
        let mut shell = FakeShell::fake();
        let (_, subscription, [mail, board, news, _]) = four_tabs(&mut shell).await;

        // "Split View" opened an empty tab beside Mail, and the person
        // typed in it and chose a tab that is open (038): the empty tab
        // goes, as it does from any row, and the tab that was chosen is
        // what is shown beside Mail, and is the one in use.
        split(&mut shell, mail, 0).await;
        assert_eq!(panes(&shell, subscription), ["Mail", "(empty) * -"]);
        acked(&shell.choose_tab(news).await);
        assert_eq!(
            row(&shell, subscription),
            ["Mail |a", "Board", "News |a", "A story"]
        );
        assert_eq!(panes(&shell, subscription), ["Mail", "News *"]);

        // A tab of a split is not taken out of it to be put in another: the
        // empty tab goes, its split with it, and the tab that was chosen is
        // in front with what it is shown with.
        let (_, empty) = split(&mut shell, board, 0).await;
        assert_eq!(
            row(&shell, subscription),
            ["Mail |a", "Board |b", "(empty) |b", "News |a", "A story"]
        );
        acked(&shell.choose_tab(news).await);
        assert_eq!(
            row(&shell, subscription),
            ["Mail |a", "Board", "News |a", "A story"]
        );
        assert_eq!(panes(&shell, subscription), ["Mail", "News *"]);
        let _ = empty;

        // The tab the empty one is shown beside, chosen: it is in front,
        // alone.
        acked(&shell.activate_tab(board).await);
        split(&mut shell, board, 0).await;
        acked(&shell.choose_tab(board).await);
        assert_eq!(
            row(&shell, subscription),
            ["Mail |a", "Board", "News |a", "A story"]
        );
        assert_eq!(front(&shell, subscription), "Board");
        assert_eq!(panes(&shell, subscription), [] as [&str; 0]);

        // Brought in front in any other way, a tab takes nobody's place:
        // the empty tab stays, in its split.
        split(&mut shell, board, 0).await;
        let story = shell.window(subscription).tabs[4].tab_id;
        acked(&shell.activate_tab(story).await);
        assert_eq!(
            row(&shell, subscription),
            ["Mail |a", "Board |b", "(empty) |b", "News |a", "A story"]
        );
    });
}

#[test]
fn a_split_made_or_ended_is_undone_as_any_arranging_of_the_row_is() {
    run(async {
        let mut shell = FakeShell::fake();
        let (window, subscription, [mail, board, news, story]) = four_tabs(&mut shell).await;
        assert_eq!(shell.window(subscription).undo_arrangement, "");

        // Made: an undo would undo that, and does. Its tabs are tabs of the
        // row as they were, and the one in front stays in front.
        let (made, _) = split(&mut shell, mail, board).await;
        assert_eq!(shell.window(subscription).undo_arrangement, "split.made");
        acked(&shell.undo_arrangement(window).await);
        assert_eq!(
            row(&shell, subscription),
            ["Mail", "Board", "News", "A story"]
        );
        assert_eq!(front(&shell, subscription), "Mail");
        assert_eq!(panes(&shell, subscription), [] as [&str; 0]);
        assert_eq!(shell.window(subscription).undo_arrangement, "");

        // Ended: an undo brings it back, the same split of the same tabs in
        // the same order, to be shown when either is in front.
        let (made_again, _) = split(&mut shell, board, mail).await;
        assert_ne!(made_again, made);
        acked(&end_split(&mut shell, board).await);
        assert_eq!(shell.window(subscription).undo_arrangement, "split.ended");
        acked(&shell.undo_arrangement(window).await);
        assert_eq!(panes(&shell, subscription), ["Board *", "Mail"]);
        assert_eq!(shell.window(subscription).tabs[0].split_id, made_again);
        // (What is left to undo is its making.)
        assert_eq!(shell.window(subscription).undo_arrangement, "split.made");

        // Another thing done to the row, and undone, leaves a split as it is.
        acked(&shell.keep_tab(news).await);
        assert_eq!(
            row(&shell, subscription),
            ["News S", "Mail |a", "Board |a", "A story"]
        );
        acked(&shell.undo_arrangement(window).await);
        assert_eq!(
            row(&shell, subscription),
            ["Mail |a", "Board |a", "News", "A story"]
        );

        // A split that was ended is not brought back when one of its tabs
        // has gone since: what is left of it is one tab, which is no split.
        acked(&end_split(&mut shell, mail).await);
        acked(&shell.close_tab(board).await);
        assert_eq!(shell.window(subscription).undo_arrangement, "split.ended");
        acked(&shell.undo_arrangement(window).await);
        assert_eq!(row(&shell, subscription), ["Mail", "News", "A story"]);
        let _ = story;
    });
}

#[test]
fn undoing_a_split_made_with_an_empty_tab_ends_the_split_and_leaves_the_tab() {
    run(async {
        let mut shell = FakeShell::fake();
        let (window, subscription, [mail, _, _, _]) = four_tabs(&mut shell).await;
        split(&mut shell, mail, 0).await;
        assert_eq!(
            row(&shell, subscription),
            ["Mail |a", "(empty) |a", "Board", "News", "A story"]
        );
        // The split was the arranging. The tab that was opened for it is a
        // tab that has come since, and stays (044): it is closed as any tab
        // is.
        acked(&shell.undo_arrangement(window).await);
        assert_eq!(panes(&shell, subscription), [] as [&str; 0]);
        assert_eq!(front(&shell, subscription), "(empty)");
        assert_eq!(shell.window(subscription).row_tabs, 5);
        assert!(
            row(&shell, subscription)
                .iter()
                .all(|tab| !tab.contains('|'))
        );
    });
}
