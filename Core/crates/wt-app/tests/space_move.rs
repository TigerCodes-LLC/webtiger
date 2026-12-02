//! A tab moved to another Space (090), through the contract, against the
//! scripted engine: with the same logins its page goes with it; with other
//! logins it arrives asleep at its address, and its web view is closed; a
//! Site arrives as a Site; the row it left shows what closing it would
//! have; and the window stays on the Space it shows.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test's helpers fail the test the way its assertions do"
)]

use std::path::Path;

use std::rc::Rc;

use wt_core::{Clock, ManualClock, Timestamp};
use wt_proto::v1::{
    CreateSpace, GuardSwitch, MoveTabToSpace, SetGuard, SplitTab, SwitchSpace, TabView,
    host_request, request, response, set_guard,
};
use wt_testkit::{FakeEngine, FakeShell, run};

const HOME_PAGE: &str = "https://example.com/";
const WORK_PAGE: &str = "https://work.example.com/";
const WIKI: &str = "https://work.example.com/wiki";
const PLAY_PAGE: &str = "https://example.org/";
const BESIDE: &str = "https://work.example.com/beside";
const REPORT: &str = "https://work.example.com/files/report.pdf";

/// The web the tests browse.
fn web(mut shell: FakeShell) -> FakeShell {
    shell.engine.page(HOME_PAGE, "Example Domain");
    shell.engine.page(WORK_PAGE, "Work");
    shell.engine.page(WIKI, "Wiki");
    shell.engine.page(BESIDE, "Beside");
    shell.engine.page(PLAY_PAGE, "Another Place");
    shell
}

fn fake() -> FakeShell {
    web(FakeShell::fake())
}

/// Starts the app in `folder`: a store on disk, and a session.
fn live(folder: &Path) -> FakeShell {
    web(FakeShell::live(folder))
}

fn error_code(answer: response::Kind) -> String {
    match answer {
        response::Kind::Error(error) => error.code,
        other => panic!("expected an error, got {other:?}"),
    }
}

/// Makes a Space: with logins of its own for `share` 0. Its id.
async fn make(shell: &mut FakeShell, name: &str, share: u64) -> u64 {
    let answer = shell
        .request(request::Kind::CreateSpace(CreateSpace {
            name: name.to_owned(),
            share_logins_with: share,
            colour: String::new(),
            icon: String::new(),
        }))
        .await;
    let response::Kind::SpaceCreated(made) = answer else {
        panic!("CreateSpace answers SpaceCreated, not {answer:?}");
    };
    made.space_id
}

async fn ask_to_switch(shell: &mut FakeShell, window: u64, space: u64) -> response::Kind {
    shell
        .request(request::Kind::SwitchSpace(SwitchSpace {
            window_id: window,
            space_id: space,
        }))
        .await
}

async fn switch(shell: &mut FakeShell, window: u64, space: u64) {
    let answer = ask_to_switch(shell, window, space).await;
    assert!(matches!(answer, response::Kind::Ack(_)), "{answer:?}");
}

/// The tab in front, whole.
fn front(shell: &FakeShell, subscription: u64) -> TabView {
    shell.window(subscription).tab.expect("a window has a tab")
}

/// The Space a window shows: its id and its name.
fn shown(shell: &FakeShell, subscription: u64) -> (u64, String) {
    let window = shell.window(subscription);
    (window.space_id, window.space_name)
}

/// The login set the core asked for a web view in.
fn logins_of(shell: &FakeShell, web_view: u64) -> String {
    shell
        .host_requests
        .iter()
        .find_map(|request| match request {
            host_request::Kind::WebViewCreate(create) if create.web_view_id == web_view => {
                Some(create.login_set.clone().unwrap_or_default().id)
            }
            _ => None,
        })
        .expect("the web view was asked for")
}

