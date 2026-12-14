//! Sites in the system's search (113), through the contract, against the
//! scripted engine: a Site's key, given as it is kept or imported, kept with
//! it wherever it goes and across a quit, and never given twice; every Site
//! listed, of every kept window, those of a Space put away among them; and
//! a Site shown by its key, in its window, in front and awake.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test's helpers fail the test the way its assertions do"
)]

use std::path::Path;

use wt_app::{ImportFile, ImportNode, ImportSpace};
use wt_proto::v1::{
    ApplyImport, CreateSpace, DeleteSpace, MoveTabToSpace, MoveTabToWindow, OpenSite, QuerySites,
    ReadImport, SleepOthers, SwitchSpace, host_request, request, response,
};
use wt_testkit::{FakeShell, run};

fn page(name: &str) -> String {
    format!("https://{name}.example.com/")
}

const PAGES: [&str; 7] = ["mail", "board", "news", "wiki", "maps", "docs", "notes"];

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

fn fake() -> FakeShell {
    let mut shell = FakeShell::fake();
    web(&mut shell);
    shell
}

/// Every Site the core lists, each by its name, its Space and its key.
async fn sites(shell: &mut FakeShell) -> Vec<(String, u64, u64)> {
    match shell
        .request(request::Kind::QuerySites(QuerySites {}))
        .await
    {
        response::Kind::SitesPage(listed) => listed
            .sites
            .into_iter()
            .map(|site| (site.name, site.space_id, site.site_key))
            .collect(),
        other => panic!("QuerySites answers SitesPage, not {other:?}"),
    }
}

/// A Site as `sites` says one.
fn site(name: &str, space: u64, key: u64) -> (String, u64, u64) {
    (name.to_owned(), space, key)
}

/// Shows a Site by its key, and waits for all that follows.
async fn open_site(shell: &mut FakeShell, key: u64) -> response::Kind {
    let answer = shell
        .request(request::Kind::OpenSite(OpenSite { site_key: key }))
        .await;
    shell.settle().await;
    answer
}

/// The window an `OpenSite` named.
fn opened(answer: response::Kind) -> u64 {
    match answer {
        response::Kind::SiteOpened(opened) => opened.window_id,
        other => panic!("OpenSite answers SiteOpened, not {other:?}"),
    }
}

fn code(answer: response::Kind) -> String {
    match answer {
        response::Kind::Error(error) => error.code,
        other => panic!("expected an error, got {other:?}"),
    }
}

fn acked(answer: &response::Kind) {
    assert!(matches!(answer, response::Kind::Ack(_)), "{answer:?}");
}

async fn ask(shell: &mut FakeShell, kind: request::Kind) {
    let answer = shell.request(kind).await;
    acked(&answer);
    shell.settle().await;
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
    ask(
        shell,
        request::Kind::SwitchSpace(SwitchSpace {
            window_id: window,
            space_id: space,
        }),
    )
    .await;
}

/// The window's tab in front goes to the first page, and a tab is opened at
/// each of the others: their ids, in order.
async fn tabs(shell: &mut FakeShell, window: u64, subscription: u64, names: &[&str]) -> Vec<u64> {
    let first = shell.window(subscription).tab.unwrap().tab_id;
    shell.submit(first, &page(names[0])).await;
    let mut ids = vec![first];
    for name in &names[1..] {
        ids.push(shell.open_tab(window, &page(name)).await);
    }
    ids
}

/// The tab in front of the window: its title, its id, and whether it sleeps.
fn front(shell: &FakeShell, subscription: u64) -> (String, u64, bool) {
    let window = shell.window(subscription);
    let id = window.tab.as_ref().unwrap().tab_id;
    let tab = window.tabs.iter().find(|tab| tab.tab_id == id).unwrap();
    (tab.title.clone(), id, tab.asleep)
}

/// The addresses the shell was asked to load since `from`: by a load, or by
/// waking a tab from its kept state (051).
fn loads_since(shell: &FakeShell, from: usize) -> Vec<String> {
    shell.host_requests[from..]
        .iter()
        .filter_map(|request| match request {
            host_request::Kind::WebViewLoad(load) => Some(load.url.clone()),
            host_request::Kind::WebViewRestore(restore) => Some(restore.url.clone()),
            _ => None,
        })
        .collect()
}

