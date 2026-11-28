//! Whose navigation it is (072), through the contract, against the scripted
//! engine: a link of a page that the core loads in a tab of its own is asked
//! for as a page's load when it leads to another site than the page's,
//! whatever Guard says; and everything else the core loads is the person's
//! own.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test's helpers fail the test the way its assertions do"
)]

use wt_proto::v1::{
    GuardSwitch, OpenAddress, SetGuard, Undo, host_request, request, response, set_guard,
};
use wt_testkit::{FakeEngine, FakeShell, run};

const NEWS: &str = "https://news.example.com/story";
const NEWS_MORE: &str = "https://news.example.com/more";
const NEWS_OTHER_HOST: &str = "https://www.example.com/other";
const NEWS_IN_THE_CLEAR: &str = "http://news.example.com/old";
const BANK: &str = "https://bank.example.org/pay?to=someone";
const BANK_FOLLOWED: &str = "https://bank.example.org/pay?to=someone&utm_source=news";
const BANK_MORE: &str = "https://www.example.org/accounts";
const PICTURE: &str = "https://pictures.example.net/tiger.png";

fn web(shell: &mut FakeShell) {
    for (url, title) in [
        (NEWS, "News"),
        (NEWS_MORE, "More news"),
        (NEWS_OTHER_HOST, "Other news"),
        (NEWS_IN_THE_CLEAR, "Old news"),
        (BANK, "Bank"),
        (BANK_FOLLOWED, "Bank, followed"),
        (BANK_MORE, "Accounts"),
        (PICTURE, "tiger.png"),
    ] {
        shell.engine.page(url, title);
    }
}

/// What the core has asked web views to load, in order: the address, and
/// whether as a page's load.
fn loads(shell: &FakeShell) -> Vec<(String, bool)> {
    shell
        .host_requests
        .iter()
        .filter_map(|request| match request {
            host_request::Kind::WebViewLoad(load) => Some((load.url.clone(), load.as_a_page)),
            _ => None,
        })
        .collect()
}

/// The last load the core asked for.
fn last(shell: &FakeShell) -> (String, bool) {
    loads(shell).last().cloned().expect("a load was asked for")
}

/// How many loads were asked for as a page's.
fn as_a_page(shell: &FakeShell) -> usize {
    loads(shell).iter().filter(|(_, page)| *page).count()
}

/// Opens a link of the page in front in a new tab, as a person does.
async fn open_link(shell: &mut FakeShell, subscription: u64, url: &str, background: bool) {
    let web_view = shell.window(subscription).tab.unwrap().web_view_id;
    shell.report(FakeEngine::link_open_requested(
        web_view, url, background, true,
    ));
    shell.settle().await;
}

async fn set_guard(shell: &mut FakeShell, of: set_guard::Of, switch: GuardSwitch) {
    let answer = shell
        .request(request::Kind::SetGuard(SetGuard {
            of: Some(of),
            switch: switch.into(),
        }))
        .await;
    assert!(matches!(answer, response::Kind::Ack(_)), "{answer:?}");
}

#[test]
fn a_link_opened_in_a_tab_is_a_pages_load_when_it_leads_to_another_site() {
    run(async {
        let mut shell = FakeShell::fake();
        web(&mut shell);
        let (_, tab, subscription) = shell.open_window().await;
        shell.submit(tab, NEWS).await;
        assert_eq!(loads(&shell), [(NEWS.to_owned(), false)], "what was typed");

        // Behind: asked for as a page's, and its page comes all the same.
        open_link(&mut shell, subscription, BANK, true).await;
        assert_eq!(last(&shell), (BANK.to_owned(), true));
        let row = shell.window(subscription).tabs;
        assert_eq!(row.len(), 2);
        assert_eq!(row[1].title, "Bank");

        // In front: the same.
        open_link(&mut shell, subscription, BANK, false).await;
        assert_eq!(last(&shell), (BANK.to_owned(), true));
        assert_eq!(as_a_page(&shell), 2);
        assert_eq!(shell.window(subscription).tab.unwrap().title, "Bank");

        // A picture of another site's, opened in a tab of its own (022), is a link like
        // any other to the core.
        shell.activate_tab(tab).await;
        open_link(&mut shell, subscription, PICTURE, true).await;
        assert_eq!(last(&shell), (PICTURE.to_owned(), true));
    });
}

#[test]
fn within_the_site_a_link_is_loaded_as_the_persons_own() {
    run(async {
        let mut shell = FakeShell::fake();
        web(&mut shell);
        let (_, tab, subscription) = shell.open_window().await;
        shell.submit(tab, NEWS).await;

        // The page's own host, and another host of its site: a visit that begins at the
        // site itself, whoever loads it.
        open_link(&mut shell, subscription, NEWS_MORE, true).await;
        assert_eq!(last(&shell), (NEWS_MORE.to_owned(), false));
        open_link(&mut shell, subscription, NEWS_OTHER_HOST, true).await;
        assert_eq!(last(&shell), (NEWS_OTHER_HOST.to_owned(), false));
        assert_eq!(as_a_page(&shell), 0);

        // The site's page that came in the clear is not of the site its secure pages are
        // of, to an engine's rule for these cookies: a page's load.
        open_link(&mut shell, subscription, NEWS_IN_THE_CLEAR, true).await;
        assert_eq!(last(&shell), (NEWS_IN_THE_CLEAR.to_owned(), true));

        // It is the page that has the link that says: from the bank's page (itself opened
        // by a link), the bank's links are its own, and the news is another site.
        open_link(&mut shell, subscription, BANK, false).await;
        assert_eq!(last(&shell), (BANK.to_owned(), true));
        open_link(&mut shell, subscription, BANK_MORE, true).await;
        assert_eq!(last(&shell), (BANK_MORE.to_owned(), false));
        open_link(&mut shell, subscription, NEWS, true).await;
        assert_eq!(last(&shell), (NEWS.to_owned(), true));
    });
}