/// The web views the shell still has, each with its login set.
fn alive(shell: &FakeShell) -> Vec<(u64, String)> {
    shell
        .engine
        .web_views
        .iter()
        .map(|(id, view)| (*id, view.login_set.clone()))
        .collect()
}

/// The addresses the shell was asked to load, in order: by a load, or by
/// waking a tab from its kept state.
fn loads(shell: &FakeShell) -> Vec<String> {
    shell
        .host_requests
        .iter()
        .filter_map(|request| match request {
            host_request::Kind::WebViewLoad(load) => Some(load.url.clone()),
            host_request::Kind::WebViewRestore(restore) => Some(restore.url.clone()),
            _ => None,
        })
        .collect()
}

/// A window that shows "Work", a Space with logins of its own, with two
/// pages open in it; the app's own Space has one. The window, its
/// subscription, the app's own Space, Work, and Work's two web views.
async fn a_window_at_work(shell: &mut FakeShell) -> (u64, u64, u64, u64, [u64; 2]) {
    let (window, tab, subscription) = shell.open_window().await;
    let home = shown(shell, subscription).0;
    shell.submit(tab, HOME_PAGE).await;
    let work = make(shell, "Work", 0).await;
    switch(shell, window, work).await;
    let first = front(shell, subscription);
    shell.submit(first.tab_id, WORK_PAGE).await;
    let first = front(shell, subscription).web_view_id;
    shell.open_tab(window, WIKI).await;
    let second = front(shell, subscription).web_view_id;
    assert_ne!(first, second);
    (window, subscription, home, work, [first, second])
}

async fn ask_to_move(shell: &mut FakeShell, tab: u64, space: u64) -> response::Kind {
    shell
        .request(request::Kind::MoveTabToSpace(MoveTabToSpace {
            tab_id: tab,
            space_id: space,
        }))
        .await
}

/// Moves a tab to a Space, which is to be done.
async fn move_to(shell: &mut FakeShell, tab: u64, space: u64) {
    let answer = ask_to_move(shell, tab, space).await;
    assert!(matches!(answer, response::Kind::Ack(_)), "{answer:?}");
}

/// The row the window shows, a tab at a time: its title (or "-" for an empty
/// tab), then "site" for a Site, "favourite" for a Favourite, "grouped" for
/// one that is in a Group, "asleep" for one that sleeps, and "*" for the one
/// in front.
fn row(shell: &FakeShell, subscription: u64) -> Vec<String> {
    let window = shell.window(subscription);
    let front = window.tab.clone().unwrap_or_default().tab_id;
    window
        .tabs
        .iter()
        .map(|tab| {
            let mut said = if tab.title.is_empty() {
                "-".to_owned()
            } else {
                tab.title.clone()
            };
            for (is, word) in [
                (tab.kept, " site"),
                (tab.favourite, " favourite"),
                (tab.group_id != 0, " grouped"),
                (tab.asleep, " asleep"),
                (tab.tab_id == front, " *"),
            ] {
                if is {
                    said.push_str(word);
                }
            }
            said
        })
        .collect()
}

/// The id of the tab of the row the window shows that has this title.
fn tab_called(shell: &FakeShell, subscription: u64, title: &str) -> u64 {
    shell
        .window(subscription)
        .tabs
        .iter()
        .find(|tab| tab.title == title)
        .unwrap_or_else(|| panic!("no tab called {title}"))
        .tab_id
}

/// The web views the shell was asked to destroy, in order.
fn destroyed(shell: &FakeShell) -> Vec<u64> {
    shell
        .host_requests
        .iter()
        .filter_map(|request| match request {
            host_request::Kind::WebViewDestroy(destroy) => Some(destroy.web_view_id),
            _ => None,
        })
        .collect()
}

