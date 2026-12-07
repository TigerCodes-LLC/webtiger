//! Link cleaning (068), through the contract, against the scripted engine:
//! what is there to follow a click from one site to another is taken out of
//! an address the core loads by itself, when it comes from another app or
//! from a page of another site; never within one site, never what a person
//! typed, and not where Guard is off.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test's helpers fail the test the way its assertions do"
)]

use wt_proto::v1::{
    CleanLink, GuardSwitch, OpenAddress, QueryHistory, SetGuard, host_request, request, response,
    set_guard,
};
use wt_testkit::{FakeEngine, FakeShell, run};

const NEWS: &str = "https://news.example.com/story";
const SHOP_CLEAN: &str = "https://shop.example.org/item?id=42&colour=sea%20green";
const SHOP_FOLLOWED: &str =
    "https://shop.example.org/item?utm_source=news&id=42&fbclid=AbC123&colour=sea%20green&gclid=9";
const NEWS_OWN_FOLLOWED: &str = "https://www.example.com/other?utm_source=front&id=7";

fn web(shell: &mut FakeShell) {
    for (url, title) in [
        (NEWS, "News"),
        (SHOP_CLEAN, "Shop"),
        (SHOP_FOLLOWED, "Shop, followed"),
        (NEWS_OWN_FOLLOWED, "More news"),
    ] {
        shell.engine.page(url, title);
    }
}

/// What the core has asked web views to load, in order.
fn loads(shell: &FakeShell) -> Vec<String> {
    shell
        .host_requests
        .iter()
        .filter_map(|request| match request {
            host_request::Kind::WebViewLoad(load) => Some(load.url.clone()),
            _ => None,
        })
        .collect()
}

