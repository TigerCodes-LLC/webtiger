//! HTTPS first for a page's own navigations (077), through the contract,
//! against the scripted engine: a navigation in the clear that the shell
//! refused on the core's word is loaded at its secure address, as a page's
//! load; where that cannot be had the tab offers the address in the clear;
//! a secure address that sends the tab back to the clear is offered and not
//! followed; and whoever answers the fast path is told the hosts gone on to
//! before anything is loaded there.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test's helpers fail the test the way its assertions do"
)]

use wt_core::WebViewId;
use wt_proto::v1::{LoadState, TabView, host_request, request};
use wt_testkit::{FakeEngine, FakeShell, run};

/// A site with a secure address: an address of it in the clear, and that
/// address securely.
const NEWS_PLAIN: &str = "http://news.example.com/story";
const NEWS: &str = "https://news.example.com/story";
const NEWS_OTHER_PLAIN: &str = "http://news.example.com/other";
const NEWS_OTHER: &str = "https://news.example.com/other";
/// A site that is only in the clear.
const OLD: &str = "http://old.example.net/";
const OLD_SECURELY: &str = "https://old.example.net/";
const OLD_PAGE: &str = "http://old.example.net/page";
/// Another, and a page that is secure, where a tab starts.
const SHOP: &str = "http://shop.example.org/";
const SHOP_SECURELY: &str = "https://shop.example.org/";
const SAFE: &str = "https://example.com/";

fn shell() -> FakeShell {
    let mut shell = FakeShell::fake();
    shell.engine.page(NEWS, "News");
    shell.engine.page(NEWS_OTHER, "More news");
    shell.engine.page(OLD, "Old");
    shell.engine.page(OLD_PAGE, "An old page");
    shell.engine.page(SHOP_SECURELY, "Shop");
    shell.engine.page(SAFE, "Safe");
    shell
}

/// A window whose tab is at the secure page: the tab, its web view, and the
/// window's subscription.
async fn at_the_safe_page(shell: &mut FakeShell) -> (u64, u64, u64) {
    let (_, tab, subscription) = shell.open_window().await;
    shell.submit(tab, SAFE).await;
    let web_view = front(shell, subscription).web_view_id;
    (tab, web_view, subscription)
}