#[test]
fn with_the_same_logins_a_tabs_page_goes_with_it_and_the_window_stays() {
    run(async {
        let mut shell = fake();
        let (window, subscription, _, work, pages) = a_window_at_work(&mut shell).await;
        let project = make(&mut shell, "Project", work).await;
        assert_eq!(row(&shell, subscription), ["Work", "Wiki *"]);
        let wiki = tab_called(&shell, subscription, "Wiki");
        // Its page has asked for a download, which waits for the person to
        // say whether its site may.
        shell.report(FakeEngine::download_requested(
            pages[1],
            9,
            REPORT,
            "asked.pdf",
            "application/pdf",
            1,
        ));
        shell.settle().await;
        let loads_before = loads(&shell).len();

        move_to(&mut shell, wiki, project).await;
        assert_eq!(
            shell.engine.download_cancels,
            [],
            "what its page asked goes with the page"
        );

        // The window shows the Space it showed; in the row the tab left,
        // what closing it would have left in front.
        assert_eq!(shown(&shell, subscription), (work, "Work".to_owned()));
        assert_eq!(row(&shell, subscription), ["Work *"]);
        // Its page is as it was: nothing was closed, and nothing loaded.
        assert_eq!(destroyed(&shell), Vec::<u64>::new());
        assert_eq!(loads(&shell).len(), loads_before);
        assert!(alive(&shell).iter().any(|(id, _)| *id == pages[1]));

        // It is the last of the other Space's row, and not in front there:
        // an empty tab is, which the row had when the window first made it.
        switch(&mut shell, window, project).await;
        assert_eq!(row(&shell, subscription), ["- *", "Wiki"]);
        // Brought in front it is the page it was, in the web view it had:
        // nothing is loaded again.
        shell.activate_tab(wiki).await;
        assert_eq!(row(&shell, subscription), ["-", "Wiki *"]);
        assert_eq!(front(&shell, subscription).web_view_id, pages[1]);
        assert_eq!(loads(&shell).len(), loads_before);
        assert_eq!(alive(&shell).len(), 3, "Home's page, Work's and the wiki");
    });
}

#[test]
fn with_other_logins_a_tab_arrives_asleep_at_its_address_and_loads_under_the_new_ones() {
    run(async {
        let mut shell = fake();
        let (window, subscription, home, work, pages) = a_window_at_work(&mut shell).await;
        let work_logins = logins_of(&shell, pages[0]);
        let wiki = tab_called(&shell, subscription, "Wiki");
        // It has somewhere to go back to, in Work.
        shell.submit(wiki, BESIDE).await;
        assert!(front(&shell, subscription).can_go_back);
        // Its page has asked for a download, which waits for an answer; and
        // it leaves the front, so that a state is kept for it.
        shell.report(FakeEngine::download_requested(
            pages[1],
            9,
            REPORT,
            "asked.pdf",
            "application/pdf",
            1,
        ));
        shell.settle().await;
        let first = tab_called(&shell, subscription, "Work");
        shell.activate_tab(first).await;
        assert_eq!(row(&shell, subscription), ["Work *", "Beside"]);
        assert!(
            shell.engine.states_asked.contains(&pages[1]),
            "a state was kept"
        );
        let loads_before = loads(&shell).len();
        let restores_before = shell.engine.restores.len();

        move_to(&mut shell, wiki, home).await;

        // Its page does not come: the web view is closed, and no other; and
        // what the page had asked has nobody to ask.
        assert_eq!(destroyed(&shell), [pages[1]]);
        assert_eq!(shell.engine.download_cancels, [9]);
        assert_eq!(shown(&shell, subscription), (work, "Work".to_owned()));
        assert_eq!(row(&shell, subscription), ["Work *"]);
        assert_eq!(
            loads(&shell).len(),
            loads_before,
            "nothing is loaded behind"
        );
        // A word that comes late from the web view that was closed is
        // nobody's: the tab says what it said.
        shell.report(FakeEngine::title(pages[1], "A late word"));
        shell.settle().await;

        // In Home it is the last, asleep, saying the page it was at.
        switch(&mut shell, window, home).await;
        assert_eq!(
            row(&shell, subscription),
            ["Example Domain *", "Beside asleep"]
        );
        // Looked at, it loads where it was, anew, under Home's logins; with
        // nowhere to go back to.
        shell.activate_tab(wiki).await;
        assert_eq!(row(&shell, subscription), ["Example Domain", "Beside *"]);
        assert_eq!(loads(&shell)[loads_before..], [BESIDE.to_owned()]);
        assert_eq!(
            shell.engine.restores.len(),
            restores_before,
            "it wakes from no state that was kept under the other logins"
        );
        let woken = front(&shell, subscription);
        assert!(!woken.can_go_back, "its way back was Work's");
        let now = logins_of(&shell, woken.web_view_id);
        assert_ne!(now, work_logins);
        assert_eq!(
            now,
            alive(&shell)[0].1,
            "Home's logins, as Home's own page has"
        );
    });
}

