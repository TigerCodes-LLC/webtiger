//! HTTPS first (075), through the contract, against the scripted engine:
//! which loads are tried at their secure address first, what a tab says when
//! that cannot be had, and what going on in the clear does and covers.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test's helpers fail the test the way its assertions do"
)]

use wt_proto::v1::{
    CreateSpace, LoadInTheClear, LoadState, NavigationCommand, OpenAddress, QueryHistory,
    SwitchSpace, TabCommand, TabView, address_view::Security, host_request, request, response,
};
use wt_testkit::{FakeEngine, FakeShell, run};

/// A site with a secure address: what is typed in the clear, and where
/// that arrives.
const NEWS_TYPED: &str = "http://news.example.com/story?id=7#top";
const NEWS: &str = "https://news.example.com/story?id=7#top";
/// A site that is only in the clear.
const OLD: &str = "http://old.example.net/";
const OLD_SECURELY: &str = "https://old.example.net/";
const OLD_PAGE: &str = "http://old.example.net/page";
const OLD_PAGE_SECURELY: &str = "https://old.example.net/page";
/// Another, and a page that is secure.
const SHOP: &str = "http://shop.example.org/";
const SHOP_SECURELY: &str = "https://shop.example.org/";
const SAFE: &str = "https://example.com/";

fn web(shell: &mut FakeShell) {
    shell.engine.page(NEWS, "News");
    shell.engine.page(OLD, "Old");
    shell.engine.page(OLD_PAGE, "An old page");
    shell.engine.page(SHOP, "Shop");
    shell.engine.page(SAFE, "Safe");
}

fn shell() -> FakeShell {
    let mut shell = FakeShell::fake();
    web(&mut shell);
    shell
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
            host_request::Kind::WebViewRestore(restore) => {
                Some((format!("restore {}", restore.url), false))
            }
            _ => None,
        })
        .collect()
}

/// The addresses of those loads.
fn loaded(shell: &FakeShell) -> Vec<String> {
    loads(shell).into_iter().map(|(url, _)| url).collect()
}

fn last(shell: &FakeShell) -> (String, bool) {
    loads(shell).last().cloned().expect("a load was asked for")
}

fn error_code(answer: response::Kind) -> String {
    match answer {
        response::Kind::Error(error) => error.code,
        other => panic!("expected an error, got {other:?}"),
    }
}