#[test]
fn a_site_kept_has_a_key_that_it_keeps_wherever_it_goes_and_after_a_quit() {
    run(async {
        let folder = tempfile::tempdir().unwrap();
        let mut shell = live(folder.path());
        let (window, _, subscription) = shell.open_window().await;
        let home = shell.window(subscription).space_id;
        let ids = tabs(&mut shell, window, subscription, &["mail", "board", "news"]).await;
        assert_eq!(sites(&mut shell).await, [], "no tab is a Site yet");

        acked(&shell.keep_tab(ids[0]).await);
        acked(&shell.keep_tab(ids[1]).await);
        assert_eq!(
            sites(&mut shell).await,
            [site("mail", home, 1), site("board", home, 2)]
        );

        // Into a Group, asleep, and to another Space, it is the same Site.
        let response::Kind::GroupMade(group) = shell.make_group(window, "Reading").await else {
            panic!("a Group");
        };
        acked(&shell.move_to_group(ids[1], group.group_id).await);
        acked(&shell.close_tab(ids[0]).await);
        shell.settle().await;
        assert_eq!(
            sites(&mut shell).await,
            [site("mail", home, 1), site("board", home, 2)]
        );
        let work = make_space(&mut shell, "Work").await;
        ask(
            &mut shell,
            request::Kind::MoveTabToSpace(MoveTabToSpace {
                tab_id: ids[1],
                space_id: work,
            }),
        )
        .await;
        assert_eq!(
            sites(&mut shell).await,
            [site("mail", home, 1), site("board", work, 2)]
        );

        // To another window: the second window's Sites are listed after the
        // first's.
        let (second, _, _) = shell.open_window().await;
        ask(
            &mut shell,
            request::Kind::MoveTabToWindow(MoveTabToWindow {
                tab_id: ids[0],
                window_id: second,
                to: None,
            }),
        )
        .await;
        assert_eq!(
            sites(&mut shell).await,
            [site("board", work, 2), site("mail", home, 1)]
        );

        // After a quit, the same, in the same order: the first window's
        // Space put away among them, as no window shows it yet.
        drop(shell);
        let mut shell = live(folder.path());
        let (window, _, subscription) = shell.open_window().await;
        shell.open_window().await;
        shell.settle().await;
        assert_eq!(
            sites(&mut shell).await,
            [site("board", work, 2), site("mail", home, 1)]
        );
        // And a tab kept now has the next key.
        show(&mut shell, window, home).await;
        let news = shell.window(subscription).tab.unwrap().tab_id;
        shell.submit(news, &page("news")).await;
        acked(&shell.keep_tab(news).await);
        assert_eq!(
            sites(&mut shell).await,
            [
                site("news", home, 3),
                site("board", work, 2),
                site("mail", home, 1)
            ]
        );
    });
}

#[test]
fn a_site_let_go_is_listed_no_more_and_an_undo_gives_back_its_key() {
    run(async {
        let mut shell = fake();
        let (window, _, subscription) = shell.open_window().await;
        let home = shell.window(subscription).space_id;
        let ids = tabs(&mut shell, window, subscription, &["mail", "board", "news"]).await;
        acked(&shell.keep_tab(ids[0]).await);
        acked(&shell.keep_tab(ids[1]).await);

        acked(&shell.let_go_site(ids[0]).await);
        assert_eq!(sites(&mut shell).await, [site("board", home, 2)]);

        acked(&shell.undo_arrangement(window).await);
        assert_eq!(
            sites(&mut shell).await,
            [site("mail", home, 1), site("board", home, 2)]
        );
        // A tab kept since has a key no Site has had.
        acked(&shell.keep_tab(ids[2]).await);
        assert_eq!(
            sites(&mut shell).await,
            [
                site("mail", home, 1),
                site("board", home, 2),
                site("news", home, 3)
            ]
        );
    });
}

#[test]
fn no_key_is_given_twice_with_a_space_deleted_and_a_quit_between() {
    run(async {
        let folder = tempfile::tempdir().unwrap();
        let mut shell = live(folder.path());
        let (window, _, subscription) = shell.open_window().await;
        let home = shell.window(subscription).space_id;
        let work = make_space(&mut shell, "Work").await;
        show(&mut shell, window, work).await;
        let ids = tabs(&mut shell, window, subscription, &["mail", "board"]).await;
        acked(&shell.keep_tab(ids[0]).await);
        acked(&shell.keep_tab(ids[1]).await);
        show(&mut shell, window, home).await;
        ask(
            &mut shell,
            request::Kind::DeleteSpace(DeleteSpace { space_id: work }),
        )
        .await;
        assert_eq!(sites(&mut shell).await, [], "they went with their Space");

        drop(shell);
        let mut shell = live(folder.path());
        let (window, _, subscription) = shell.open_window().await;
        shell.settle().await;
        let ids = tabs(&mut shell, window, subscription, &["news"]).await;
        acked(&shell.keep_tab(ids[0]).await);
        assert_eq!(sites(&mut shell).await, [site("news", home, 3)]);
    });
}

