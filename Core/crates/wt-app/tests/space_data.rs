//! Clearing a Space's data (089), through the contract, against the
//! scripted engine: the shell is asked to clear the store of the Space's
//! logins and then to load again each page that is alive in them, in that
//! order; Spaces that share the logins are cleared with it; nothing of the
//! Space itself changes; and a store the shell could not clear is said not
//! to be cleared.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test's helpers fail the test the way its assertions do"
)]

use wt_proto::v1::{
    CreateSpace, ForgetSpaceData, NavigationCommand, QueryHistory, QuerySpaces, SwitchSpace,
    TabView, host_request, request, response,
};
use wt_testkit::{FakeShell, run};

const HOME_PAGE: &str = "https://example.com/";
const WORK_PAGE: &str = "https://work.example.com/";
const WIKI: &str = "https://work.example.com/wiki";
const PLAY_PAGE: &str = "https://example.org/";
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

fn error_code(answer: response::Kind) -> String {
    match answer {
        response::Kind::Error(error) => error.code,
        other => panic!("expected an error, got {other:?}"),
    }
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

async fn ask_to_clear(shell: &mut FakeShell, space: u64) -> response::Kind {
    shell
        .request(request::Kind::ForgetSpaceData(ForgetSpaceData {
            space_id: space,
        }))
        .await
}

/// Clears a Space's data, which is to be cleared.
async fn clear(shell: &mut FakeShell, space: u64) {
    let answer = ask_to_clear(shell, space).await;
    assert!(matches!(answer, response::Kind::Ack(_)), "{answer:?}");
}

/// What the shell was asked of stores to clear and of pages to load again,
/// in the order it was asked: "clear <login set>" and "reload <web view>".
fn asked(shell: &FakeShell) -> Vec<String> {
    shell
        .host_requests
        .iter()
        .filter_map(|request| match request {
            host_request::Kind::LoginSetClear(clear) => Some(format!(
                "clear {}",
                clear.login_set.clone().unwrap_or_default().id
            )),
            host_request::Kind::WebViewCommand(command)
                if command.command == NavigationCommand::Reload as i32 =>
            {
                Some(format!("reload {}", command.web_view_id))
            }
            _ => None,
        })
        .collect()
}

#[test]
fn a_spaces_data_is_cleared_and_then_its_pages_are_loaded_again() {
    run(async {
        let mut shell = fake();
        let (window, subscription, home, work, pages) = a_window_at_work(&mut shell).await;
        let logins = logins_of(&shell, pages[0]);
        let before = (
            spaces(&mut shell).await,
            titles(&shell, subscription),
            history(&mut shell, window).await,
        );

        clear(&mut shell, work).await;

        // The store of Work's logins, and then each of Work's pages again:
        // in that order. Home's page, in other logins, is left as it is.
        assert_eq!(
            asked(&shell),
            [
                format!("clear {logins}"),
                format!("reload {}", pages[0]),
                format!("reload {}", pages[1]),
            ]
        );
        assert_eq!(shell.engine.login_set_clears, [(logins.clone(), true)]);
        // Nothing of the Space has changed: it is there, the window shows
        // it with its tabs, its pages are alive, and where it has been is
        // still its history.
        assert_eq!(shown(&shell, subscription), (work, "Work".to_owned()));
        assert_eq!(
            (
                spaces(&mut shell).await,
                titles(&shell, subscription),
                history(&mut shell, window).await,
            ),
            before
        );
        assert_eq!(alive(&shell).len(), 3, "no page was closed");

        // The app's own Space, of which there may be no other, is cleared
        // the same way: its one page again.
        let home_logins = alive(&shell)
            .into_iter()
            .find(|(_, of)| *of != logins)
            .unwrap();
        clear(&mut shell, home).await;
        assert_eq!(
            asked(&shell)[3..],
            [
                format!("clear {}", home_logins.1),
                format!("reload {}", home_logins.0),
            ]
        );
    });
}

#[test]
fn spaces_that_share_its_logins_are_cleared_with_it() {
    run(async {
        let mut shell = fake();
        let (window, subscription, _, work, pages) = a_window_at_work(&mut shell).await;
        let logins = logins_of(&shell, pages[0]);
        // A second Space with Work's logins, with a page of its own; and a
        // second window, shown Work, with one more.
        let project = make(&mut shell, "Project", work).await;
        switch(&mut shell, window, project).await;
        let tab = front(&shell, subscription).tab_id;
        shell.submit(tab, PLAY_PAGE).await;
        let project_page = front(&shell, subscription).web_view_id;
        let (second, _, second_subscription) = shell.open_window().await;
        switch(&mut shell, second, work).await;
        let tab = front(&shell, second_subscription).tab_id;
        shell.submit(tab, BESIDE).await;
        let beside = front(&shell, second_subscription).web_view_id;

        // Asked of Project, which has no logins of its own.
        clear(&mut shell, project).await;

        // One store, cleared once; and every page that is alive in it, in
        // whichever Space and window, in the order they were made.
        assert_eq!(
            asked(&shell),
            [
                format!("clear {logins}"),
                format!("reload {}", pages[0]),
                format!("reload {}", pages[1]),
                format!("reload {project_page}"),
                format!("reload {beside}"),
            ]
        );
        assert_eq!(shown(&shell, subscription), (project, "Project".to_owned()));
        assert_eq!(shown(&shell, second_subscription).0, work);
    });
}

#[test]
fn a_tab_with_no_page_alive_is_left_as_it_is() {
    run(async {
        let mut shell = fake();
        let (window, tab, subscription) = shell.open_window().await;
        shell.submit(tab, HOME_PAGE).await;
        // Work, which the window is shown and then leaves: its one tab is
        // empty, and has no web view.
        let work = make(&mut shell, "Work", 0).await;
        switch(&mut shell, window, work).await;
        assert_eq!(front(&shell, subscription).web_view_id, 0);

        clear(&mut shell, work).await;

        // The store is cleared all the same: there is no page to load again.
        let said = asked(&shell);
        assert_eq!(said.len(), 1, "{said:?}");
        assert!(said[0].starts_with("clear "), "{said:?}");
        assert_eq!(shell.engine.login_set_clears.len(), 1);
        assert!(shell.engine.login_set_clears[0].1);
    });
}

#[test]
fn a_space_that_is_not_there_and_a_private_windows_row_are_refused_with_nothing_asked() {
    run(async {
        let mut shell = fake();
        let (_, tab, _) = shell.open_window().await;
        shell.submit(tab, HOME_PAGE).await;
        let (_, private_tab, private_subscription) = shell.open_private_window().await;
        shell.submit(private_tab, PLAY_PAGE).await;
        assert_eq!(
            shell.window(private_subscription).space_id,
            0,
            "a private window says no Space"
        );

        for nowhere in [0, 4242, u64::MAX] {
            let answer = ask_to_clear(&mut shell, nowhere).await;
            assert_eq!(error_code(answer), "space.unknown", "{nowhere}");
        }
        // Nor is a private window's row one, by the number the core keeps
        // it under: those are far above any Space's, and are no Space's.
        for row in (1_u64 << 62)..(1_u64 << 62) + 4 {
            let answer = ask_to_clear(&mut shell, row).await;
            assert_eq!(error_code(answer), "space.unknown", "{row}");
        }
        assert_eq!(asked(&shell), Vec::<String>::new());
        assert_eq!(shell.engine.login_set_clears, []);
    });
}

#[test]
fn a_store_the_shell_could_not_clear_is_said_not_to_be_cleared() {
    run(async {
        let mut shell = fake();
        let (_, subscription, _, work, pages) = a_window_at_work(&mut shell).await;
        let logins = logins_of(&shell, pages[0]);
        shell.engine.clears_no_login_set = true;

        let answer = ask_to_clear(&mut shell, work).await;

        // "Cleared" is not said. Its pages were asked for again with the
        // clearing, and a page loaded again has lost nothing.
        assert_eq!(error_code(answer), "space.data_kept");
        assert_eq!(shell.engine.login_set_clears, [(logins.clone(), false)]);
        assert_eq!(
            asked(&shell),
            [
                format!("clear {logins}"),
                format!("reload {}", pages[0]),
                format!("reload {}", pages[1]),
            ]
        );
        assert_eq!(shown(&shell, subscription), (work, "Work".to_owned()));

        // Asked again of an engine that clears: done.
        shell.engine.clears_no_login_set = false;
        clear(&mut shell, work).await;
        assert_eq!(shell.engine.login_set_clears.len(), 2);
        assert!(shell.engine.login_set_clears[1].1);
    });
}