async fn from_outside(shell: &mut FakeShell, window: u64, url: &str) {
    let answer = shell
        .request(request::Kind::OpenAddress(OpenAddress {
            window_id: window,
            url: url.to_owned(),
            draws_quick_window: false,
        }))
        .await;
    assert!(matches!(answer, response::Kind::TabOpened(_)), "{answer:?}");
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

/// What the core says a link's address is when it is copied clean.
async fn copied_clean(shell: &mut FakeShell, url: &str) -> String {
    let answer = shell
        .request(request::Kind::CleanLink(CleanLink {
            url: url.to_owned(),
        }))
        .await;
    match answer {
        response::Kind::CleanedLink(cleaned) => cleaned.url,
        other => panic!("{other:?}"),
    }
}

/// Opens a link of the page in front in a new tab in front, as a person does.
async fn open_link(shell: &mut FakeShell, subscription: u64, url: &str) {
    let web_view = shell.window(subscription).tab.unwrap().web_view_id;
    shell.report(FakeEngine::link_open_requested(web_view, url, false, true));
    shell.settle().await;
}

#[test]
fn an_address_from_another_app_is_loaded_shown_and_kept_clean() {
    run(async {
        let mut shell = FakeShell::fake();
        web(&mut shell);
        let (window, tab, subscription) = shell.open_window().await;
        shell.submit(tab, NEWS).await;

        from_outside(&mut shell, window, SHOP_FOLLOWED).await;
        // What was loaded, what the address field shows, and what history has, are the
        // address without what followed the click; the rest of it is as it was written.
        assert_eq!(loads(&shell), [NEWS, SHOP_CLEAN]);
        let front = shell.window(subscription).tab.unwrap();
        assert_eq!(front.address.unwrap().url, SHOP_CLEAN);
        assert_eq!(front.title, "Shop");
        let answer = shell
            .request(request::Kind::QueryHistory(QueryHistory {
                window_id: window,
                limit: 10,
                ..QueryHistory::default()
            }))
            .await;
        let response::Kind::HistoryPage(history) = answer else {
            panic!("history, not {answer:?}");
        };
        let visited: Vec<&str> = history
            .entries
            .iter()
            .map(|entry| entry.url.as_str())
            .collect();
        assert!(visited.contains(&SHOP_CLEAN), "{visited:?}");
        assert!(
            !visited
                .iter()
                .any(|url| url.contains("utm_") || url.contains("fbclid")),
            "{visited:?}"
        );

        // An address with nothing of the kind is loaded as it was given, to the letter.
        from_outside(&mut shell, window, SHOP_CLEAN).await;
        assert_eq!(loads(&shell).last().unwrap(), SHOP_CLEAN);
    });
}

#[test]
fn a_link_opened_in_a_tab_is_cleaned_when_it_leads_to_another_site_and_not_within_one() {
    run(async {
        let mut shell = FakeShell::fake();
        web(&mut shell);
        let (window, tab, subscription) = shell.open_window().await;
        shell.submit(tab, NEWS).await;

        // To another site: cleaned.
        open_link(&mut shell, subscription, SHOP_FOLLOWED).await;
        assert_eq!(loads(&shell), [NEWS, SHOP_CLEAN]);
        // Within the site, by another of its hosts: as the site wrote it.
        let answer = shell.activate_tab(tab).await;
        assert!(matches!(answer, response::Kind::Ack(_)), "{answer:?}");
        open_link(&mut shell, subscription, NEWS_OWN_FOLLOWED).await;
        assert_eq!(loads(&shell), [NEWS, SHOP_CLEAN, NEWS_OWN_FOLLOWED]);
        let _ = window;
    });
}

#[test]
fn what_a_person_typed_is_never_cleaned() {
    run(async {
        let mut shell = FakeShell::fake();
        web(&mut shell);
        let (_, tab, subscription) = shell.open_window().await;
        shell.submit(tab, NEWS).await;
        // Typed, or pasted, into the address field: theirs, as they gave it.
        shell.submit(tab, SHOP_FOLLOWED).await;
        assert_eq!(loads(&shell), [NEWS, SHOP_FOLLOWED]);
        assert_eq!(
            shell.window(subscription).tab.unwrap().address.unwrap().url,
            SHOP_FOLLOWED
        );
    });
}

#[test]
fn nothing_is_cleaned_where_guard_is_off() {
    use GuardSwitch::{Off, On, Unspecified};
    run(async {
        let mut shell = FakeShell::fake();
        web(&mut shell);
        let (window, tab, subscription) = shell.open_window().await;
        shell.submit(tab, NEWS).await;
        let home = shell.window(subscription).space_id;

        // Off everywhere: neither from outside nor from a page.
        set_guard(&mut shell, set_guard::Of::Everywhere(true), Off).await;
        from_outside(&mut shell, window, SHOP_FOLLOWED).await;
        assert_eq!(loads(&shell).last().unwrap(), SHOP_FOLLOWED);
        shell.activate_tab(tab).await;
        open_link(&mut shell, subscription, SHOP_FOLLOWED).await;
        assert_eq!(loads(&shell).last().unwrap(), SHOP_FOLLOWED);
        set_guard(&mut shell, set_guard::Of::Everywhere(true), On).await;

        // Off for the Space the window shows: the same.
        set_guard(&mut shell, set_guard::Of::SpaceId(home), Off).await;
        from_outside(&mut shell, window, SHOP_FOLLOWED).await;
        assert_eq!(loads(&shell).last().unwrap(), SHOP_FOLLOWED);
        set_guard(&mut shell, set_guard::Of::SpaceId(home), Unspecified).await;

        // Off for the site of the page that has the link: its links are not cleaned; an
        // address from outside is of no page, and is.
        shell.activate_tab(tab).await;
        set_guard(&mut shell, set_guard::Of::TabId(tab), Off).await;
        open_link(&mut shell, subscription, SHOP_FOLLOWED).await;
        assert_eq!(loads(&shell).last().unwrap(), SHOP_FOLLOWED);
        shell.activate_tab(tab).await;
        from_outside(&mut shell, window, SHOP_FOLLOWED).await;
        assert_eq!(loads(&shell).last().unwrap(), SHOP_CLEAN);
        // And on again for the site: its links are cleaned.
        shell.activate_tab(tab).await;
        set_guard(&mut shell, set_guard::Of::TabId(tab), Unspecified).await;
        open_link(&mut shell, subscription, SHOP_FOLLOWED).await;
        assert_eq!(loads(&shell).last().unwrap(), SHOP_CLEAN);
    });
}

#[test]
fn a_link_is_copied_clean_whatever_site_it_leads_to_and_whatever_guard_says() {
    use GuardSwitch::{Off, On};
    const NEWS_OWN_CLEAN: &str = "https://www.example.com/other?id=7";
    run(async {
        let mut shell = FakeShell::fake();
        web(&mut shell);
        // With no window at all: it is a question about an address.
        assert_eq!(copied_clean(&mut shell, SHOP_FOLLOWED).await, SHOP_CLEAN);

        let (window, tab, subscription) = shell.open_window().await;
        shell.submit(tab, NEWS).await;
        // To another site, and within the page's own: what is copied is for
        // somewhere else.
        assert_eq!(copied_clean(&mut shell, SHOP_FOLLOWED).await, SHOP_CLEAN);
        assert_eq!(
            copied_clean(&mut shell, NEWS_OWN_FOLLOWED).await,
            NEWS_OWN_CLEAN
        );
        // What comes after the query stays, and a query left empty goes.
        assert_eq!(
            copied_clean(
                &mut shell,
                "https://shop.example.org/item?utm_source=mail&id=7&fbclid=AbC123#part"
            )
            .await,
            "https://shop.example.org/item?id=7#part"
        );
        assert_eq!(
            copied_clean(
                &mut shell,
                "http://shop.example.org/item?UTM_Source=mail#part"
            )
            .await,
            "http://shop.example.org/item#part"
        );

        // Where Guard is off, for the page's site or everywhere: it is asked
        // for by name, and is clean all the same.
        set_guard(&mut shell, set_guard::Of::TabId(tab), Off).await;
        assert_eq!(copied_clean(&mut shell, SHOP_FOLLOWED).await, SHOP_CLEAN);
        assert_eq!(
            copied_clean(&mut shell, NEWS_OWN_FOLLOWED).await,
            NEWS_OWN_CLEAN
        );
        set_guard(&mut shell, set_guard::Of::Everywhere(true), Off).await;
        assert_eq!(copied_clean(&mut shell, SHOP_FOLLOWED).await, SHOP_CLEAN);
        set_guard(&mut shell, set_guard::Of::Everywhere(true), On).await;

        // Asking loads nothing, shows nothing and keeps nothing: the page in
        // front is the one that was, and history has that page alone.
        assert_eq!(loads(&shell), [NEWS]);
        assert_eq!(
            shell.window(subscription).tab.unwrap().address.unwrap().url,
            NEWS
        );
        let answer = shell
            .request(request::Kind::QueryHistory(QueryHistory {
                window_id: window,
                limit: 10,
                ..QueryHistory::default()
            }))
            .await;
        let response::Kind::HistoryPage(history) = answer else {
            panic!("history, not {answer:?}");
        };
        let visited: Vec<&str> = history
            .entries
            .iter()
            .map(|entry| entry.url.as_str())
            .collect();
        assert_eq!(visited, [NEWS]);
    });
}

#[test]
fn a_link_with_nothing_to_take_out_is_copied_as_it_was_given() {
    run(async {
        let mut shell = FakeShell::fake();
        // An address of the web with nothing the list names: to the letter,
        // and not as the core would write it.
        // An address that is none of the web's, whatever it has that looks
        // like the list's: a link that writes a letter, a script, a file.
        // And what is no address at all.
        for given in [
            "https://shop.example.org/item?id=42&colour=sea%20green",
            "HTTPS://Shop.Example.ORG/Item?ID=42#Part",
            "https://shop.example.org",
            "https://shop.example.org/utm_source=mail/gclid?source=utm_source&mutm_source=1",
            "https://shop.example.org/item#utm_source=mail",
            "mailto:ada@example.com?subject=hello&utm_source=mail",
            "javascript:void(0)?utm_source=mail",
            "ftp://files.example.com/a?utm_source=mail",
            "file:///tmp/a?fbclid=1",
            "/item?utm_source=mail",
            "shop.example.org/item?utm_source=mail",
            "not an address",
            "",
        ] {
            assert_eq!(copied_clean(&mut shell, given).await, given, "{given}");
        }
        assert!(shell.host_requests.is_empty(), "{:?}", shell.host_requests);
    });
}