#[test]
fn a_site_arrives_as_a_site_in_no_group_and_no_favourite() {
    run(async {
        let mut shell = fake();
        let (window, subscription, home, work, _) = a_window_at_work(&mut shell).await;
        let project = make(&mut shell, "Project", work).await;
        // Two Sites in Work: one a Favourite, one in a Group.
        let first = tab_called(&shell, subscription, "Work");
        let wiki = tab_called(&shell, subscription, "Wiki");
        for tab in [first, wiki] {
            let kept = shell.keep_tab(tab).await;
            assert!(matches!(kept, response::Kind::Ack(_)), "{kept:?}");
        }
        let favoured = shell.set_favourite(first, true).await;
        assert!(matches!(favoured, response::Kind::Ack(_)), "{favoured:?}");
        let group = match shell.make_group(window, "Reading").await {
            response::Kind::GroupMade(made) => made.group_id,
            other => panic!("MakeGroup answers GroupMade, not {other:?}"),
        };
        let grouped = shell.move_to_group(wiki, group).await;
        assert!(matches!(grouped, response::Kind::Ack(_)), "{grouped:?}");
        assert_eq!(
            row(&shell, subscription),
            ["Work site favourite", "Wiki site grouped *"]
        );

        // The same logins: a Site still, awake, in no Group, no Favourite.
        move_to(&mut shell, first, project).await;
        switch(&mut shell, window, project).await;
        assert_eq!(row(&shell, subscription), ["Work site", "- *"]);
        assert_eq!(shell.window(subscription).groups, []);

        // Other logins: a Site still, asleep at its home, among Home's
        // Sites, before Home's own tab.
        move_to(&mut shell, wiki, home).await;
        switch(&mut shell, window, home).await;
        assert_eq!(
            row(&shell, subscription),
            ["Wiki site asleep", "Example Domain *"]
        );
        assert_eq!(shell.window(subscription).groups, []);
        // Work has what was left: an empty tab, for a row that had no other.
        switch(&mut shell, window, work).await;
        assert_eq!(row(&shell, subscription), ["- *"]);
    });
}

#[test]
fn a_tab_shown_beside_another_leaves_that_showing() {
    run(async {
        let mut shell = fake();
        let (_, subscription, home, _, _) = a_window_at_work(&mut shell).await;
        let first = tab_called(&shell, subscription, "Work");
        let wiki = tab_called(&shell, subscription, "Wiki");
        let split = shell
            .request(request::Kind::SplitTab(SplitTab {
                tab_id: first,
                beside_tab_id: wiki,
            }))
            .await;
        assert!(matches!(split, response::Kind::SplitMade(_)), "{split:?}");
        assert_eq!(shell.window(subscription).panes.len(), 2);

        move_to(&mut shell, wiki, home).await;

        // One page is shown: the one it was shown beside.
        assert!(shell.window(subscription).panes.len() < 2);
        assert_eq!(row(&shell, subscription), ["Work *"]);
    });
}