/// A file of one Space, Work, with two Sites, Docs and Wiki, and a tab.
fn file() -> ImportFile {
    ImportFile {
        source: "arc".to_owned(),
        spaces: vec![ImportSpace {
            name: "Work".to_owned(),
            logins: "a".to_owned(),
            sites: vec![
                ImportNode::Site {
                    title: "Docs".to_owned(),
                    address: page("docs"),
                },
                ImportNode::Site {
                    title: "Wiki".to_owned(),
                    address: page("wiki"),
                },
            ],
            ..ImportSpace::default()
        }],
        ..ImportFile::default()
    }
}

/// Reads `file()` and makes its Space: the Space's number.
async fn import(shell: &mut FakeShell) -> u64 {
    let read = shell
        .request(request::Kind::ReadImport(ReadImport {
            part: b"FILE".to_vec(),
            last: true,
        }))
        .await;
    assert!(matches!(read, response::Kind::ImportRead(_)), "{read:?}");
    match shell
        .request(request::Kind::ApplyImport(ApplyImport {}))
        .await
    {
        response::Kind::ImportApplied(applied) => applied.space_ids[0],
        other => panic!("ApplyImport answers ImportApplied, not {other:?}"),
    }
}

#[test]
fn an_imported_files_sites_have_keys_after_those_there_were() {
    run(async {
        let folder = tempfile::tempdir().unwrap();
        let mut shell = live(folder.path());
        shell.reads_files(|_| Ok(file()));
        let (window, _, subscription) = shell.open_window().await;
        let home = shell.window(subscription).space_id;
        let ids = tabs(&mut shell, window, subscription, &["mail"]).await;
        acked(&shell.keep_tab(ids[0]).await);

        let work = import(&mut shell).await;

        let all = [
            site("mail", home, 1),
            site("Docs", work, 2),
            site("Wiki", work, 3),
        ];
        assert_eq!(sites(&mut shell).await, all);
        // After a quit, the same, and the next is one more.
        drop(shell);
        let mut shell = live(folder.path());
        let (window, _, subscription) = shell.open_window().await;
        shell.settle().await;
        assert_eq!(sites(&mut shell).await, all);
        show(&mut shell, window, home).await;
        let news = shell.open_tab(window, &page("news")).await;
        acked(&shell.keep_tab(news).await);
        let listed = sites(&mut shell).await;
        assert_eq!(listed.len(), 4, "{listed:?}");
        assert!(listed.contains(&site("news", home, 4)), "{listed:?}");
        assert!(all.iter().all(|one| listed.contains(one)), "{listed:?}");
        let _ = subscription;
    });
}

#[test]
fn where_nothing_is_kept_an_imported_site_is_listed_and_shown_by_the_first_window() {
    run(async {
        let mut shell = fake();
        shell.reads_files(|_| Ok(file()));
        let (window, _, subscription) = shell.open_window().await;
        let work = import(&mut shell).await;
        // No window has shown Work: its Sites are listed all the same.
        assert_eq!(
            sites(&mut shell).await,
            [site("Docs", work, 1), site("Wiki", work, 2)]
        );

        assert_eq!(opened(open_site(&mut shell, 2).await), window);

        assert_eq!(shell.window(subscription).space_id, work);
        let (title, _, asleep) = front(&shell, subscription);
        assert_eq!((title.as_str(), asleep), ("wiki", false));
    });
}

#[test]
fn every_kept_windows_sites_are_listed_and_none_of_a_private_window() {
    run(async {
        let folder = tempfile::tempdir().unwrap();
        let mut shell = live(folder.path());
        let (first, _, subscription) = shell.open_window().await;
        let home = shell.window(subscription).space_id;
        let ids = tabs(&mut shell, first, subscription, &["mail"]).await;
        acked(&shell.keep_tab(ids[0]).await);
        let work = make_space(&mut shell, "Work").await;
        show(&mut shell, first, work).await;
        let ids = tabs(&mut shell, first, subscription, &["board"]).await;
        acked(&shell.keep_tab(ids[0]).await);
        show(&mut shell, first, home).await;
        // A private window keeps nothing, and keeps no Site.
        let (_, private_tab, _) = shell.open_private_window().await;
        shell.submit(private_tab, &page("maps")).await;
        assert_eq!(code(shell.keep_tab(private_tab).await), "window.private");
        let (second, _, second_subscription) = shell.open_window().await;
        let ids = tabs(&mut shell, second, second_subscription, &["news"]).await;
        acked(&shell.keep_tab(ids[0]).await);

        let all = [
            site("mail", home, 1),
            site("board", work, 2),
            site("news", home, 3),
        ];
        assert_eq!(sites(&mut shell).await, all);

        // After a quit, with one window open and the other's kept window
        // waiting for one: every Site is listed still, but the waiting
        // window's cannot be shown, and nothing changes.
        drop(shell);
        let mut shell = live(folder.path());
        let (first, _, subscription) = shell.open_window().await;
        shell.settle().await;
        assert_eq!(sites(&mut shell).await, all);
        let before = shell.window(subscription);
        assert_eq!(code(open_site(&mut shell, 3).await), "site.unknown");
        assert_eq!(shell.window(subscription).space_id, before.space_id);
        assert_eq!(opened(open_site(&mut shell, 2).await), first);
    });
}

