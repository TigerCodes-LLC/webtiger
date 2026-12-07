//! Whose navigation it is (072), through the contract, against the scripted
//! engine: a link of a page that the core loads in a tab of its own is asked
//! for as a page's load when it leads to another site than its document's,
//! whatever Guard says; and everything else the core loads is the person's
//! own. Whose document a link is in is the shell's to say (073): the core
//! holds the link against that and not against the page, takes a link in a
//! frame for another site's whatever the frame, and one whose document it
//! was not told of likewise.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test's helpers fail the test the way its assertions do"
)]

use wt_core::Address;
use wt_proto::v1::{
    GuardSwitch, OpenAddress, SetGuard, Undo, host_request, request, response, set_guard,
};
use wt_testkit::{FakeEngine, FakeShell, run};

const NEWS: &str = "https://news.example.com/story";
const NEWS_MORE: &str = "https://news.example.com/more";
const NEWS_OTHER_HOST: &str = "https://www.example.com/other";
const NEWS_IN_THE_CLEAR: &str = "http://news.example.com/old";
/// The same, as it is loaded: its secure address is tried first (075).
const NEWS_OLD_SECURELY: &str = "https://news.example.com/old";
/// A page in the clear whose address is loaded as it is written: its port is.
const SHOP_IN_THE_CLEAR: &str = "http://shop.example.net:8080/list";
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

/// An address's origin, as a shell says whose document a link is in.
fn origin(url: &str) -> String {
    Address::web(url)
        .and_then(|address| address.origin())
        .expect("an address of the web")
}

/// Opens a link of the page in front in a new tab, as a person does, from a
/// shell that says what it knows: the link is in the page's own document.
async fn open_link(shell: &mut FakeShell, subscription: u64, url: &str, background: bool) {
    let front = shell.window(subscription).tab.unwrap();
    let from = origin(&front.address.expect("a page in front").url);
    shell.report(FakeEngine::link_open_requested_in(
        front.web_view_id,
        url,
        background,
        &from,
        false,
    ));
    shell.settle().await;
}

