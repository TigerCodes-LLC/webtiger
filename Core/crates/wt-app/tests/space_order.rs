//! The Spaces in another order (091), through the contract, against the
//! scripted engine: a Space is moved a place at a time and stays at an end;
//! the order is the list's, the address field's and the one a deleting goes
//! by; it is kept; and nothing else changes.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test's helpers fail the test the way its assertions do"
)]

use std::path::Path;

use wt_proto::v1::{
    CreateSpace, DeleteSpace, MoveSpace, QuerySpaces, RowStep, SpaceSummary, SuggestAddresses,
    SwitchSpace, TabView, request, response,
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

/// The Spaces as the core lists them, in its order.
async fn listed(shell: &mut FakeShell) -> Vec<SpaceSummary> {
    match shell
        .request(request::Kind::QuerySpaces(QuerySpaces {}))
        .await
    {
        response::Kind::SpacesPage(page) => page.spaces,
        other => panic!("QuerySpaces answers SpacesPage, not {other:?}"),
    }
}

/// The names of the Spaces, in their order: "Home" for the one nobody named.
async fn names(shell: &mut FakeShell) -> Vec<String> {
    listed(shell)
        .await
        .into_iter()
        .map(|space| {
            if space.name.is_empty() {
                "Home".to_owned()
            } else {
                space.name
            }
        })
        .collect()
}

async fn ask_to_move(shell: &mut FakeShell, space: u64, by: i32) -> response::Kind {
    shell
        .request(request::Kind::MoveSpace(MoveSpace {
            space_id: space,
            by,
        }))
        .await
}

/// Moves a Space a place towards the list's start, which is to be done.
async fn up(shell: &mut FakeShell, space: u64) {
    let answer = ask_to_move(shell, space, RowStep::Back as i32).await;
    assert!(matches!(answer, response::Kind::Ack(_)), "{answer:?}");
}

/// Moves a Space a place towards the list's end, which is to be done.
async fn down(shell: &mut FakeShell, space: u64) {
    let answer = ask_to_move(shell, space, RowStep::Forward as i32).await;
    assert!(matches!(answer, response::Kind::Ack(_)), "{answer:?}");
}

#[test]
fn a_space_is_moved_a_place_at_a_time_and_stays_at_an_end() {
    run(async {
        let mut shell = fake();
        let (_, _, subscription) = shell.open_window().await;
        let home = shown(&shell, subscription).0;
        let work = make(&mut shell, "Work", 0).await;
        let play = make(&mut shell, "Play", 0).await;
        assert_eq!(names(&mut shell).await, ["Home", "Work", "Play"]);

        // A place towards the start, and another: it changes places with the
        // one before it each time.
        up(&mut shell, play).await;
        assert_eq!(names(&mut shell).await, ["Home", "Play", "Work"]);
        up(&mut shell, play).await;
        assert_eq!(names(&mut shell).await, ["Play", "Home", "Work"]);
        // The first has nowhere before it, and the last nowhere after: each
        // stays, and that is done.
        up(&mut shell, play).await;
        down(&mut shell, work).await;
        assert_eq!(names(&mut shell).await, ["Play", "Home", "Work"]);
        // Towards the end.
        down(&mut shell, play).await;
        assert_eq!(names(&mut shell).await, ["Home", "Play", "Work"]);
        down(&mut shell, home).await;
        down(&mut shell, home).await;
        assert_eq!(names(&mut shell).await, ["Play", "Work", "Home"]);
        // Their numbers are what they were.
        let ids: Vec<u64> = listed(&mut shell)
            .await
            .iter()
            .map(|space| space.space_id)
            .collect();
        assert_eq!(ids, [play, work, home]);
    });
}

#[test]
fn nothing_else_changes_and_nothing_is_asked_of_the_shell() {
    run(async {
        let mut shell = fake();
        let (window, tab, subscription) = shell.open_window().await;
        shell.submit(tab, HOME_PAGE).await;
        let home = shown(&shell, subscription).0;
        // Work shares nothing; Project has Work's logins.
        let work = make(&mut shell, "Work", 0).await;
        let project = make(&mut shell, "Project", work).await;
        switch(&mut shell, window, work).await;
        let first = front(&shell, subscription);
        shell.submit(first.tab_id, WORK_PAGE).await;
        shell.open_tab(window, WIKI).await;
        let before = shell.window(subscription);
        let requests = shell.host_requests.len();
        let snapshots = shell.snapshots(subscription).len();

        up(&mut shell, project).await;
        up(&mut shell, project).await;
        down(&mut shell, home).await;

        assert_eq!(names(&mut shell).await, ["Project", "Work", "Home"]);
        assert_eq!(
            shell.window(subscription),
            before,
            "the window is as it was"
        );
        assert_eq!(
            shell.host_requests.len(),
            requests,
            "nothing was asked of the shell"
        );
        assert_eq!(
            shell.snapshots(subscription).len(),
            snapshots,
            "no window was told anything"
        );
        // Which Spaces share logins is said as it was: Project and Work do,
        // and Home has its own.
        let said = listed(&mut shell).await;
        assert_eq!(said[0].logins, said[1].logins);
        assert_ne!(said[0].logins, said[2].logins);
    });
}

#[test]
fn the_order_is_kept_and_the_window_opens_on_the_space_it_showed() {
    run(async {
        let folder = tempfile::tempdir().unwrap();
        let play = {
            let mut shell = live(folder.path());
            let (window, tab, _) = shell.open_window().await;
            shell.submit(tab, HOME_PAGE).await;
            let work = make(&mut shell, "Work", 0).await;
            let play = make(&mut shell, "Play", 0).await;
            up(&mut shell, play).await;
            up(&mut shell, play).await;
            assert_eq!(names(&mut shell).await, ["Play", "Home", "Work"]);
            // The app is left showing Work, which is the last.
            switch(&mut shell, window, work).await;
            play
        };

        let mut shell = live(folder.path());
        let (_, _, subscription) = shell.open_window().await;
        assert_eq!(names(&mut shell).await, ["Play", "Home", "Work"]);
        assert_eq!(
            shown(&shell, subscription).1,
            "Work",
            "not the first: the one it showed"
        );
        // And it is moved on from where it was kept.
        down(&mut shell, play).await;
        assert_eq!(names(&mut shell).await, ["Home", "Play", "Work"]);
        drop(shell);
        let mut shell = live(folder.path());
        shell.open_window().await;
        assert_eq!(names(&mut shell).await, ["Home", "Play", "Work"]);
    });
}

#[test]
fn a_window_whose_space_is_deleted_is_shown_the_one_before_it_as_the_order_then_is() {
    run(async {
        let mut shell = fake();
        let (window, _, subscription) = shell.open_window().await;
        let work = make(&mut shell, "Work", 0).await;
        let play = make(&mut shell, "Play", 0).await;
        switch(&mut shell, window, play).await;
        // Play is put before Work: the one before it is the app's own now.
        up(&mut shell, play).await;
        assert_eq!(names(&mut shell).await, ["Home", "Play", "Work"]);

        delete(&mut shell, play).await;

        assert_eq!(names(&mut shell).await, ["Home", "Work"]);
        assert_ne!(shown(&shell, subscription).0, work);
        assert_eq!(shown(&shell, subscription).1, "");
        // The order that is left has no gap in it to stumble on: Work goes
        // before the app's own, and back.
        up(&mut shell, work).await;
        assert_eq!(names(&mut shell).await, ["Work", "Home"]);
        down(&mut shell, work).await;
        assert_eq!(names(&mut shell).await, ["Home", "Work"]);
    });
}

#[test]
fn the_spaces_offered_in_the_address_field_are_in_the_order_as_it_is() {
    run(async {
        let mut shell = fake();
        let (window, _, _) = shell.open_window().await;
        let work = make(&mut shell, "Work", 0).await;
        let workshop = make(&mut shell, "The Workshop", 0).await;
        let offered = |answer: response::Kind| match answer {
            response::Kind::AddressSuggestions(offered) => offered
                .suggestions
                .iter()
                .filter(|row| row.space_id != 0)
                .map(|row| row.space_id)
                .collect::<Vec<u64>>(),
            other => panic!("SuggestAddresses answers AddressSuggestions, not {other:?}"),
        };
        let ask = SuggestAddresses {
            window_id: window,
            text: "work".to_owned(),
            spaces: true,
            ..SuggestAddresses::default()
        };
        let before = shell
            .request(request::Kind::SuggestAddresses(ask.clone()))
            .await;
        assert_eq!(offered(before), [work, workshop]);

        up(&mut shell, workshop).await;

        let after = shell.request(request::Kind::SuggestAddresses(ask)).await;
        assert_eq!(offered(after), [workshop, work]);
    });
}

#[test]
fn what_cannot_be_moved_is_refused_and_nothing_moves() {
    run(async {
        let mut shell = fake();
        let (_, _, subscription) = shell.open_window().await;
        let home = shown(&shell, subscription).0;
        let work = make(&mut shell, "Work", 0).await;
        let (_, private_tab, _) = shell.open_private_window().await;
        shell.submit(private_tab, PLAY_PAGE).await;
        let back = RowStep::Back as i32;

        for (space, by, code) in [
            (4242, back, "space.unknown"),
            (0, back, "space.unknown"),
            // A private window's row is no Space, and has no place in the list.
            (1_u64 << 62, back, "space.unknown"),
            ((1_u64 << 62) + 1, back, "space.unknown"),
            // No way named, and one this core does not know.
            (work, RowStep::Unspecified as i32, "move.nowhere"),
            (work, 99, "move.nowhere"),
            // With neither a Space nor a way, the way is what is said.
            (4242, 99, "move.nowhere"),
        ] {
            let answer = ask_to_move(&mut shell, space, by).await;
            assert_eq!(error_code(answer), code, "{space} by {by}");
        }

        assert_eq!(names(&mut shell).await, ["Home", "Work"]);
        let ids: Vec<u64> = listed(&mut shell)
            .await
            .iter()
            .map(|space| space.space_id)
            .collect();
        assert_eq!(ids, [home, work]);
    });
}