#[test]
fn a_site_opened_by_its_key_is_shown_in_its_window_in_front_and_awake() {
    run(async {
        let folder = tempfile::tempdir().unwrap();
        let mut shell = live(folder.path());
        let (window, _, subscription) = shell.open_window().await;
        let home = shell.window(subscription).space_id;
        let ids = tabs(&mut shell, window, subscription, &["mail", "board", "news"]).await;
        acked(&shell.keep_tab(ids[0]).await);
        acked(&shell.keep_tab(ids[1]).await);
        // Board is closed: a Site closed sleeps at its home.
        acked(&shell.close_tab(ids[1]).await);
        let work = make_space(&mut shell, "Work").await;
        show(&mut shell, window, work).await;
        let wiki = tabs(&mut shell, window, subscription, &["wiki", "maps"]).await;
        acked(&shell.keep_tab(wiki[0]).await);

        // Of another Space of its window: the window shows that Space, and
        // the Site comes in front, woken at its home.
        let asked = shell.host_requests.len();
        assert_eq!(opened(open_site(&mut shell, 2).await), window);
        assert_eq!(shell.window(subscription).space_id, home);
        let (title, _, asleep) = front(&shell, subscription);
        assert_eq!((title.as_str(), asleep), ("board", false));
        assert_eq!(loads_since(&shell, asked), [page("board")]);

        // Of a Space put away (061): Work, which no window shows, with
        // nothing of it alive. Its row is made again from what was kept,
        // with the Site in front.
        let wiki_before = wiki[0];
        ask(
            &mut shell,
            request::Kind::SleepOthers(SleepOthers { window_id: window }),
        )
        .await;
        let asked = shell.host_requests.len();
        assert_eq!(opened(open_site(&mut shell, 3).await), window);
        assert_eq!(shell.window(subscription).space_id, work);
        let (title, id, asleep) = front(&shell, subscription);
        assert_eq!((title.as_str(), asleep), ("wiki", false));
        assert_ne!(id, wiki_before, "its row was put away, and made again");
        assert_eq!(loads_since(&shell, asked), [page("wiki")]);

        // Of another window: that window is named, and shows it.
        let (second, _, second_subscription) = shell.open_window().await;
        let ids = tabs(&mut shell, second, second_subscription, &["notes"]).await;
        acked(&shell.keep_tab(ids[0]).await);
        assert_eq!(opened(open_site(&mut shell, 4).await), second);
        assert_eq!(front(&shell, second_subscription).0, "notes");
        // A Site already in front is shown as it is.
        assert_eq!(opened(open_site(&mut shell, 3).await), window);
        assert_eq!(front(&shell, subscription).0, "wiki");

        // A key no Site has, and nought, change nothing.
        let before = shell.window(subscription);
        assert_eq!(code(open_site(&mut shell, 99).await), "site.unknown");
        assert_eq!(code(open_site(&mut shell, 0).await), "site.unknown");
        let after = shell.window(subscription);
        assert_eq!(after.space_id, before.space_id);
        assert_eq!(
            after.tab.map(|tab| tab.tab_id),
            before.tab.map(|tab| tab.tab_id)
        );
        // A Site let go is no Site to show.
        acked(&shell.let_go_site(ids[0]).await);
        assert_eq!(code(open_site(&mut shell, 4).await), "site.unknown");
    });
}

#[test]
fn where_nothing_is_kept_a_site_is_listed_and_shown_from_the_windows_rows() {
    run(async {
        let mut shell = fake();
        let (window, _, subscription) = shell.open_window().await;
        let home = shell.window(subscription).space_id;
        let ids = tabs(&mut shell, window, subscription, &["mail", "board"]).await;
        acked(&shell.keep_tab(ids[0]).await);
        let work = make_space(&mut shell, "Work").await;
        show(&mut shell, window, work).await;

        assert_eq!(sites(&mut shell).await, [site("mail", home, 1)]);
        assert_eq!(opened(open_site(&mut shell, 1).await), window);
        assert_eq!(shell.window(subscription).space_id, home);
        assert_eq!(front(&shell, subscription).0, "mail");
    });
}
