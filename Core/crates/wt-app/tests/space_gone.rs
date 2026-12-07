//! Deleting a Space (088), through the contract, against the scripted
//! engine: a Space goes with its tabs, whose pages are closed, and with
//! what is kept of it; its logins go with it where no other Space has
//! them, and the shell is asked to delete the engine's store for them; a
//! window that showed it shows the one beside it; and a store an engine
//! would not delete is asked for again at the next start.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test's helpers fail the test the way its assertions do"
)]

use std::path::Path;

use wt_proto::v1::{
    AddLinkRule, CloseWindow, CreateSpace, DeleteSpace, GuardSwitch, LinkRuleHow, OpenAddress,
    QueryDownloads, QueryHistory, QueryLinkRules, QuerySpaces, SetGuard, SwitchSpace, TabView,
    host_request, request, response, set_guard,
};
use wt_store::Store;
use wt_testkit::{FakeEngine, FakeShell, run};

const HOME_PAGE: &str = "https://example.com/";
const WORK_PAGE: &str = "https://work.example.com/";
const WIKI: &str = "https://work.example.com/wiki";
const PLAY_PAGE: &str = "https://example.org/";
const REPORT: &str = "https://work.example.com/files/report.pdf";
const BESIDE: &str = "https://work.example.com/beside";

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

async fn ask_to_delete(shell: &mut FakeShell, space: u64) -> response::Kind {
    shell
        .request(request::Kind::DeleteSpace(DeleteSpace { space_id: space }))
        .await
}

/// Deletes a Space that is to go.
async fn delete(shell: &mut FakeShell, space: u64) {
    let answer = ask_to_delete(shell, space).await;
    assert!(matches!(answer, response::Kind::Ack(_)), "{answer:?}");
}

/// The Spaces as the core lists them: each one's id and name.
async fn spaces(shell: &mut FakeShell) -> Vec<(u64, String)> {
    let answer = shell
        .request(request::Kind::QuerySpaces(QuerySpaces {}))
        .await;
    let response::Kind::SpacesPage(page) = answer else {
        panic!("QuerySpaces answers SpacesPage, not {answer:?}");
    };
    page.spaces
        .into_iter()
        .map(|space| (space.space_id, space.name))
        .collect()
}