#[test]
fn what_cannot_be_moved_is_refused_and_a_tab_moved_where_it_is_stays() {
    run(async {
        let mut shell = fake();
        let (_, subscription, _, work, _) = a_window_at_work(&mut shell).await;
        let wiki = tab_called(&shell, subscription, "Wiki");
        let (_, private_tab, private_subscription) = shell.open_private_window().await;
        shell.submit(private_tab, PLAY_PAGE).await;
        let requests = shell.host_requests.len();

        for (tab, space, code) in [
            (4242, work, "tab.unknown"),
            (0, work, "tab.unknown"),
            (wiki, 4242, "space.unknown"),
            (wiki, 0, "space.unknown"),
            // A private window's row is no Space to move to; and nothing
            // leaves a private window for a Space.
            (wiki, 1_u64 << 62, "space.unknown"),
            (wiki, (1_u64 << 62) + 1, "space.unknown"),
            (private_tab, work, "tab.private"),
        ] {
            let answer = ask_to_move(&mut shell, tab, space).await;
            assert_eq!(error_code(answer), code, "{tab} to {space}");
        }
        // To the Space it is in: done, with nothing changed.
        move_to(&mut shell, wiki, work).await;

        assert_eq!(row(&shell, subscription), ["Work", "Wiki *"]);
        assert_eq!(row(&shell, private_subscription), ["Another Place *"]);
        assert_eq!(
            shell.host_requests.len(),
            requests,
            "nothing was asked of the shell"
        );
    });
}

#[test]
fn a_tab_moved_to_a_space_the_window_has_not_shown_is_the_last_of_what_was_kept_of_it() {
    run(async {
        let folder = tempfile::tempdir().unwrap();
        let (home, work) = {
            let mut shell = live(folder.path());
            let (window, subscription, home, work, _) = a_window_at_work(&mut shell).await;
            // The app is left showing Home.
            switch(&mut shell, window, home).await;
            assert_eq!(row(&shell, subscription), ["Example Domain *"]);
            (home, work)
        };

        // The app starts at Home; Work is what the session kept of it, and
        // the window has not shown it.
        let mut shell = live(folder.path());
        let (window, _, subscription) = shell.open_window().await;
        assert_eq!(shown(&shell, subscription).0, home);
        let tab = tab_called(&shell, subscription, "Example Domain");
        move_to(&mut shell, tab, work).await;

        // Home is left with an empty tab; and Work has its tabs as they
        // were kept, with the one that came last, asleep.
        assert_eq!(row(&shell, subscription), ["- *"]);
        switch(&mut shell, window, work).await;
        let said = row(&shell, subscription);
        assert_eq!(said.len(), 3, "{said:?}");
        assert!(said[0].starts_with("Work"), "{said:?}");
        assert!(said[1].starts_with("Wiki"), "{said:?}");
        assert_eq!(said[2], "Example Domain asleep");
        drop(shell);

        // And after a quit it is where it was moved to.
        let mut shell = live(folder.path());
        let (window, _, subscription) = shell.open_window().await;
        switch(&mut shell, window, work).await;
        let said = row(&shell, subscription);
        assert!(
            said.iter().any(|tab| tab.starts_with("Example Domain")),
            "{said:?}"
        );
        switch(&mut shell, window, home).await;
        assert_eq!(row(&shell, subscription), ["- *"]);
    });
}

#[test]
fn the_tab_that_comes_forward_in_the_row_it_left_is_woken() {
    run(async {
        let folder = tempfile::tempdir().unwrap();
        let home = {
            let mut shell = live(folder.path());
            let (_, _, home, _, _) = a_window_at_work(&mut shell).await;
            home
        };
        // The app starts where it was, at Work, with the wiki in front: the
        // other tab of Work sleeps on.
        let mut shell = live(folder.path());
        let (_, _, subscription) = shell.open_window().await;
        assert_eq!(row(&shell, subscription), ["Work asleep", "Wiki *"]);
        assert!(!loads(&shell).iter().any(|url| url == WORK_PAGE));
        let wiki = tab_called(&shell, subscription, "Wiki");

        move_to(&mut shell, wiki, home).await;

        // The tab that is in front now is loaded: no window is left showing
        // a tab that sleeps.
        assert_eq!(row(&shell, subscription), ["Work *"]);
        assert!(
            loads(&shell).iter().any(|url| url == WORK_PAGE),
            "{:?}",
            loads(&shell)
        );
    });
}