fn acked(answer: &response::Kind) {
    assert!(matches!(answer, response::Kind::Ack(_)), "{answer:?}");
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

/// A link of the page in front is opened in a tab, as a shell says it: with
/// the origin of the document that has the link.
async fn open_link(shell: &mut FakeShell, subscription: u64, url: &str, from: &str) {
    let web_view = front(shell, subscription).web_view_id;
    shell.report(FakeEngine::link_open_requested_in(
        web_view, url, false, from, false,
    ));
    shell.settle().await;
}

async fn history(shell: &mut FakeShell, window: u64) -> Vec<String> {
    let query = QueryHistory {
        window_id: window,
        ..Default::default()
    };
    match shell.request(request::Kind::QueryHistory(query)).await {
        response::Kind::HistoryPage(page) => {
            page.entries.into_iter().map(|entry| entry.url).collect()
        }
        other => panic!("QueryHistory answers HistoryPage, not {other:?}"),
    }
}

#[test]
fn an_address_typed_in_the_clear_arrives_at_its_secure_address() {
    run(async {
        let mut shell = shell();
        let (window, tab, subscription) = shell.open_window().await;

        acked(&shell.submit(tab, NEWS_TYPED).await);

        // The secure address is what was loaded, and nothing else was; it is
        // where the tab is, as though it had been written so.
        assert_eq!(loaded(&shell), [NEWS]);
        let view = front(&shell, subscription);
        assert_eq!(view.load_state(), LoadState::Idle);
        assert_eq!(view.title, "News");
        let address = view.address.clone().unwrap();
        assert_eq!(address.url, NEWS);
        assert_eq!(address.security(), Security::Secure);
        assert_eq!(view.plain_fallback_host, "");
        // And what history has.
        assert_eq!(history(&mut shell, window).await, [NEWS]);
    });
}

#[test]
fn the_field_says_the_secure_address_while_it_is_on_its_way() {
    run(async {
        let mut shell = shell();
        let (_, tab, subscription) = shell.open_window().await;
        shell.submit(tab, SAFE).await;

        // Sent, and the shell has not answered yet.
        shell.send(request::Kind::SubmitAddress(wt_proto::v1::SubmitAddress {
            tab_id: tab,
            text: NEWS_TYPED.to_owned(),
        }));
        let on_the_way = shell
            .snapshots(subscription)
            .into_iter()
            .filter_map(|window| window.tab)
            .find(|view| view.load_state() == LoadState::Loading)
            .or_else(|| {
                let view = front(&shell, subscription);
                (view.load_state() == LoadState::Loading).then_some(view)
            });
        shell.settle().await;

        // Whatever was seen of it on its way was the secure address: never
        // the address in the clear, which is not what is being loaded.
        if let Some(view) = on_the_way {
            assert_eq!(view.address.unwrap().url, NEWS);
        }
        let every = shell.snapshots(subscription);
        assert!(
            every
                .iter()
                .filter_map(|window| window.tab.as_ref())
                .filter_map(|view| view.address.as_ref())
                .all(|address| address.url != NEWS_TYPED),
            "the address in the clear is never shown as the tab's"
        );
        assert_eq!(front(&shell, subscription).address.unwrap().url, NEWS);
    });
}

#[test]
fn what_has_no_secure_address_to_try_is_loaded_as_it_is_written() {
    run(async {
        let mut shell = FakeShell::fake();
        let as_written = [
            "http://example.com:8080/",
            "http://localhost/",
            "http://127.0.0.1:8765/page",
            "http://192.168.1.1/admin",
            "http://[::1]/",
            "http://printer/",
            "https://example.com/",
        ];
        for url in as_written {
            shell.engine.page(url, "A page");
        }
        let (_, tab, subscription) = shell.open_window().await;

        for url in as_written {
            acked(&shell.submit(tab, url).await);
            assert_eq!(last(&shell).0, url);
            let view = front(&shell, subscription);
            assert_eq!(view.load_state(), LoadState::Idle, "{url}");
            assert_eq!(view.address.unwrap().url, url);
        }
        assert_eq!(loaded(&shell), as_written);
    });
}

#[test]
fn every_load_the_core_begins_is_tried_securely_first() {
    run(async {
        let mut shell = shell();
        let (window, tab, subscription) = shell.open_window().await;
        shell.submit(tab, SAFE).await;
        let page = "https://example.com";

        // A new tab with an address.
        shell.open_tab(window, NEWS_TYPED).await;
        assert_eq!(last(&shell), (NEWS.to_owned(), false));

        // An address another app hands over.
        let handed = request::Kind::OpenAddress(OpenAddress {
            window_id: window,
            url: NEWS_TYPED.to_owned(),
            draws_quick_window: false,
        });
        assert!(matches!(
            shell.request(handed).await,
            response::Kind::TabOpened(_)
        ));
        assert_eq!(last(&shell), (NEWS.to_owned(), false));
        assert_eq!(front(&shell, subscription).address.unwrap().url, NEWS);

        // A link of a page, opened in a tab of its own: a page's load, as
        // it was to be, at the secure address.
        shell.activate_tab(tab).await;
        open_link(&mut shell, subscription, NEWS_TYPED, page).await;
        assert_eq!(last(&shell), (NEWS.to_owned(), true));
        assert_eq!(front(&shell, subscription).address.unwrap().url, NEWS);

        assert_eq!(loaded(&shell), [SAFE, NEWS, NEWS, NEWS]);
    });
}

#[test]
fn a_secure_address_that_cannot_be_had_is_offered_in_the_clear() {
    run(async {
        for code in [
            "net.connect",
            "net.timeout",
            "net.tls",
            "net.tls.untrusted",
            "net.tls.date",
            "net.tls.name",
        ] {
            let mut shell = shell();
            if code.starts_with("net.tls.") {
                // A certificate the adapter holds, which could be let
                // through: it is not what is offered.
                shell.engine.untrusted(OLD_SECURELY, "Old", code);
            } else {
                shell.engine.fail(OLD_SECURELY, code);
            }
            let (_, tab, subscription) = shell.open_window().await;

            shell.submit(tab, OLD).await;

            // Only the secure address was tried; nothing went in the clear.
            assert_eq!(loaded(&shell), [OLD_SECURELY], "{code}");
            let view = front(&shell, subscription);
            assert_eq!(
                offer(&view),
                (
                    LoadState::Failed,
                    "net.https_unavailable",
                    "old.example.net"
                ),
                "{code}"
            );
            assert!(!view.certificate_passable, "{code}");
            assert_eq!(view.certificate_host, "");
            // The field says what was being loaded, and nothing of how safe.
            let address = view.address.unwrap();
            assert_eq!(address.url, OLD_SECURELY);
            assert_eq!(address.security(), Security::Unspecified);
            assert!(shell.engine.trust_asked.is_empty());
        }
    });
}

#[test]
fn the_end_of_a_load_that_was_replaced_takes_nothing_from_the_load_that_replaced_it() {
    run(async {
        // An engine says that a load was stopped when another is begun in
        // its place, and says it after the core has begun the other: the
        // core begins a load before it asks the shell for it.
        let mut shell = shell();
        shell.engine.fail(OLD_SECURELY, "net.connect");
        let (_, tab, subscription) = shell.open_window().await;
        shell.submit(tab, SAFE).await;
        let web_view = front(&shell, subscription).web_view_id;

        // The tab is sent on. Before the shell has done anything about it,
        // it says the load there was has ended, at the address that one had.
        shell.send(request::Kind::SubmitAddress(wt_proto::v1::SubmitAddress {
            tab_id: tab,
            text: OLD.to_owned(),
        }));
        shell.report(FakeEngine::navigation_failed(
            web_view,
            "net.cancelled",
            SAFE,
        ));
        shell.settle().await;

        // The secure address was tried, could not be had, and the address
        // in the clear is offered: the other load's end took nothing away.
        assert_eq!(last(&shell).0, OLD_SECURELY);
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

        // And while the load that replaced it is on its way, the tab is on
        // its way: the field says where to, and not the page that is there.
        let mut shell = self::shell();
        let (_, tab, subscription) = shell.open_window().await;
        shell.submit(tab, SAFE).await;
        let web_view = front(&shell, subscription).web_view_id;
        shell.hold_host = true;
        shell.send(request::Kind::SubmitAddress(wt_proto::v1::SubmitAddress {
            tab_id: tab,
            text: NEWS_TYPED.to_owned(),
        }));
        shell.report(FakeEngine::navigation_failed(
            web_view,
            "net.cancelled",
            SAFE,
        ));
        shell.settle().await;
        let view = front(&shell, subscription);
        assert_eq!(view.load_state(), LoadState::Loading);
        assert_eq!(view.address.unwrap().url, NEWS);
        shell.release_host();
        shell.settle().await;
        let view = front(&shell, subscription);
        assert_eq!(view.load_state(), LoadState::Idle);
        assert_eq!(view.address.unwrap().url, NEWS);

        // A load that is stopped at the address the tab was sent to is that
        // load's end, as it was: the tab is where it was before.
        let mut shell = self::shell();
        let (_, tab, subscription) = shell.open_window().await;
        shell.submit(tab, SAFE).await;
        let web_view = front(&shell, subscription).web_view_id;
        shell.hold_host = true;
        shell.send(request::Kind::SubmitAddress(wt_proto::v1::SubmitAddress {
            tab_id: tab,
            text: NEWS_TYPED.to_owned(),
        }));
        shell.report(FakeEngine::navigation_failed(
            web_view,
            "net.cancelled",
            NEWS,
        ));
        shell.settle().await;
        let view = front(&shell, subscription);
        assert_eq!(view.load_state(), LoadState::Idle);
        assert_eq!(view.address.unwrap().url, SAFE);
        // So is one whose engine does not say where it was stopped.
        let mut shell = self::shell();
        let (_, tab, subscription) = shell.open_window().await;
        shell.submit(tab, SAFE).await;
        let web_view = front(&shell, subscription).web_view_id;
        shell.hold_host = true;
        shell.send(request::Kind::SubmitAddress(wt_proto::v1::SubmitAddress {
            tab_id: tab,
            text: NEWS_TYPED.to_owned(),
        }));
        shell.report(FakeEngine::navigation_failed(web_view, "net.cancelled", ""));
        shell.settle().await;
        let view = front(&shell, subscription);
        assert_eq!(view.load_state(), LoadState::Idle);
        assert_eq!(view.address.unwrap().url, SAFE);

        // And one the person stopped, wherever it had got to: a load that a
        // server has sent on ends at another address than the tab was sent
        // to, and it is the tab's load that ended all the same.
        let mut shell = self::shell();
        let (_, tab, subscription) = shell.open_window().await;
        shell.submit(tab, SAFE).await;
        let web_view = front(&shell, subscription).web_view_id;
        shell.hold_host = true;
        shell.send(request::Kind::SubmitAddress(wt_proto::v1::SubmitAddress {
            tab_id: tab,
            text: NEWS_TYPED.to_owned(),
        }));
        shell.send(request::Kind::TabCommand(TabCommand {
            tab_id: tab,
            command: NavigationCommand::Stop as i32,
        }));
        shell.report(FakeEngine::navigation_failed(
            web_view,
            "net.cancelled",
            "https://elsewhere.example.com/sent-on",
        ));
        shell.settle().await;
        let view = front(&shell, subscription);
        assert_eq!(
            view.load_state(),
            LoadState::Idle,
            "stopped, and not on its way for ever"
        );
        assert_eq!(view.address.unwrap().url, SAFE);
    });
}

#[test]
fn once_the_load_that_was_asked_for_is_under_way_what_ends_is_that_load() {
    run(async {
        // The engine says the load the tab was sent on has started. A server
        // sends it on, and it ends there, stopped (a file to be saved, say):
        // at another address than was asked for, and the tab's own load.
        let mut shell = shell();
        let (_, tab, subscription) = shell.open_window().await;
        shell.submit(tab, SAFE).await;
        let web_view = front(&shell, subscription).web_view_id;
        shell.hold_host = true;
        shell.send(request::Kind::SubmitAddress(wt_proto::v1::SubmitAddress {
            tab_id: tab,
            text: NEWS_TYPED.to_owned(),
        }));
        shell.report(FakeEngine::navigation_started(web_view, NEWS));
        shell.report(FakeEngine::navigation_failed(
            web_view,
            "net.cancelled",
            "https://files.example.com/story.pdf",
        ));
        shell.settle().await;
        let view = front(&shell, subscription);
        assert_eq!(view.load_state(), LoadState::Idle);
        assert_eq!(view.address.unwrap().url, SAFE);

        // An engine that says the start in other words than the address was
        // asked in: once the page has come, what a page then begins and
        // stops is that page's, and ends.
        let mut shell = self::shell();
        let (_, tab, subscription) = shell.open_window().await;
        shell.submit(tab, SAFE).await;
        let web_view = front(&shell, subscription).web_view_id;
        shell.hold_host = true;
        shell.send(request::Kind::SubmitAddress(wt_proto::v1::SubmitAddress {
            tab_id: tab,
            text: NEWS_TYPED.to_owned(),
        }));
        for report in [
            FakeEngine::navigation_started(web_view, ""),
            FakeEngine::navigation_committed(web_view, NEWS),
            FakeEngine::navigation_finished(web_view),
            FakeEngine::navigation_started(web_view, SHOP_SECURELY),
            FakeEngine::navigation_failed(web_view, "net.cancelled", SHOP_SECURELY),
        ] {
            shell.report(report);
        }
        shell.settle().await;
        let view = front(&shell, subscription);
        assert_eq!(view.load_state(), LoadState::Idle);
        assert_eq!(view.address.unwrap().url, NEWS);

        // A load of the page's own that starts while the one asked for has
        // not, and is stopped for it: not the tab's, which is on its way.
        let mut shell = self::shell();
        let (_, tab, subscription) = shell.open_window().await;
        shell.submit(tab, SAFE).await;
        let web_view = front(&shell, subscription).web_view_id;
        shell.hold_host = true;
        shell.send(request::Kind::SubmitAddress(wt_proto::v1::SubmitAddress {
            tab_id: tab,
            text: NEWS_TYPED.to_owned(),
        }));
        shell.report(FakeEngine::navigation_started(web_view, SHOP_SECURELY));
        shell.report(FakeEngine::navigation_failed(
            web_view,
            "net.cancelled",
            SHOP_SECURELY,
        ));
        shell.settle().await;
        let view = front(&shell, subscription);
        assert_eq!(view.load_state(), LoadState::Loading);
        assert_eq!(view.address.unwrap().url, NEWS);

        // And a failure of the tab's own load lets go of what was held: a
        // load a page begins after it, and stops, ends.
        let mut shell = self::shell();
        let (_, tab, subscription) = shell.open_window().await;
        shell.submit(tab, SAFE).await;
        let web_view = front(&shell, subscription).web_view_id;
        shell.hold_host = true;
        shell.send(request::Kind::SubmitAddress(wt_proto::v1::SubmitAddress {
            tab_id: tab,
            text: NEWS_TYPED.to_owned(),
        }));
        for report in [
            FakeEngine::navigation_failed(web_view, "net.dns", NEWS),
            FakeEngine::navigation_started(web_view, SHOP_SECURELY),
            FakeEngine::navigation_failed(web_view, "net.cancelled", SHOP_SECURELY),
        ] {
            shell.report(report);
        }
        shell.settle().await;
        assert_eq!(front(&shell, subscription).load_state(), LoadState::Idle);
    });
}

#[test]
fn a_failure_the_address_in_the_clear_would_meet_too_is_shown_as_it_is() {
    run(async {
        for code in ["net.offline", "net.dns", "net.failed"] {
            let mut shell = shell();
            shell.engine.fail(OLD_SECURELY, code);
            let (_, tab, subscription) = shell.open_window().await;

            shell.submit(tab, OLD).await;

            let view = front(&shell, subscription);
            assert_eq!(offer(&view), (LoadState::Failed, code, ""), "{code}");
            assert_eq!(
                error_code(shell.go_on_in_the_clear(tab).await),
                "tab.no_fallback"
            );
            assert_eq!(loaded(&shell), [OLD_SECURELY], "{code}");
        }

        // A load that was stopped is no failure at all, and offers nothing.
        let mut shell = shell();
        shell.engine.fail(OLD_SECURELY, "net.cancelled");
        let (_, tab, subscription) = shell.open_window().await;
        shell.submit(tab, OLD).await;
        assert_eq!(
            offer(&front(&shell, subscription)),
            (LoadState::Idle, "", "")
        );
        // And what the engine says late of the load that was stopped is
        // that load's, which nobody is waiting for.
        let web_view = front(&shell, subscription).web_view_id;
        shell.report(FakeEngine::navigation_failed(
            web_view,
            "net.connect",
            OLD_SECURELY,
        ));
        shell.settle().await;
        assert_eq!(
            offer(&front(&shell, subscription)),
            (LoadState::Failed, "net.connect", "")
        );
    });
}

#[test]
fn a_failure_somewhere_the_secure_address_sent_the_load_is_that_places() {
    run(async {
        let mut shell = shell();
        // The site has a secure address, which sends the load on: to a host
        // that cannot be reached.
        let elsewhere = "https://www.example.net/";
        shell.engine.redirect(OLD_SECURELY, elsewhere);
        shell.engine.fail(elsewhere, "net.connect");
        let (_, tab, subscription) = shell.open_window().await;

        shell.submit(tab, OLD).await;

        assert_eq!(
            offer(&front(&shell, subscription)),
            (LoadState::Failed, "net.connect", "")
        );

        // An adapter that could not say where a load failed is taken to
        // speak of the address that was being loaded.
        let mut shell = self::shell();
        shell.engine.fails_without_address = true;
        shell.engine.fail(SHOP_SECURELY, "net.timeout");
        let (_, tab, subscription) = shell.open_window().await;
        shell.submit(tab, SHOP).await;
        assert_eq!(
            offer(&front(&shell, subscription)),
            (
                LoadState::Failed,
                "net.https_unavailable",
                "shop.example.org"
            )
        );
    });
}

#[test]
fn an_engines_own_page_about_the_failure_leaves_the_offer_where_it_is() {
    run(async {
        let mut shell = shell();
        let (_, tab, subscription) = shell.open_window().await;
        shell.submit(tab, OLD_PAGE).await;
        let offered = (
            LoadState::Failed,
            "net.https_unavailable",
            "old.example.net",
        );
        assert_eq!(offer(&front(&shell, subscription)), offered);
        let web_view = front(&shell, subscription).web_view_id;

        // An engine that shows a page of its own for a load that failed
        // commits it at the address that failed, and finishes it: no load
        // was begun, and the tab offers what it offered.
        shell.report(FakeEngine::navigation_committed(
            web_view,
            OLD_PAGE_SECURELY,
        ));
        shell.report(FakeEngine::navigation_finished(web_view));
        shell.settle().await;

        assert_eq!(offer(&front(&shell, subscription)), offered);
        acked(&shell.go_on_in_the_clear(tab).await);
        assert_eq!(last(&shell).0, OLD_PAGE);
        assert_eq!(front(&shell, subscription).title, "An old page");
    });
}

#[test]
fn once_a_page_has_come_of_it_a_failure_is_the_pages_own() {
    run(async {
        let mut shell = shell();
        let (_, tab, subscription) = shell.open_window().await;
        shell.submit(tab, NEWS_TYPED).await;
        let web_view = front(&shell, subscription).web_view_id;

        // The secure page arrived. A link of it, pressed, fails to connect:
        // that is the link's failure, and nothing is offered in the clear.
        let next = "https://news.example.com/next";
        shell.report(FakeEngine::navigation_started(web_view, next));
        shell.report(FakeEngine::navigation_failed(web_view, "net.connect", next));
        shell.settle().await;

        assert_eq!(
            offer(&front(&shell, subscription)),
            (LoadState::Failed, "net.connect", "")
        );
        assert_eq!(
            error_code(shell.go_on_in_the_clear(tab).await),
            "tab.no_fallback"
        );
    });
}

#[test]
fn going_on_in_the_clear_loads_the_address_as_it_was_written() {
    run(async {
        let mut shell = shell();
        let (window, tab, subscription) = shell.open_window().await;
        shell.submit(tab, OLD_PAGE).await;
        assert_eq!(
            offer(&front(&shell, subscription)),
            (
                LoadState::Failed,
                "net.https_unavailable",
                "old.example.net"
            )
        );

        acked(&shell.go_on_in_the_clear(tab).await);

        assert_eq!(loaded(&shell), [OLD_PAGE_SECURELY, OLD_PAGE]);
        let view = front(&shell, subscription);
        assert_eq!(offer(&view), (LoadState::Idle, "", ""));
        assert_eq!(view.title, "An old page");
        let address = view.address.unwrap();
        assert_eq!(address.url, OLD_PAGE);
        assert_eq!(address.security(), Security::Insecure);
        assert_eq!(history(&mut shell, window).await, [OLD_PAGE]);

        // It was good for once: there is nothing to go on to now.
        assert_eq!(
            error_code(shell.go_on_in_the_clear(tab).await),
            "tab.no_fallback"
        );
        assert_eq!(loaded(&shell).len(), 2);
    });
}

/// What the shell's web views were told to do (back, reload, stop), in order.
fn commanded(shell: &FakeShell) -> Vec<NavigationCommand> {
    shell
        .host_requests
        .iter()
        .filter_map(|request| match request {
            host_request::Kind::WebViewCommand(command) => Some(command.command()),
            _ => None,
        })
        .collect()
}

async fn command(shell: &mut FakeShell, tab: u64, command: NavigationCommand) -> response::Kind {
    shell
        .request(request::Kind::TabCommand(TabCommand {
            tab_id: tab,
            command: command as i32,
        }))
        .await
}

#[test]
fn trying_again_tries_the_secure_address_again_and_the_offer_is_still_there() {
    run(async {
        let mut shell = shell();
        let (_, tab, subscription) = shell.open_window().await;
        shell.submit(tab, SAFE).await;
        shell.submit(tab, OLD_PAGE).await;
        let offered = (
            LoadState::Failed,
            "net.https_unavailable",
            "old.example.net",
        );
        assert_eq!(offer(&front(&shell, subscription)), offered);

        // Stopping a load that has ended is the engine's to hear, and loads
        // nothing; the offer stands.
        acked(&command(&mut shell, tab, NavigationCommand::Stop).await);
        assert_eq!(commanded(&shell), [NavigationCommand::Stop]);
        assert_eq!(loaded(&shell), [SAFE, OLD_PAGE_SECURELY]);
        assert_eq!(offer(&front(&shell, subscription)), offered);

        // Tried again: the core's load, from the address in the clear, with
        // its secure address first. No engine is told to reload, which
        // would try the secure address as one asked for as such.
        acked(&command(&mut shell, tab, NavigationCommand::Reload).await);
        assert_eq!(commanded(&shell), [NavigationCommand::Stop]);
        assert_eq!(loaded(&shell), [SAFE, OLD_PAGE_SECURELY, OLD_PAGE_SECURELY]);
        assert_eq!(offer(&front(&shell, subscription)), offered);
        // And still to be gone on with, to the address as it was written.
        acked(&shell.go_on_in_the_clear(tab).await);
        assert_eq!(last(&shell).0, OLD_PAGE);
        assert_eq!(front(&shell, subscription).title, "An old page");

        // A page that is there is reloaded by its engine, as ever.
        acked(&command(&mut shell, tab, NavigationCommand::Reload).await);
        assert_eq!(
            commanded(&shell),
            [NavigationCommand::Stop, NavigationCommand::Reload]
        );
        assert_eq!(loaded(&shell).len(), 4);

        // A site that has a secure address by the time it is tried again
        // arrives there.
        shell.submit(tab, SHOP).await;
        assert_eq!(
            front(&shell, subscription).plain_fallback_host,
            "shop.example.org"
        );
        shell.engine.page(SHOP_SECURELY, "Shop, securely");
        acked(&command(&mut shell, tab, NavigationCommand::Reload).await);
        let view = front(&shell, subscription);
        assert_eq!(offer(&view), (LoadState::Idle, "", ""));
        assert_eq!(view.address.unwrap().url, SHOP_SECURELY);
    });
}

#[test]
fn a_host_gone_on_to_in_the_clear_is_not_asked_about_again_and_another_is() {
    run(async {
        let mut shell = shell();
        let (window, tab, subscription) = shell.open_window().await;
        shell.submit(tab, OLD).await;
        acked(&shell.go_on_in_the_clear(tab).await);

        // The same host, another of its addresses: as written, at once. In
        // this tab, in another, and by a link of a page.
        shell.submit(tab, OLD_PAGE).await;
        assert_eq!(last(&shell), (OLD_PAGE.to_owned(), false));
        assert_eq!(front(&shell, subscription).title, "An old page");
        shell.open_tab(window, OLD).await;
        assert_eq!(last(&shell), (OLD.to_owned(), false));
        open_link(&mut shell, subscription, OLD_PAGE, "https://example.com").await;
        assert_eq!(last(&shell), (OLD_PAGE.to_owned(), true));

        // Another host is tried securely first, and asked about for itself.
        shell.submit(tab, SHOP).await;
        assert_eq!(last(&shell), (SHOP_SECURELY.to_owned(), false));
        shell.activate_tab(tab).await;
        assert_eq!(
            offer(&front(&shell, subscription)),
            (
                LoadState::Failed,
                "net.https_unavailable",
                "shop.example.org"
            )
        );
        // And so is another host of the same site: the choice was of a host.
        shell.engine.page("http://www.old.example.net/", "Old, www");
        shell.submit(tab, "http://www.old.example.net/").await;
        assert_eq!(last(&shell).0, "https://www.old.example.net/");
    });
}

#[test]
fn the_choice_is_of_the_logins_it_was_made_in() {
    run(async {
        let mut shell = shell();
        let (window, tab, subscription) = shell.open_window().await;
        shell.submit(tab, OLD).await;
        acked(&shell.go_on_in_the_clear(tab).await);
        let before = loaded(&shell).len();

        // A Space with logins of its own: asked for itself.
        let made = shell
            .request(request::Kind::CreateSpace(CreateSpace {
                name: "Work".to_owned(),
                share_logins_with: 0,
                colour: String::new(),
                icon: String::new(),
            }))
            .await;
        let response::Kind::SpaceCreated(work) = made else {
            panic!("a Space is made, not {made:?}");
        };
        shell
            .request(request::Kind::SwitchSpace(SwitchSpace {
                window_id: window,
                space_id: work.space_id,
            }))
            .await;
        let work_tab = front(&shell, subscription).tab_id;
        shell.submit(work_tab, OLD).await;
        assert_eq!(last(&shell).0, OLD_SECURELY);
        assert_eq!(
            offer(&front(&shell, subscription)),
            (
                LoadState::Failed,
                "net.https_unavailable",
                "old.example.net"
            )
        );

        // A private window: asked for itself too, and what is chosen there
        // is the window's.
        let (_, private_tab, private) = shell.open_private_window().await;
        shell.submit(private_tab, SHOP).await;
        assert_eq!(
            offer(&front(&shell, private)),
            (
                LoadState::Failed,
                "net.https_unavailable",
                "shop.example.org"
            )
        );
        acked(&shell.go_on_in_the_clear(private_tab).await);
        assert_eq!(front(&shell, private).title, "Shop");
        shell.submit(tab, SHOP).await;
        assert_eq!(last(&shell).0, SHOP_SECURELY);
        assert_eq!(loaded(&shell).len(), before + 4);
    });
}

#[test]
fn going_on_is_refused_where_nothing_is_offered() {
    run(async {
        let mut shell = shell();
        shell
            .engine
            .untrusted("https://router.example.com/", "Router", "net.tls.untrusted");
        let (_, tab, subscription) = shell.open_window().await;
        let go_on = |tab: u64| request::Kind::LoadInTheClear(LoadInTheClear { tab_id: tab });

        // No such tab.
        assert_eq!(error_code(shell.request(go_on(999)).await), "tab.unknown");
        // An empty tab, a page that arrived, a name nobody knows.
        assert_eq!(
            error_code(shell.request(go_on(tab)).await),
            "tab.no_fallback"
        );
        shell.submit(tab, SAFE).await;
        assert_eq!(
            error_code(shell.request(go_on(tab)).await),
            "tab.no_fallback"
        );
        shell.submit(tab, "https://nowhere.example.com/").await;
        assert_eq!(
            error_code(shell.request(go_on(tab)).await),
            "tab.no_fallback"
        );
        // A secure address asked for as such, whose certificate is not
        // trusted: its certificate's trouble, to be gone on past as before
        // (026), and nothing in the clear.
        shell.submit(tab, "https://router.example.com/").await;
        let view = front(&shell, subscription);
        assert_eq!(offer(&view), (LoadState::Failed, "net.tls.untrusted", ""));
        assert!(view.certificate_passable);
        assert_eq!(
            error_code(shell.request(go_on(tab)).await),
            "tab.no_fallback"
        );

        // An offer goes when the tab is sent somewhere else.
        shell.submit(tab, OLD).await;
        assert_eq!(
            front(&shell, subscription).plain_fallback_host,
            "old.example.net"
        );
        shell.submit(tab, SAFE).await;
        assert_eq!(front(&shell, subscription).plain_fallback_host, "");
        assert_eq!(
            error_code(shell.request(go_on(tab)).await),
            "tab.no_fallback"
        );
        // And when the page that is still there goes somewhere by itself.
        shell.submit(tab, OLD).await;
        assert_eq!(
            front(&shell, subscription).plain_fallback_host,
            "old.example.net"
        );
        let web_view = front(&shell, subscription).web_view_id;
        shell.report(FakeEngine::navigation_started(web_view, SAFE));
        shell.settle().await;
        assert_eq!(
            offer(&front(&shell, subscription)),
            (LoadState::Loading, "", "")
        );
        assert_eq!(
            error_code(shell.request(go_on(tab)).await),
            "tab.no_fallback"
        );
        // Nothing was loaded by any of the refusals, and nothing chosen.
        let before = loaded(&shell).len();
        shell.submit(tab, OLD).await;
        assert_eq!(loaded(&shell).len(), before + 1);
        assert_eq!(last(&shell).0, OLD_SECURELY);
    });
}

#[test]
fn a_link_goes_on_in_the_clear_as_the_link_it_was() {
    run(async {
        let mut shell = shell();
        shell
            .engine
            .page("http://old.example.net:8080/", "Old, on a port");
        let (_, tab, subscription) = shell.open_window().await;
        shell.submit(tab, "http://old.example.net:8080/").await;
        let opener = front(&shell, subscription).tab_id;

        // A link of a document in the clear to its own site: tried securely
        // first, which is of another scheme than the document's, and a
        // page's load. The tab it opened offers the address in the clear.
        open_link(
            &mut shell,
            subscription,
            OLD_PAGE,
            "http://old.example.net:8080",
        )
        .await;
        assert_eq!(last(&shell), (OLD_PAGE_SECURELY.to_owned(), true));
        let view = front(&shell, subscription);
        assert_ne!(view.tab_id, opener);
        assert_eq!(
            offer(&view),
            (
                LoadState::Failed,
                "net.https_unavailable",
                "old.example.net"
            )
        );
        // Nobody typed the link's address: the field has none.
        assert_eq!(view.address.unwrap().url, "");

        // Gone on with: the document's own link, as it was written, and the
        // person's own load.
        acked(&shell.go_on_in_the_clear(view.tab_id).await);
        assert_eq!(last(&shell), (OLD_PAGE.to_owned(), false));
        assert_eq!(front(&shell, subscription).title, "An old page");

        // A link from another site goes on as a page's load, as it was.
        shell.activate_tab(opener).await;
        open_link(&mut shell, subscription, SHOP, "https://example.com").await;
        assert_eq!(last(&shell), (SHOP_SECURELY.to_owned(), true));
        let shop = front(&shell, subscription).tab_id;
        acked(&shell.go_on_in_the_clear(shop).await);
        assert_eq!(last(&shell), (SHOP.to_owned(), true));
        assert_eq!(front(&shell, subscription).title, "Shop");
    });
}

#[test]
fn a_sites_home_in_the_clear_is_at_its_secure_address_once_that_arrives() {
    run(async {
        let mut shell = shell();
        let home = "http://news.example.com/";
        let home_securely = "https://news.example.com/";
        shell.engine.page(home, "News, in the clear");
        shell.engine.page(home_securely, "News, securely");
        let (_, tab, subscription) = shell.open_window().await;
        shell.submit(tab, SAFE).await;
        // The page goes by itself to an address in the clear, which is the
        // engine's to follow; and is kept there as a Site.
        let web_view = front(&shell, subscription).web_view_id;
        for event in shell.engine.goes_to(web_view, home) {
            shell.report(event);
        }
        shell.settle().await;
        assert_eq!(front(&shell, subscription).address.unwrap().url, home);
        acked(&shell.keep_tab(tab).await);
        shell.submit(tab, SAFE).await;
        assert!(front(&shell, subscription).away);

        // Sent home: its home's secure address is tried first, arrives, and
        // is its home from then.
        acked(&shell.send_site_home(tab).await);
        assert_eq!(last(&shell).0, home_securely);
        let view = front(&shell, subscription);
        assert_eq!(view.address.unwrap().url, home_securely);
        assert!(!view.away, "where the home's load landed is its home");
        shell.submit(tab, SAFE).await;
        acked(&shell.send_site_home(tab).await);
        assert_eq!(last(&shell).0, home_securely);
    });
}

#[test]
fn a_tab_that_comes_back_is_tried_securely_and_nothing_was_kept_of_the_choice() {
    run(async {
        let folder = tempfile::tempdir().unwrap();
        let start = || {
            let mut shell = FakeShell::live(folder.path());
            web(&mut shell);
            // An engine with no state to give: a tab comes back by its
            // address alone.
            shell.engine.gives_no_state = true;
            shell
        };
        let mut shell = start();
        let (_, tab, subscription) = shell.open_window().await;
        shell.submit(tab, OLD).await;
        acked(&shell.go_on_in_the_clear(tab).await);
        assert_eq!(front(&shell, subscription).title, "Old");
        drop(shell);

        // The app starts again. The tab comes back at its address in the
        // clear, whose secure address is tried first: the choice was for
        // the run, and is asked for afresh.
        let mut shell = start();
        let (_, tab, subscription) = shell.open_window().await;
        assert_eq!(loaded(&shell), [OLD_SECURELY]);
        assert_eq!(
            offer(&front(&shell, subscription)),
            (
                LoadState::Failed,
                "net.https_unavailable",
                "old.example.net"
            )
        );
        acked(&shell.go_on_in_the_clear(tab).await);
        assert_eq!(front(&shell, subscription).title, "Old");
    });
}

#[test]
fn a_tab_that_wakes_from_its_kept_state_comes_back_as_it_was() {
    run(async {
        let folder = tempfile::tempdir().unwrap();
        let start = || {
            let mut shell = FakeShell::live(folder.path());
            web(&mut shell);
            shell
        };
        let mut shell = start();
        let (window, tab, _) = shell.open_window().await;
        shell.submit(tab, OLD).await;
        acked(&shell.go_on_in_the_clear(tab).await);
        // Another tab in front: the first is behind, and its state is kept.
        shell.open_tab(window, SAFE).await;
        shell.settle().await;
        drop(shell);

        let mut shell = start();
        let (_, _, subscription) = shell.open_window().await;
        let first = shell.window(subscription).tabs[0].tab_id;
        shell.activate_tab(first).await;
        shell.settle().await;

        // From its state, which is the engine's to come back to: at the
        // address it was left at, in the clear, with nothing tried first.
        assert_eq!(last(&shell).0, format!("restore {OLD}"));
        assert!(!loaded(&shell).iter().any(|url| url.contains(OLD_SECURELY)));
        let view = front(&shell, subscription);
        assert_eq!(view.tab_id, first);
        assert_eq!(offer(&view), (LoadState::Idle, "", ""));
        assert_eq!(view.address.unwrap().url, OLD);
    });
}

#[test]
fn fake_mode_has_one_host_of_this_device_that_is_tried_securely_first() {
    run(async {
        // The test site, by the name fake mode has for this: on whatever
        // port it is.
        let host = wt_app::HTTPS_FIRST_FAKE_HOST;
        assert_eq!(host, "https-first.localhost");
        let site = format!("http://{host}:8765/page");
        let securely = format!("https://{host}:8765/page");
        let mut shell = FakeShell::fake();
        shell.engine.page(&site, "The test site");
        let (_, tab, subscription) = shell.open_window().await;

        // Port and all, at its secure address first, which the test site
        // has none of.
        shell.submit(tab, &site).await;
        assert_eq!(loaded(&shell), [securely.as_str()]);
        assert_eq!(
            offer(&front(&shell, subscription)),
            (LoadState::Failed, "net.https_unavailable", host)
        );
        acked(&shell.go_on_in_the_clear(tab).await);
        assert_eq!(last(&shell).0, site);
        assert_eq!(front(&shell, subscription).title, "The test site");

        // That name and no other: the names every other test has for this
        // device are as they are written, and so is a name beside it or
        // under it.
        for other in [
            "http://127.0.0.1:8765/page",
            "http://localhost:8765/page",
            "http://first.localhost:8765/page",
            "http://www.https-first.localhost:8765/page",
        ] {
            shell.engine.page(other, "Another name");
            shell.submit(tab, other).await;
            assert_eq!(last(&shell).0, other);
        }

        // Outside fake mode it is a host of this device like any other: a
        // store on disk, and the address is loaded as it is written.
        let folder = tempfile::tempdir().unwrap();
        let mut shell = FakeShell::live(folder.path());
        shell.engine.page(&site, "The test site");
        let (_, tab, _) = shell.open_window().await;
        shell.submit(tab, &site).await;
        assert_eq!(loaded(&shell), [site.as_str()]);
    });
}