/// The names of the Spaces, in their order.
async fn names(shell: &mut FakeShell) -> Vec<String> {
    spaces(shell)
        .await
        .into_iter()
        .map(|(_, name)| name)
        .collect()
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

/// The strip: each tab's title.
fn titles(shell: &FakeShell, subscription: u64) -> Vec<String> {
    shell
        .window(subscription)
        .tabs
        .into_iter()
        .map(|tab| tab.title)
        .collect()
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

/// What the shell was asked of web views going and of stores to delete, in
/// the order it was asked: "destroy <web view>" and "delete <login set>".
fn going(shell: &FakeShell) -> Vec<String> {
    shell
        .host_requests
        .iter()
        .filter_map(|request| match request {
            host_request::Kind::WebViewDestroy(destroy) => {
                Some(format!("destroy {}", destroy.web_view_id))
            }
            host_request::Kind::LoginSetDelete(delete) => Some(format!(
                "delete {}",
                delete.login_set.clone().unwrap_or_default().id
            )),
            _ => None,
        })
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

/// Whether any of the store's files in `folder` has those bytes in it, as
/// the files are now: the database, and what is beside it.
fn holds(folder: &Path, needle: &str) -> bool {
    std::fs::read_dir(folder)
        .unwrap()
        .filter_map(|entry| std::fs::read(entry.unwrap().path()).ok())
        .any(|bytes| {
            bytes
                .windows(needle.len())
                .any(|window| window == needle.as_bytes())
        })
}

/// The addresses in a window's history, newest first.
async fn history(shell: &mut FakeShell, window: u64) -> Vec<String> {
    let answer = shell
        .request(request::Kind::QueryHistory(QueryHistory {
            window_id: window,
            ..Default::default()
        }))
        .await;
    let response::Kind::HistoryPage(page) = answer else {
        panic!("QueryHistory answers HistoryPage, not {answer:?}");
    };
    page.entries.into_iter().map(|entry| entry.url).collect()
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

#[test]
fn a_space_goes_with_its_pages_and_its_logins_and_the_window_shows_the_one_before_it() {
    run(async {
        let mut shell = fake();
        let (window, subscription, home, work, pages) = a_window_at_work(&mut shell).await;
        let play = make(&mut shell, "Play", 0).await;
        let logins = logins_of(&shell, pages[0]);
        assert_eq!(logins_of(&shell, pages[1]), logins);
        assert_eq!(alive(&shell).len(), 3, "Home's page and Work's two");
        assert_eq!(names(&mut shell).await, ["", "Work", "Play"]);

        delete(&mut shell, work).await;

        // It is in no list, and no window can be shown it.
        assert_eq!(
            spaces(&mut shell).await,
            [(home, String::new()), (play, "Play".to_owned())]
        );
        assert_eq!(
            error_code(ask_to_switch(&mut shell, window, work).await),
            "space.unknown"
        );
        // The window shows the one before it, as that one was left.
        assert_eq!(shown(&shell, subscription), (home, String::new()));
        assert_eq!(titles(&shell, subscription), ["Example Domain"]);
        // Its pages are closed; and then, with no web view of its logins
        // left, the engine's store for them is deleted.
        assert_eq!(
            going(&shell),
            [
                format!("destroy {}", pages[0]),
                format!("destroy {}", pages[1]),
                format!("delete {logins}"),
            ]
        );
        assert_eq!(shell.engine.login_set_deletes, [(logins.clone(), true)]);
        assert!(alive(&shell).iter().all(|(_, of)| *of != logins));
        assert_eq!(alive(&shell).len(), 1, "Home's page is as it was");

        // The first of the list, while the window shows it: the window
        // shows the one after it.
        let home_logins = alive(&shell)[0].1.clone();
        delete(&mut shell, home).await;
        assert_eq!(shown(&shell, subscription), (play, "Play".to_owned()));
        assert_eq!(names(&mut shell).await, ["Play"]);
        assert_eq!(shell.engine.login_set_deletes.len(), 2);
        assert_eq!(shell.engine.login_set_deletes[1], (home_logins, true));
        assert_eq!(alive(&shell), [], "Play has no page yet");
    });
}

#[test]
fn the_only_space_and_one_that_is_not_there_are_not_deleted() {
    run(async {
        let mut shell = fake();
        let (window, tab, subscription) = shell.open_window().await;
        let home = shown(&shell, subscription).0;
        shell.submit(tab, HOME_PAGE).await;

        // The only one there is; and a download that is coming in its
        // logins is left to come.
        let page = front(&shell, subscription).web_view_id;
        shell.report(FakeEngine::download_chosen(page, 7, REPORT, "report.pdf"));
        shell.settle().await;
        assert_eq!(
            error_code(ask_to_delete(&mut shell, home).await),
            "space.only"
        );
        assert_eq!(shell.engine.download_cancels, []);
        assert_eq!(shell.window(subscription).downloads_active, 1);
        // One there is not, with one Space and with two.
        assert_eq!(
            error_code(ask_to_delete(&mut shell, 4242).await),
            "space.unknown"
        );
        let work = make(&mut shell, "Work", 0).await;
        for nowhere in [0, 4242, u64::MAX] {
            assert_eq!(
                error_code(ask_to_delete(&mut shell, nowhere).await),
                "space.unknown"
            );
        }

        // Nothing has changed, and nothing was asked of the shell.
        assert_eq!(
            spaces(&mut shell).await,
            [(home, String::new()), (work, "Work".to_owned())]
        );
        assert_eq!(shown(&shell, subscription), (home, String::new()));
        assert_eq!(titles(&shell, subscription), ["Example Domain"]);
        assert_eq!(going(&shell), Vec::<String>::new());
        assert_eq!(alive(&shell).len(), 1);

        // With another there, the one that was the only one can go; and
        // the one that is left cannot. A Space that has gone is one there
        // is not.
        delete(&mut shell, home).await;
        assert_eq!(
            error_code(ask_to_delete(&mut shell, work).await),
            "space.only"
        );
        assert_eq!(
            error_code(ask_to_delete(&mut shell, home).await),
            "space.unknown"
        );
        assert_eq!(names(&mut shell).await, ["Work"]);
        let _ = window;
    });
}

#[test]
fn logins_that_another_space_has_stay_until_the_last_space_that_has_them_goes() {
    run(async {
        let mut shell = fake();
        let (window, subscription, home, work, pages) = a_window_at_work(&mut shell).await;
        let logins = logins_of(&shell, pages[0]);
        // A second Space with Work's logins, with a page of its own.
        let project = make(&mut shell, "Project", work).await;
        switch(&mut shell, window, project).await;
        let tab = front(&shell, subscription).tab_id;
        shell.submit(tab, PLAY_PAGE).await;
        let page = front(&shell, subscription).web_view_id;
        assert_eq!(logins_of(&shell, page), logins);

        delete(&mut shell, work).await;

        // Work's pages are closed. Its logins are Project's too: no store
        // is deleted, Project's page is as it was, and what the logins
        // had seen is still theirs.
        assert_eq!(
            going(&shell),
            [
                format!("destroy {}", pages[0]),
                format!("destroy {}", pages[1])
            ]
        );
        assert_eq!(shell.engine.login_set_deletes, []);
        assert_eq!(shown(&shell, subscription), (project, "Project".to_owned()));
        assert_eq!(alive(&shell).len(), 2, "Home's page and Project's");
        assert!(alive(&shell).contains(&(page, logins.clone())));
        assert_eq!(
            history(&mut shell, window).await,
            [PLAY_PAGE, WIKI, WORK_PAGE]
        );

        // Project goes, the last that had them: now they go.
        delete(&mut shell, project).await;
        assert_eq!(shell.engine.login_set_deletes, [(logins.clone(), true)]);
        assert_eq!(going(&shell).last(), Some(&format!("delete {logins}")));
        assert_eq!(shown(&shell, subscription), (home, String::new()));
        assert_eq!(history(&mut shell, window).await, [HOME_PAGE]);
    });
}

#[test]
fn every_window_lets_go_of_it() {
    run(async {
        let mut shell = fake();
        let (_, subscription, home, work, pages) = a_window_at_work(&mut shell).await;
        // A second window is shown Work too, is given a page there, and is
        // then shown the app's own Space again.
        let (second, _, second_subscription) = shell.open_window().await;
        switch(&mut shell, second, work).await;
        let second_tab = front(&shell, second_subscription).tab_id;
        shell.submit(second_tab, WORK_PAGE).await;
        let third_page = front(&shell, second_subscription).web_view_id;
        switch(&mut shell, second, home).await;
        assert_eq!(alive(&shell).len(), 4);

        delete(&mut shell, work).await;

        // The window that showed it shows another; the one that did not
        // shows what it showed; and the pages it had in either are closed.
        assert_eq!(shown(&shell, subscription), (home, String::new()));
        assert_eq!(shown(&shell, second_subscription), (home, String::new()));
        let mut closed: Vec<String> = going(&shell)
            .into_iter()
            .filter(|what| what.starts_with("destroy"))
            .collect();
        closed.sort();
        let mut expected = vec![
            format!("destroy {}", pages[0]),
            format!("destroy {}", pages[1]),
            format!("destroy {third_page}"),
        ];
        expected.sort();
        assert_eq!(closed, expected);
        assert_eq!(shell.engine.login_set_deletes.len(), 1);
        assert!(shell.engine.login_set_deletes[0].1, "after its last page");
        assert_eq!(alive(&shell).len(), 1, "Home's page, in the first window");
    });
}

#[test]
fn a_window_opened_after_the_space_the_last_one_showed_has_gone_opens_with_another() {
    run(async {
        let folder = tempfile::tempdir().unwrap();
        let mut shell = live(folder.path());
        let (window, _, home, work, _) = a_window_at_work(&mut shell).await;
        // The window is closed while it shows Work: the next would open
        // there. Work goes while there is no window.
        let closed = shell
            .request(request::Kind::CloseWindow(CloseWindow {
                window_id: window,
            }))
            .await;
        assert!(matches!(closed, response::Kind::Ack(_)), "{closed:?}");
        delete(&mut shell, work).await;

        let (_, _, subscription) = shell.open_window().await;
        assert_eq!(shown(&shell, subscription), (home, String::new()));
        assert_eq!(titles(&shell, subscription), ["Example Domain"]);
        assert_eq!(names(&mut shell).await, [""]);
    });
}

#[test]
fn what_is_kept_of_a_space_goes_with_it_and_its_number_is_never_another_spaces() {
    run(async {
        let mut shell = fake();
        let (window, subscription, home, work, _) = a_window_at_work(&mut shell).await;
        let told = shell.guard_switches_told();
        // A link rule for Work; Guard off for Work, and off for a site in
        // Work's logins.
        let added = shell
            .request(request::Kind::AddLinkRule(AddLinkRule {
                pattern: "example.org".to_owned(),
                how: LinkRuleHow::Contains.into(),
                space_id: work,
            }))
            .await;
        assert!(
            matches!(added, response::Kind::LinkRuleAdded(_)),
            "{added:?}"
        );
        for of in [
            set_guard::Of::SpaceId(work),
            set_guard::Of::TabId(front(&shell, subscription).tab_id),
        ] {
            let set = shell
                .request(request::Kind::SetGuard(SetGuard {
                    of: Some(of),
                    switch: GuardSwitch::Off.into(),
                }))
                .await;
            assert!(matches!(set, response::Kind::Ack(_)), "{set:?}");
        }
        {
            let told = told.borrow();
            let (switches, _) = told.last().unwrap();
            assert_eq!(switches.spaces.len(), 1);
            assert_eq!(switches.sites.len(), 1);
        }

        delete(&mut shell, work).await;

        // Whoever answers for Guard is told of neither switch any more.
        {
            let told = told.borrow();
            let (switches, _) = told.last().unwrap();
            assert!(switches.spaces.is_empty(), "{switches:?}");
            assert!(switches.sites.is_empty(), "{switches:?}");
            assert!(switches.web_views.len() == 1, "Home's page: {switches:?}");
        }
        // Its rule is no rule: an address it meant opens where the window is.
        let rules = shell
            .request(request::Kind::QueryLinkRules(QueryLinkRules {}))
            .await;
        let response::Kind::LinkRules(rules) = rules else {
            panic!("QueryLinkRules answers LinkRules, not {rules:?}");
        };
        assert_eq!(rules.rules, []);
        let opened = shell
            .request(request::Kind::OpenAddress(OpenAddress {
                window_id: window,
                url: PLAY_PAGE.to_owned(),
                draws_quick_window: false,
            }))
            .await;
        assert!(matches!(opened, response::Kind::TabOpened(_)), "{opened:?}");
        assert_eq!(shown(&shell, subscription), (home, String::new()));

        // The Space made next has a number no Space has had; and nothing of
        // the one that went is its.
        let next = make(&mut shell, "Next", 0).await;
        assert!(next > work, "{next} after {work}");
        switch(&mut shell, window, next).await;
        assert_eq!(titles(&shell, subscription), [""]);
        let told = told.borrow();
        let (switches, _) = told.last().unwrap();
        assert!(switches.spaces.is_empty(), "{switches:?}");
    });
}

#[test]
fn a_download_still_coming_in_logins_that_go_is_stopped_and_one_in_logins_that_stay_is_not() {
    run(async {
        // Logins that stay: another Space has them.
        let mut shell = fake();
        let (window, subscription, _, work, pages) = a_window_at_work(&mut shell).await;
        let project = make(&mut shell, "Project", work).await;
        shell.report(FakeEngine::download_chosen(
            pages[1],
            7,
            REPORT,
            "report.pdf",
        ));
        shell.settle().await;
        // And one a page of Work's asked for, which waits for the person to
        // say whether its site may download.
        shell.report(FakeEngine::download_requested(
            pages[0],
            9,
            REPORT,
            "asked.pdf",
            "application/pdf",
            1,
        ));
        shell.settle().await;
        assert_eq!(shell.engine.download_starts, [(7, "report.pdf".to_owned())]);

        delete(&mut shell, work).await;

        // The one that is coming comes still: it is its logins', which
        // stay. The one that waited in a tab that is gone has nobody to
        // ask, and the shell is told to drop it.
        assert_eq!(shell.engine.download_cancels, [9]);
        assert_eq!(shown(&shell, subscription).0, project - 2);
        switch(&mut shell, window, project).await;
        assert_eq!(shell.window(subscription).downloads_active, 1);
        let listed = shell
            .request(request::Kind::QueryDownloads(QueryDownloads {
                window_id: window,
                before_id: 0,
                limit: 0,
            }))
            .await;
        let response::Kind::DownloadsPage(page) = listed else {
            panic!("QueryDownloads answers DownloadsPage, not {listed:?}");
        };
        assert_eq!(page.downloads.len(), 1, "it is on its logins' list still");

        // Logins that go: the download is stopped, before its page is
        // closed and its store deleted.
        delete(&mut shell, project).await;
        assert_eq!(shell.engine.download_cancels, [9, 7]);
        let cancelled = shell
            .host_requests
            .iter()
            .rposition(|request| matches!(request, host_request::Kind::DownloadCancel(_)))
            .unwrap();
        let deleted = shell
            .host_requests
            .iter()
            .position(|request| matches!(request, host_request::Kind::LoginSetDelete(_)))
            .unwrap();
        assert!(cancelled < deleted);
        assert_eq!(shell.window(subscription).downloads_active, 0);
    });
}

#[test]
fn a_space_that_was_deleted_is_gone_after_a_quit_with_everything_of_its() {
    run(async {
        let folder = tempfile::tempdir().unwrap();
        let setting = {
            let mut shell = live(folder.path());
            let (_, subscription, home, work, _) = a_window_at_work(&mut shell).await;
            // Guard is off for Work, which the store keeps by a setting.
            let set = shell
                .request(request::Kind::SetGuard(SetGuard {
                    of: Some(set_guard::Of::SpaceId(work)),
                    switch: GuardSwitch::Off.into(),
                }))
                .await;
            assert!(matches!(set, response::Kind::Ack(_)), "{set:?}");
            delete(&mut shell, work).await;
            assert_eq!(shown(&shell, subscription), (home, String::new()));
            assert_eq!(shell.engine.login_set_deletes.len(), 1);
            format!("guard.space.{work}")
        };
        // What the store kept of the Space by a setting went with it.
        {
            let store = Store::open(&folder.path().join("webtiger.sqlite")).unwrap();
            assert_eq!(store.setting(&setting).unwrap(), None);
            assert_eq!(
                store.setting("guard.space.1").unwrap(),
                None,
                "Home said nothing"
            );
            assert_eq!(store.spaces().unwrap().len(), 1);
        }

        // The app starts with the Space the window was shown, and with
        // nothing of the one that went: no Space, no tab, no page loaded.
        let mut shell = live(folder.path());
        let (window, _, subscription) = shell.open_window().await;
        assert_eq!(names(&mut shell).await, [""]);
        assert_eq!(shown(&shell, subscription).1, "");
        assert_eq!(titles(&shell, subscription), ["Example Domain"]);
        assert!(
            loads(&shell).iter().all(|url| url == HOME_PAGE),
            "{:?}",
            loads(&shell)
        );
        let seen = history(&mut shell, window).await;
        assert!(seen.iter().all(|url| url == HOME_PAGE), "{seen:?}");
        // The engine's store was deleted when the Space was: nothing is
        // asked for again.
        assert_eq!(shell.engine.login_set_deletes, []);
    });
}

#[test]
fn nothing_of_a_space_that_went_is_left_in_the_stores_files_while_the_app_runs() {
    run(async {
        let folder = tempfile::tempdir().unwrap();
        let mut shell = live(folder.path());
        // Work, with two pages in the window that keeps the session: one
        // has left the front, and its state is kept. A second window is
        // shown Work too, and has a tab there that has left the front: its
        // state is kept, and the session names no tab of that window's.
        let (_, _, _, work, _) = a_window_at_work(&mut shell).await;
        let (second, _, second_subscription) = shell.open_window().await;
        switch(&mut shell, second, work).await;
        let tab = front(&shell, second_subscription).tab_id;
        shell.submit(tab, BESIDE).await;
        shell.open_tab(second, "").await;
        shell.settle().await;
        assert!(shell.engine.states_asked.len() >= 2, "states were kept");
        assert!(
            holds(folder.path(), "work.example.com"),
            "the store has Work's pages: visits, tabs, states"
        );

        delete(&mut shell, work).await;
        shell.settle().await;

        // Not at the next start: now. Its history, its tabs, and the pages
        // each tab had gone back through.
        assert!(
            !holds(folder.path(), "work.example.com"),
            "the store's files name no page of Work's"
        );
        assert!(holds(folder.path(), "example.com"), "Home's are there");
    });
}

#[test]
fn the_space_a_window_comes_to_show_has_its_tab_in_front_woken() {
    run(async {
        let folder = tempfile::tempdir().unwrap();
        {
            let mut shell = live(folder.path());
            a_window_at_work(&mut shell).await;
        }
        // The app starts where it was, at Work: Home's tab sleeps on.
        let mut shell = live(folder.path());
        let (_, _, subscription) = shell.open_window().await;
        let (work, name) = shown(&shell, subscription);
        assert_eq!(name, "Work");
        assert!(!loads(&shell).iter().any(|url| url == HOME_PAGE));

        delete(&mut shell, work).await;

        // The window shows Home, and Home's tab in front is loaded: no
        // window is left showing a tab that sleeps.
        assert_eq!(shown(&shell, subscription).1, "");
        assert_eq!(titles(&shell, subscription), ["Example Domain"]);
        assert!(
            loads(&shell).iter().any(|url| url == HOME_PAGE),
            "{:?}",
            loads(&shell)
        );
        assert_ne!(front(&shell, subscription).web_view_id, 0);
    });
}

#[test]
fn a_store_an_engine_would_not_delete_is_asked_for_again_at_each_start_until_it_has_gone() {
    run(async {
        let folder = tempfile::tempdir().unwrap();
        let logins = {
            let mut shell = live(folder.path());
            let (_, subscription, home, work, pages) = a_window_at_work(&mut shell).await;
            let logins = logins_of(&shell, pages[0]);
            shell.engine.keeps_login_sets = true;

            // The Space goes whatever the engine does with its store.
            delete(&mut shell, work).await;
            assert_eq!(names(&mut shell).await, [""]);
            assert_eq!(shown(&shell, subscription), (home, String::new()));
            assert_eq!(shell.engine.login_set_deletes, [(logins.clone(), false)]);
            logins
        };

        // The next start asks again, once, before any page is made; and
        // no page is made in those logins.
        {
            let mut shell = live(folder.path());
            shell.engine.keeps_login_sets = true;
            shell.open_window().await;
            assert_eq!(shell.engine.login_set_deletes, [(logins.clone(), false)]);
            let first = shell
                .host_requests
                .iter()
                .position(|request| {
                    matches!(
                        request,
                        host_request::Kind::LoginSetDelete(_)
                            | host_request::Kind::WebViewCreate(_)
                    )
                })
                .unwrap();
            assert!(
                matches!(
                    shell.host_requests[first],
                    host_request::Kind::LoginSetDelete(_)
                ),
                "before the window's page"
            );
            assert!(alive(&shell).iter().all(|(_, of)| *of != logins));
            // A second window in the same run asks nothing more.
            shell.open_window().await;
            assert_eq!(shell.engine.login_set_deletes.len(), 1);
        }

        // The start after, the engine deletes it: and it is asked for no more.
        {
            let mut shell = live(folder.path());
            shell.open_window().await;
            assert_eq!(shell.engine.login_set_deletes, [(logins.clone(), true)]);
        }
        let mut shell = live(folder.path());
        shell.open_window().await;
        assert_eq!(shell.engine.login_set_deletes, []);
        assert_eq!(names(&mut shell).await, [""]);
    });
}