#[test]
fn a_tabs_time_out_of_sight_begins_again_where_it_arrives() {
    run(async {
        let clock = Rc::new(ManualClock::new(Timestamp(1_700_000_000_000)));
        let mut shell = web(FakeShell::fake_at(Rc::clone(&clock) as Rc<dyn Clock>));
        let (window, subscription, home, work, _) = a_window_at_work(&mut shell).await;
        // Home tidies its tabs after twelve hours out of sight; Work after
        // thirty days.
        for (space, after) in [(home, 43_200), (work, 2_592_000)] {
            let set = shell.set_tidying(space, after).await;
            assert!(matches!(set, response::Kind::Ack(_)), "{set:?}");
        }
        // The wiki leaves the front, and is out of sight for a day: in Work
        // that is not long.
        let wiki = tab_called(&shell, subscription, "Wiki");
        let first = tab_called(&shell, subscription, "Work");
        shell.activate_tab(first).await;
        shell.a_minute_passes().await;
        clock.advance_millis(86_400_000);
        shell.a_minute_passes().await;
        assert_eq!(row(&shell, subscription), ["Work *", "Wiki"]);

        // Moved to Home, its time begins there: it is not tidied for the
        // day it was out of sight somewhere else.
        move_to(&mut shell, wiki, home).await;
        shell.a_minute_passes().await;
        shell.a_minute_passes().await;
        switch(&mut shell, window, home).await;
        assert_eq!(
            row(&shell, subscription),
            ["Example Domain *", "Wiki asleep"]
        );
        let (archived, _) = shell.archive(window, 0, 0).await;
        assert!(archived.is_empty(), "{archived:?}");
    });
}

#[test]
fn an_empty_tab_arrives_empty() {
    run(async {
        let mut shell = fake();
        let (window, subscription, home, _, _) = a_window_at_work(&mut shell).await;
        let empty = shell.open_tab(window, "").await;
        assert_eq!(row(&shell, subscription), ["Work", "Wiki", "- *"]);

        // Other logins, and nowhere to wake: an empty tab still, not asleep.
        move_to(&mut shell, empty, home).await;

        assert_eq!(row(&shell, subscription), ["Work", "Wiki *"]);
        switch(&mut shell, window, home).await;
        assert_eq!(row(&shell, subscription), ["Example Domain *", "-"]);
        shell.activate_tab(empty).await;
        assert_eq!(row(&shell, subscription), ["Example Domain", "- *"]);
    });
}

#[test]
fn a_page_that_came_with_its_tab_is_under_the_guard_of_the_space_it_is_in() {
    run(async {
        let mut shell = fake();
        let (window, subscription, _, work, _) = a_window_at_work(&mut shell).await;
        let project = make(&mut shell, "Project", work).await;
        // Guard is off in Project, and on in Work.
        let set = shell
            .request(request::Kind::SetGuard(SetGuard {
                switch: GuardSwitch::Off as i32,
                of: Some(set_guard::Of::SpaceId(project)),
            }))
            .await;
        assert!(matches!(set, response::Kind::Ack(_)), "{set:?}");
        let wiki = tab_called(&shell, subscription, "Wiki");
        assert!(front(&shell, subscription).guard.unwrap_or_default().on);

        move_to(&mut shell, wiki, project).await;
        switch(&mut shell, window, project).await;
        shell.activate_tab(wiki).await;

        // The same page, alive: and Guard is what its Space says now.
        let guard = front(&shell, subscription).guard.unwrap_or_default();
        assert!(!guard.on, "{guard:?}");
        assert_eq!(guard.space, GuardSwitch::Off as i32);
    });
}