#[test]
fn it_is_a_pages_load_whatever_guard_says() {
    use GuardSwitch::{Off, On, Unspecified};
    run(async {
        let mut shell = FakeShell::fake();
        web(&mut shell);
        let (_, tab, subscription) = shell.open_window().await;
        shell.submit(tab, NEWS).await;
        let home = shell.window(subscription).space_id;

        // Guard on: the link is cleaned (068), and is a page's load.
        open_link(&mut shell, subscription, BANK_FOLLOWED, true).await;
        assert_eq!(last(&shell), (BANK.to_owned(), true));

        // Off everywhere, off for the Space, off for the page's site: nothing is cleaned,
        // and the load is a page's still. It is no protection of Guard's to turn off.
        set_guard(&mut shell, set_guard::Of::Everywhere(true), Off).await;
        open_link(&mut shell, subscription, BANK_FOLLOWED, true).await;
        assert_eq!(last(&shell), (BANK_FOLLOWED.to_owned(), true));
        set_guard(&mut shell, set_guard::Of::Everywhere(true), On).await;

        set_guard(&mut shell, set_guard::Of::SpaceId(home), Off).await;
        open_link(&mut shell, subscription, BANK_FOLLOWED, true).await;
        assert_eq!(last(&shell), (BANK_FOLLOWED.to_owned(), true));
        set_guard(&mut shell, set_guard::Of::SpaceId(home), Unspecified).await;

        set_guard(&mut shell, set_guard::Of::TabId(tab), Off).await;
        open_link(&mut shell, subscription, BANK_FOLLOWED, true).await;
        assert_eq!(last(&shell), (BANK_FOLLOWED.to_owned(), true));
        assert_eq!(as_a_page(&shell), 4);
        // And within the site, the person's own, as with Guard on.
        open_link(&mut shell, subscription, NEWS_MORE, true).await;
        assert_eq!(last(&shell), (NEWS_MORE.to_owned(), false));
    });
}

#[test]
fn what_is_the_persons_own_is_never_asked_for_as_a_pages() {
    run(async {
        let mut shell = FakeShell::fake();
        web(&mut shell);
        let (window, tab, subscription) = shell.open_window().await;
        shell.submit(tab, NEWS).await;

        // Typed, to another site than the page's.
        shell.submit(tab, BANK).await;
        assert_eq!(last(&shell), (BANK.to_owned(), false));
        shell.submit(tab, NEWS).await;

        // A link from another app: from outside the browser, and the person's own.
        let answer = shell
            .request(request::Kind::OpenAddress(OpenAddress {
                window_id: window,
                url: BANK.to_owned(),
            }))
            .await;
        assert!(matches!(answer, response::Kind::TabOpened(_)), "{answer:?}");
        assert_eq!(last(&shell), (BANK.to_owned(), false));

        // A new tab opened at an address.
        shell.open_tab(window, BANK_MORE).await;
        assert_eq!(last(&shell), (BANK_MORE.to_owned(), false));

        // Words of a page that a person searches for (023): the search is theirs, though
        // it is at another site than the page's.
        shell.activate_tab(tab).await;
        let asked = loads(&shell).len();
        let web_view = shell.window(subscription).tab.unwrap().web_view_id;
        shell.report(FakeEngine::search_requested(web_view, "tigers", true));
        shell.settle().await;
        assert_eq!(loads(&shell).len(), asked + 1, "the search was loaded");
        assert!(!last(&shell).1);
        assert_eq!(as_a_page(&shell), 0);
    });
}

#[test]
fn a_tab_a_link_opened_is_the_persons_own_from_then_on() {
    run(async {
        let mut shell = FakeShell::fake();
        web(&mut shell);
        let (window, tab, subscription) = shell.open_window().await;
        shell.submit(tab, NEWS).await;
        open_link(&mut shell, subscription, BANK, false).await;
        assert_eq!(last(&shell), (BANK.to_owned(), true));
        let opened = shell.window(subscription).tab.unwrap().tab_id;
        assert_ne!(opened, tab);

        // What is typed in it is typed.
        shell.submit(opened, NEWS_MORE).await;
        assert_eq!(last(&shell), (NEWS_MORE.to_owned(), false));

        // Closed and brought back, it is a tab that comes back: nothing more is asked
        // for as a page's, by a load or otherwise.
        shell.submit(opened, BANK).await;
        let before = shell.host_requests.len();
        shell.close_tab(opened).await;
        let answer = shell
            .request(request::Kind::Undo(Undo { window_id: window }))
            .await;
        assert!(!matches!(answer, response::Kind::Error(_)), "{answer:?}");
        let after = &shell.host_requests[before..];
        assert!(
            after.iter().any(|request| matches!(
                request,
                host_request::Kind::WebViewLoad(_) | host_request::Kind::WebViewRestore(_)
            )),
            "the tab came back to its page"
        );
        assert_eq!(as_a_page(&shell), 1, "only the link's own load");
        assert_eq!(shell.window(subscription).tab.unwrap().title, "Bank");
    });
}