fn front(shell: &FakeShell, subscription: u64) -> TabView {
    shell.window(subscription).tab.expect("a window has a tab")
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

fn last(shell: &FakeShell) -> (String, bool) {
    loads(shell).last().cloned().expect("a load was asked for")
}

/// What a tab that offers the address in the clear says: that it failed,
/// why, and the host it would go on to.
fn offer(view: &TabView) -> (LoadState, &str, &str) {
    (
        view.load_state(),
        view.error_code.as_str(),
        view.plain_fallback_host.as_str(),
    )
}

/// The shell says it refused a page's navigation to an address in the clear,
/// on the core's word.
async fn refused(shell: &mut FakeShell, web_view: u64, url: &str, pressed: bool) {
    shell.report(FakeEngine::secure_first_requested(web_view, url, pressed));
    shell.settle().await;
}

#[test]
fn a_pages_navigation_in_the_clear_is_loaded_at_its_secure_address_as_a_pages_load() {
    run(async {
        for pressed in [true, false] {
            let mut shell = shell();
            let (_, web_view, subscription) = at_the_safe_page(&mut shell).await;

            // While it is on its way the field says the page that is there: nobody
            // typed this address.
            shell.hold_host = true;
            refused(&mut shell, web_view, NEWS_PLAIN, pressed).await;
            assert_eq!(last(&shell), (NEWS.to_owned(), true), "{pressed}");
            let view = front(&shell, subscription);
            assert_eq!(view.load_state(), LoadState::Loading);
            assert_eq!(view.address.unwrap().url, SAFE);

            shell.release_host();
            shell.settle().await;
            let view = front(&shell, subscription);
            assert_eq!(view.load_state(), LoadState::Idle);
            assert_eq!(view.address.unwrap().url, NEWS);
            assert_eq!(view.title, "News");
            // The secure address was asked for, once, and nothing in the clear.
            assert_eq!(
                loads(&shell),
                [(SAFE.to_owned(), false), (NEWS.to_owned(), true)]
            );
        }
    });
}

#[test]
fn where_the_secure_address_cannot_be_had_the_tab_offers_and_going_on_is_a_pages_load() {
    run(async {
        let mut shell = shell();
        shell.engine.fail(OLD_SECURELY, "net.connect");
        let (tab, web_view, subscription) = at_the_safe_page(&mut shell).await;

        refused(&mut shell, web_view, OLD, true).await;
        assert_eq!(last(&shell), (OLD_SECURELY.to_owned(), true));
        let view = front(&shell, subscription);
        assert_eq!(
            offer(&view),
            (
                LoadState::Failed,
                "net.https_unavailable",
                "old.example.net"
            )
        );
        assert!(!view.certificate_passable);

        // Gone on: the address in the clear, as the page's load it was.
        let answer = shell.go_on_in_the_clear(tab).await;
        assert!(
            matches!(answer, wt_proto::v1::response::Kind::Ack(_)),
            "{answer:?}"
        );
        assert_eq!(last(&shell), (OLD.to_owned(), true));
        let view = front(&shell, subscription);
        assert_eq!(view.load_state(), LoadState::Idle);
        assert_eq!(view.address.unwrap().url, OLD);

        // The host is gone on to: should the shell say it refused a navigation there
        // all the same, the address is loaded as it is written, and as a page's load.
        refused(&mut shell, web_view, OLD_PAGE, true).await;
        assert_eq!(last(&shell), (OLD_PAGE.to_owned(), true));
        assert_eq!(front(&shell, subscription).address.unwrap().url, OLD_PAGE);
    });
}

#[test]
fn what_the_engine_says_of_the_refused_navigations_end_is_not_the_end_of_the_load_in_its_place() {
    run(async {
        // An engine in the middle of a load that a server sent on to the clear ends
        // that load when the shell refuses where it was sent, and says so, at the
        // address in the clear. The core has asked for the secure address by then.
        let mut shell = shell();
        shell.engine.fail(OLD_SECURELY, "net.connect");
        let (_, web_view, subscription) = at_the_safe_page(&mut shell).await;
        shell.hold_host = true;
        shell.report(FakeEngine::secure_first_requested(web_view, OLD, false));
        shell.report(FakeEngine::navigation_failed(
            web_view,
            "net.cancelled",
            OLD,
        ));
        shell.settle().await;
        assert_eq!(front(&shell, subscription).load_state(), LoadState::Loading);

        // And the offer is there when the secure address cannot be had.
        shell.release_host();
        shell.settle().await;
        assert_eq!(
            offer(&front(&shell, subscription)),
            (
                LoadState::Failed,
                "net.https_unavailable",
                "old.example.net"
            )
        );

        // Said as a refusal, in the words an adapter has for any (the System WebView's
        // does): the same.
        let mut shell = self::shell();
        let (_, web_view, subscription) = at_the_safe_page(&mut shell).await;
        shell.hold_host = true;
        shell.report(FakeEngine::secure_first_requested(
            web_view, NEWS_PLAIN, true,
        ));
        shell.report(FakeEngine::navigation_refused(web_view, NEWS_PLAIN));
        shell.settle().await;
        assert_eq!(front(&shell, subscription).load_state(), LoadState::Loading);
        shell.release_host();
        shell.settle().await;
        let view = front(&shell, subscription);
        assert_eq!(view.load_state(), LoadState::Idle);
        assert_eq!(view.address.unwrap().url, NEWS);

        // Once: a load that then ends, stopped, at that address, is a load's own end.
        // (Here: the person goes on in the clear, and stops it.)
        let mut shell = self::shell();
        shell.engine.fail(OLD_SECURELY, "net.connect");
        let (tab, web_view, subscription) = at_the_safe_page(&mut shell).await;
        shell.report(FakeEngine::secure_first_requested(web_view, OLD, true));
        shell.report(FakeEngine::navigation_failed(
            web_view,
            "net.cancelled",
            OLD,
        ));
        shell.settle().await;
        assert_eq!(
            front(&shell, subscription).error_code,
            "net.https_unavailable"
        );
        shell.hold_host = true;
        shell.send(request::Kind::LoadInTheClear(
            wt_proto::v1::LoadInTheClear { tab_id: tab },
        ));
        shell.report(FakeEngine::navigation_started(web_view, OLD));
        shell.report(FakeEngine::navigation_failed(
            web_view,
            "net.cancelled",
            OLD,
        ));
        shell.settle().await;
        let view = front(&shell, subscription);
        assert_eq!(
            view.load_state(),
            LoadState::Idle,
            "stopped, and not on its way for ever"
        );
    });
}

#[test]
fn a_secure_address_that_sends_the_tab_back_to_the_clear_is_offered_and_not_followed() {
    run(async {
        // The tab is sent to an address in the clear, and its secure address is on its
        // way in its place. The site answers securely, and sends the load back to the
        // clear, where the shell refuses it on the core's word. Tried securely again it
        // would come back again: the tab offers the address in the clear, and nothing
        // is loaded.
        let mut shell = shell();
        let (tab, web_view, subscription) = at_the_safe_page(&mut shell).await;
        shell.hold_host = true;
        shell.send(request::Kind::SubmitAddress(wt_proto::v1::SubmitAddress {
            tab_id: tab,
            text: OLD.to_owned(),
        }));
        shell.settle().await;
        let asked = loads(&shell).len();
        // The secure load is under way, as the engine says before a server can send
        // it anywhere.
        shell.report(FakeEngine::navigation_started(web_view, OLD_SECURELY));
        shell.report(FakeEngine::secure_first_requested(
            web_view, OLD_PAGE, false,
        ));
        shell.settle().await;
        assert_eq!(loads(&shell).len(), asked, "nothing more is asked for");
        let view = front(&shell, subscription);
        assert_eq!(
            offer(&view),
            (
                LoadState::Failed,
                "net.https_unavailable",
                "old.example.net"
            )
        );
        // What the engine then says of the load that ended there changes nothing.
        shell.report(FakeEngine::navigation_failed(
            web_view,
            "net.cancelled",
            OLD_PAGE,
        ));
        shell.settle().await;
        assert_eq!(
            offer(&front(&shell, subscription)),
            (
                LoadState::Failed,
                "net.https_unavailable",
                "old.example.net"
            )
        );

        // Sent on to the clear at another host: that host is tried securely first, as
        // any navigation to it.
        let mut shell = self::shell();
        let (tab, web_view, subscription) = at_the_safe_page(&mut shell).await;
        shell.hold_host = true;
        shell.send(request::Kind::SubmitAddress(wt_proto::v1::SubmitAddress {
            tab_id: tab,
            text: OLD.to_owned(),
        }));
        shell.report(FakeEngine::secure_first_requested(web_view, SHOP, false));
        shell.settle().await;
        assert_eq!(last(&shell), (SHOP_SECURELY.to_owned(), true));
        assert_eq!(front(&shell, subscription).load_state(), LoadState::Loading);
    });
}

#[test]
fn a_page_that_came_securely_and_sends_the_tab_back_by_itself_is_the_site_saying_it_has_none() {
    run(async {
        // The page came of a secure address tried in place of one in the clear.
        let mut shell = shell();
        let (tab, web_view, subscription) = at_the_safe_page(&mut shell).await;
        shell.submit(tab, NEWS_PLAIN).await;
        assert_eq!(front(&shell, subscription).address.unwrap().url, NEWS);
        let asked = loads(&shell).len();

        // Its script sends the tab to the clear at the same host, nobody pressing
        // anything: offered, at where it was sent, and nothing loaded.
        refused(&mut shell, web_view, NEWS_OTHER_PLAIN, false).await;
        assert_eq!(loads(&shell).len(), asked);
        assert_eq!(
            offer(&front(&shell, subscription)),
            (
                LoadState::Failed,
                "net.https_unavailable",
                "news.example.com"
            )
        );
        // Gone on, it is that address in the clear.
        shell
            .engine
            .page(NEWS_OTHER_PLAIN, "More news, in the clear");
        shell.go_on_in_the_clear(tab).await;
        assert_eq!(last(&shell), (NEWS_OTHER_PLAIN.to_owned(), true));

        // A person who presses a link there to the clear is another matter: it is
        // tried securely, as any link.
        let mut shell = self::shell();
        let (tab, web_view, subscription) = at_the_safe_page(&mut shell).await;
        shell.submit(tab, NEWS_PLAIN).await;
        refused(&mut shell, web_view, NEWS_OTHER_PLAIN, true).await;
        assert_eq!(last(&shell), (NEWS_OTHER.to_owned(), true));
        assert_eq!(front(&shell, subscription).address.unwrap().url, NEWS_OTHER);
        // That page, too, came of a secure address tried in place of one in the clear:
        // sent back by itself from there, the tab offers.
        refused(&mut shell, web_view, NEWS_PLAIN, false).await;
        assert_eq!(
            front(&shell, subscription).error_code,
            "net.https_unavailable"
        );

        // Once another page has come, what was held of the first is gone: the same
        // navigation, by itself, is tried securely.
        let mut shell = self::shell();
        let (tab, web_view, subscription) = at_the_safe_page(&mut shell).await;
        shell.submit(tab, NEWS_PLAIN).await;
        shell.submit(tab, SAFE).await;
        refused(&mut shell, web_view, NEWS_OTHER_PLAIN, false).await;
        assert_eq!(last(&shell), (NEWS_OTHER.to_owned(), true));
        assert_eq!(front(&shell, subscription).load_state(), LoadState::Idle);

        // And to another host than the one the page came from, by itself: tried
        // securely.
        let mut shell = self::shell();
        let (tab, web_view, _) = at_the_safe_page(&mut shell).await;
        shell.submit(tab, NEWS_PLAIN).await;
        refused(&mut shell, web_view, SHOP, false).await;
        assert_eq!(last(&shell), (SHOP_SECURELY.to_owned(), true));
    });
}

#[test]
fn a_window_a_page_opened_on_an_address_in_the_clear_is_kept_and_loads_securely() {
    run(async {
        // The window's only navigation was refused, and nothing else is on its way in
        // it: such a window is closed (006). Not this one: it was refused to be tried
        // securely, and is on its way there. Whether the adapter then says of the
        // refused navigation that it was stopped, or that it was refused.
        for said_as_a_refusal in [false, true] {
            let mut shell = shell();
            let (_, web_view, subscription) = at_the_safe_page(&mut shell).await;
            let (new, asked) = shell.engine.ask_for_window(web_view, NEWS_PLAIN, true);
            shell.report(asked);
            shell.settle().await;
            let tabs = shell.window(subscription).tabs.len();
            assert_eq!(tabs, 2, "the window a page opened is a tab");

            shell.report(FakeEngine::secure_first_requested(new, NEWS_PLAIN, false));
            shell.report(if said_as_a_refusal {
                FakeEngine::navigation_refused(new, NEWS_PLAIN)
            } else {
                FakeEngine::navigation_failed(new, "net.cancelled", NEWS_PLAIN)
            });
            shell.settle().await;

            assert_eq!(
                shell.window(subscription).tabs.len(),
                2,
                "kept: {said_as_a_refusal}"
            );
            assert_eq!(last(&shell), (NEWS.to_owned(), true));
            let view = front(&shell, subscription);
            assert_eq!(view.web_view_id, new);
            assert_eq!(view.load_state(), LoadState::Idle);
            assert_eq!(view.address.unwrap().url, NEWS);
        }

        // A window whose navigation is refused for good is closed as ever, though a
        // page's navigation was refused to be tried securely in the window before.
        let mut shell = shell();
        let (_, web_view, subscription) = at_the_safe_page(&mut shell).await;
        refused(&mut shell, web_view, NEWS_PLAIN, true).await;
        let (new, asked) = shell
            .engine
            .ask_for_window(web_view, "mailto:ada@example.com", true);
        shell.report(asked);
        shell.settle().await;
        assert_eq!(shell.window(subscription).tabs.len(), 2);
        shell.report(FakeEngine::navigation_refused(
            new,
            "mailto:ada@example.com",
        ));
        shell.settle().await;
        assert_eq!(shell.window(subscription).tabs.len(), 1, "closed");
    });
}

#[test]
fn nothing_is_done_for_what_is_no_address_of_the_web_or_no_tabs() {
    run(async {
        let mut shell = shell();
        let (_, web_view, subscription) = at_the_safe_page(&mut shell).await;
        let asked = shell.host_requests.len();
        for url in [
            "",
            "javascript:alert(1)",
            "mailto:ada@example.com",
            "not an address",
            "ftp://files.example.net/old.txt",
            "file:///etc/hosts",
            "wss://news.example.com/socket",
        ] {
            refused(&mut shell, web_view, url, true).await;
        }
        // A web view no tab has.
        refused(&mut shell, web_view + 1000, NEWS_PLAIN, true).await;
        assert_eq!(shell.host_requests.len(), asked);
        let view = front(&shell, subscription);
        assert_eq!(view.load_state(), LoadState::Idle);
        assert_eq!(view.address.unwrap().url, SAFE);
    });
}

#[test]
fn whoever_answers_the_fast_path_is_told_a_host_gone_on_to_before_its_load_is_asked_for() {
    run(async {
        let mut shell = shell();
        shell.engine.fail(OLD_SECURELY, "net.connect");
        let (tab, web_view, _) = at_the_safe_page(&mut shell).await;
        let told = shell.fast_path_told();
        let id = WebViewId(web_view);
        // Told as it begins to listen: no host is gone on to, and fake mode's host is
        // named.
        assert!(told.borrow()[0].0.secure_first(id, OLD));
        assert!(
            told.borrow()[0]
                .0
                .secure_first(id, "http://https-first.localhost:8080/")
        );

        refused(&mut shell, web_view, OLD, true).await;
        shell.send(request::Kind::LoadInTheClear(
            wt_proto::v1::LoadInTheClear { tab_id: tab },
        ));
        // Not yet read by the shell: the load in the clear has been asked for, and
        // whoever answers the fast path was told the host before it was.
        let (switches, unread) = told.borrow().last().cloned().unwrap();
        assert!(!switches.secure_first(id, OLD));
        assert!(!switches.secure_first(id, OLD_PAGE));
        assert!(
            switches.secure_first(id, SHOP),
            "another host is not gone on to"
        );
        assert_eq!(
            unread,
            Vec::<String>::new(),
            "told before the load was asked for"
        );
        shell.settle().await;
        assert_eq!(last(&shell), (OLD.to_owned(), true));
    });
}

#[test]
fn the_fast_path_says_no_to_every_address_the_core_loads_itself() {
    run(async {
        // An engine asks the shell about the loads the shell begins too (WebKit does):
        // the core, which goes by the same rule when it begins one, is never told of
        // its own load as a page's navigation to be tried again.
        let mut shell = shell();
        shell.engine.fail(OLD_SECURELY, "net.connect");
        let (tab, web_view, _) = at_the_safe_page(&mut shell).await;
        let told = shell.fast_path_told();
        let id = WebViewId(web_view);
        let typed = [
            NEWS_PLAIN,
            NEWS,
            "http://example.com:8080/",
            "http://127.0.0.1:8080/",
            "http://localhost/",
            "http://printer/",
            "http://https-first.localhost:8080/landed",
            "http://b\u{fc}cher.example.com/",
            OLD,
        ];
        for address in typed {
            shell.submit(tab, address).await;
            let (loaded, _) = last(&shell);
            let now = told.borrow().last().unwrap().0.clone();
            assert!(
                !now.secure_first(id, &loaded),
                "{address} was loaded as {loaded}"
            );
        }
        // And the address in the clear, once gone on to.
        shell.go_on_in_the_clear(tab).await;
        let (loaded, _) = last(&shell);
        assert_eq!(loaded, OLD);
        let now = told.borrow().last().unwrap().0.clone();
        assert!(!now.secure_first(id, &loaded));
    });
}