#[test]
fn a_tab_takes_the_place_of_the_empty_tab_a_row_was_left_with() {
    run(async {
        let mut shell = fake();
        let (window, subscription, _, work, pages) = a_window_at_work(&mut shell).await;
        let project = make(&mut shell, "Project", work).await;
        let first = tab_called(&shell, subscription, "Work");
        let wiki = tab_called(&shell, subscription, "Wiki");
        // Both of Work's tabs go: it is left with an empty one in their place.
        move_to(&mut shell, first, project).await;
        move_to(&mut shell, wiki, project).await;
        assert_eq!(row(&shell, subscription), ["- *"]);
        let loads_before = loads(&shell).len();

        // One comes back, with its page: it is Work's only tab, and in front.
        move_to(&mut shell, wiki, work).await;

        assert_eq!(row(&shell, subscription), ["Wiki *"]);
        assert_eq!(front(&shell, subscription).web_view_id, pages[1]);
        assert_eq!(
            loads(&shell).len(),
            loads_before,
            "nothing is loaded for it"
        );
        // And Project has the other after the empty tab it began with, which
        // a person might have opened: that one stays, and is in front.
        switch(&mut shell, window, project).await;
        assert_eq!(row(&shell, subscription), ["- *", "Work"]);
    });
}

#[test]
fn a_tab_that_takes_an_empty_tabs_place_out_of_sight_sleeps_until_its_space_is_shown() {
    run(async {
        let mut shell = fake();
        let (window, subscription, home, work, _) = a_window_at_work(&mut shell).await;
        // Home's only tab goes to Work: Home is left with an empty one. The
        // window shows Work.
        switch(&mut shell, window, home).await;
        let example = tab_called(&shell, subscription, "Example Domain");
        move_to(&mut shell, example, work).await;
        assert_eq!(row(&shell, subscription), ["- *"]);
        switch(&mut shell, window, work).await;
        let wiki = tab_called(&shell, subscription, "Wiki");
        let loads_before = loads(&shell).len();

        // The wiki goes to Home, whose logins are others: it is in front
        // there, of a row nobody is looking at, and is not loaded. (What is
        // loaded is the tab that came in front in Work, which the window
        // shows: the one that came from Home, and slept.)
        move_to(&mut shell, wiki, home).await;
        assert_eq!(loads(&shell)[loads_before..], [HOME_PAGE.to_owned()]);
        assert_eq!(row(&shell, subscription), ["Work", "Example Domain *"]);

        // Shown, Home has it alone, and it loads.
        switch(&mut shell, window, home).await;
        assert_eq!(row(&shell, subscription), ["Wiki *"]);
        assert_eq!(
            loads(&shell)[loads_before..],
            [HOME_PAGE.to_owned(), WIKI.to_owned()]
        );
    });
}

#[test]
fn the_empty_tab_a_row_was_left_with_stays_once_it_has_a_page() {
    run(async {
        let mut shell = fake();
        let (_, subscription, _, work, _) = a_window_at_work(&mut shell).await;
        let project = make(&mut shell, "Project", work).await;
        let first = tab_called(&shell, subscription, "Work");
        let wiki = tab_called(&shell, subscription, "Wiki");
        move_to(&mut shell, first, project).await;
        move_to(&mut shell, wiki, project).await;
        assert_eq!(row(&shell, subscription), ["- *"]);
        // The person goes somewhere in the tab the row was left with: it is
        // theirs now.
        let left = front(&shell, subscription).tab_id;
        shell.submit(left, BESIDE).await;
        assert_eq!(row(&shell, subscription), ["Beside *"]);

        move_to(&mut shell, wiki, work).await;

        // It stays, in front; the tab that came is after it.
        assert_eq!(row(&shell, subscription), ["Beside *", "Wiki"]);
    });
}