/// Opens a link of the page in front in a new tab, behind, with what the
/// shell says of the link's document: its origin, and whether it is a frame's.
async fn open_link_in(
    shell: &mut FakeShell,
    subscription: u64,
    url: &str,
    from: &str,
    framed: bool,
) {
    let web_view = shell.window(subscription).tab.unwrap().web_view_id;
    shell.report(FakeEngine::link_open_requested_in(
        web_view, url, true, from, framed,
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
        // of, to an engine's rule for these cookies: a page's load. (Its secure address
        // is tried first, 075, and is loaded as the link was to be.)
        open_link(&mut shell, subscription, NEWS_IN_THE_CLEAR, true).await;
        assert_eq!(last(&shell), (NEWS_OLD_SECURELY.to_owned(), true));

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
                draws_quick_window: false,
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

#[test]
fn a_link_is_held_against_the_document_that_has_it_and_not_against_the_page() {
    run(async {
        let mut shell = FakeShell::fake();
        web(&mut shell);
        let (_, tab, subscription) = shell.open_window().await;
        shell.submit(tab, NEWS).await;

        // The page the core has for the tab is the news. The shell says the link was in
        // a document of the bank's (the page has gone elsewhere since, or the core has
        // not heard yet): the bank's own link is the bank's, and the person's own load.
        open_link_in(&mut shell, subscription, BANK, &origin(BANK), false).await;
        assert_eq!(last(&shell), (BANK.to_owned(), false));
        // And a link to the news, from that document, is another site's: a page's load,
        // though the tab's page is the news.
        open_link_in(&mut shell, subscription, NEWS_MORE, &origin(BANK), false).await;
        assert_eq!(last(&shell), (NEWS_MORE.to_owned(), true));

        // By site and not by host or port; and by scheme.
        open_link_in(
            &mut shell,
            subscription,
            NEWS_MORE,
            "https://www.example.com:8443",
            false,
        )
        .await;
        assert_eq!(last(&shell), (NEWS_MORE.to_owned(), false));
        open_link_in(
            &mut shell,
            subscription,
            NEWS_MORE,
            "http://news.example.com",
            false,
        )
        .await;
        assert_eq!(last(&shell), (NEWS_MORE.to_owned(), true));
        // In the clear, a document's link to its own site is its own, and the person's
        // own load.
        open_link_in(
            &mut shell,
            subscription,
            SHOP_IN_THE_CLEAR,
            "http://shop.example.net:8080",
            false,
        )
        .await;
        assert_eq!(last(&shell), (SHOP_IN_THE_CLEAR.to_owned(), false));
        assert_eq!(as_a_page(&shell), 2);
        // Unless its secure address is tried first (075): that is of another scheme
        // than the document's, and a page's load.
        open_link_in(
            &mut shell,
            subscription,
            NEWS_IN_THE_CLEAR,
            "http://news.example.com",
            false,
        )
        .await;
        assert_eq!(last(&shell), (NEWS_OLD_SECURELY.to_owned(), true));
    });
}

#[test]
fn a_link_in_a_frame_is_a_pages_load_whatever_the_frame() {
    run(async {
        let mut shell = FakeShell::fake();
        web(&mut shell);
        let (_, tab, subscription) = shell.open_window().await;
        shell.submit(tab, NEWS).await;

        // Another site's frame in the page, whose link leads back to the page's own
        // site: clicked, it goes without the cookie the site keeps for itself.
        open_link_in(&mut shell, subscription, NEWS_MORE, &origin(BANK), true).await;
        assert_eq!(last(&shell), (NEWS_MORE.to_owned(), true));
        // A frame of the link's own site in another site's page: the engines do not ask
        // alike about such a click, and the core takes the side that carries less.
        open_link_in(&mut shell, subscription, BANK_MORE, &origin(BANK), true).await;
        assert_eq!(last(&shell), (BANK_MORE.to_owned(), true));
        // A frame of the page's own site, in it: the shell is not told what a frame is
        // in, so a frame's link is a page's whatever the frame.
        open_link_in(&mut shell, subscription, NEWS_MORE, &origin(NEWS), true).await;
        assert_eq!(last(&shell), (NEWS_MORE.to_owned(), true));
        // And to another site than the frame's, as any link there.
        open_link_in(&mut shell, subscription, BANK, &origin(NEWS), true).await;
        assert_eq!(last(&shell), (BANK.to_owned(), true));
        assert_eq!(as_a_page(&shell), 4);

        // The tabs open all the same, with their pages.
        let row = shell.window(subscription).tabs;
        assert_eq!(row.len(), 5);
        assert_eq!(row[1].title, "More news");
    });
}

#[test]
fn a_link_whose_document_is_not_known_is_a_pages_load_wherever_it_leads() {
    run(async {
        let mut shell = FakeShell::fake();
        web(&mut shell);
        let (_, tab, subscription) = shell.open_window().await;
        shell.submit(tab, NEWS).await;
        let web_view = shell.window(subscription).tab.unwrap().web_view_id;

        // A shell that says nothing of the document (one that does not know the field,
        // or could not tell): within the page's own site too, a page's load. The core
        // does not fall back on the page it has.
        shell.report(FakeEngine::link_open_requested(
            web_view, NEWS_MORE, true, true,
        ));
        shell.settle().await;
        assert_eq!(last(&shell), (NEWS_MORE.to_owned(), true));
        shell.report(FakeEngine::link_open_requested(web_view, BANK, true, true));
        shell.settle().await;
        assert_eq!(last(&shell), (BANK.to_owned(), true));

        // What is no origin of the web is nobody's: a document of no origin, one that
        // is no page of the web, words.
        let mut asked = 2;
        for from in [
            "",
            "null",
            "about:blank",
            "file:///",
            "javascript:void(0)",
            "news.example.com",
            "://",
            "the news",
        ] {
            open_link_in(&mut shell, subscription, NEWS_MORE, from, false).await;
            asked += 1;
            assert_eq!(last(&shell), (NEWS_MORE.to_owned(), true), "{from}");
            assert_eq!(
                loads(&shell).len(),
                asked + 1,
                "{from}: the tab's page is asked for all the same"
            );
        }
        assert_eq!(as_a_page(&shell), asked);
    });
}
