//! Text another app shared with WebTiger (107), through the contract,
//! against the scripted engine: the first address of the web among its
//! words opens as a link from another app does (031), with the link rules,
//! Guard's cleaning and the Quick window; with none, the text is searched
//! for as another app's words are (028); and nothing of it ever opens in a
//! private window. No search is made: the engine here is a script.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test's helpers fail the test the way its assertions do"
)]

use wt_core::SEARCHED_LENGTH;
use wt_proto::v1::{
    AddLinkRule, CreateSpace, LinkRuleHow, OpenShared, SwitchSpace, TabView, host_request, request,
    response,
};
use wt_testkit::{FakeShell, run};

/// Where the engine that stands in sends a search for "tigers in the wild".
const TIGERS: &str = "https://duckduckgo.com/?q=tigers+in+the+wild";
const STORY: &str = "https://news.example.com/story?id=7";
const BOARD: &str = "https://tracker.example.net/board/7";
const SHOP_FOLLOWED: &str = "https://shop.example.org/item?utm_source=news&id=42&fbclid=AbC123";
const SHOP_CLEAN: &str = "https://shop.example.org/item?id=42";

/// The ids of the window's tabs, in the order they stand.
fn ids(shell: &FakeShell, subscription: u64) -> Vec<u64> {
    shell
        .window(subscription)
        .tabs
        .iter()
        .map(|tab| tab.tab_id)
        .collect()
}

/// The tab in front, whole.
fn front(shell: &FakeShell, subscription: u64) -> TabView {
    shell.window(subscription).tab.expect("a window has a tab")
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

/// The shell hands the core what another app shared, as it was given,
/// saying whether it draws a Quick window.
async fn share(shell: &mut FakeShell, window: u64, text: &str, quick: bool) -> response::Kind {
    shell
        .request(request::Kind::OpenShared(OpenShared {
            window_id: window,
            text: text.to_owned(),
            draws_quick_window: quick,
        }))
        .await
}

fn error_code(answer: response::Kind) -> String {
    match answer {
        response::Kind::Error(error) => error.code,
        other => panic!("expected an error, got {other:?}"),
    }
}

/// A window with two tabs: example.com in front, and a tab after it.
/// The window, its subscription, and the two tabs.
async fn a_window(shell: &mut FakeShell) -> (u64, u64, u64, u64) {
    for (url, title) in [
        ("https://example.com/", "Example"),
        ("https://example.org/", "Another Place"),
        (TIGERS, "tigers in the wild at DuckDuckGo"),
        (STORY, "A Story"),
        (BOARD, "The Board"),
        (SHOP_CLEAN, "Shop"),
    ] {
        shell.engine.page(url, title);
    }
    let (window, first, subscription) = shell.open_window().await;
    shell.submit(first, "example.com").await;
    let second = shell.open_tab(window, "example.org").await;
    shell.activate_tab(first).await;
    (window, subscription, first, second)
}

/// A Space with logins of its own, which no window shows: its id.
async fn space(shell: &mut FakeShell, name: &str) -> u64 {
    match shell
        .request(request::Kind::CreateSpace(CreateSpace {
            name: name.to_owned(),
            share_logins_with: 0,
            colour: String::new(),
            icon: String::new(),
        }))
        .await
    {
        response::Kind::SpaceCreated(made) => made.space_id,
        other => panic!("CreateSpace answers SpaceCreated, not {other:?}"),
    }
}

async fn show(shell: &mut FakeShell, window: u64, space: u64) {
    let answer = shell
        .request(request::Kind::SwitchSpace(SwitchSpace {
            window_id: window,
            space_id: space,
        }))
        .await;
    assert!(matches!(answer, response::Kind::Ack(_)), "{answer:?}");
}

#[test]
fn the_first_address_of_the_web_among_the_words_opens_in_a_new_tab_in_front_as_a_link_would() {
    run(async {
        let mut shell = FakeShell::fake();
        let (window, subscription, first, second) = a_window(&mut shell).await;
        let before = front(&shell, subscription);
        let loaded = loads(&shell).len();

        // A headline, the address of its story with a stop after it, and a
        // line the other app adds, with another address in it.
        let shared = format!(
            "A story worth reading\n{STORY}.\nAlso https://example.org/ (shared from an app)"
        );
        let answer = share(&mut shell, window, &shared, false).await;

        // A third tab, after the one that was in front, in front, sent to
        // the story: only the first address, and nothing of the rest.
        let response::Kind::TabOpened(opened) = answer else {
            panic!("expected the tab that opened, got {answer:?}");
        };
        assert_eq!(ids(&shell, subscription), [first, opened.tab_id, second]);
        assert_eq!(loads(&shell)[loaded..], [STORY.to_owned()]);
        let new = front(&shell, subscription);
        assert_eq!(new.tab_id, opened.tab_id);
        assert_eq!(new.title, "A Story");
        assert_eq!(new.address.clone().unwrap().url, STORY);
        assert_eq!(new.login_set_id, before.login_set_id);

        // The tab that was in front is as it was, behind.
        shell.activate_tab(first).await;
        assert_eq!(front(&shell, subscription), before);
    });
}

#[test]
fn the_address_is_cleaned_ruled_and_put_in_a_quick_window_as_a_link_from_another_app_is() {
    run(async {
        let mut shell = FakeShell::fake();
        let (window, subscription, _, _) = a_window(&mut shell).await;
        let home = shell.window(subscription).space_id;

        // What is there to follow the click is taken out, Guard being on
        // (068): what is loaded and shown is the address without it.
        let loaded = loads(&shell).len();
        let answer = share(
            &mut shell,
            window,
            &format!("Look at this {SHOP_FOLLOWED}"),
            false,
        )
        .await;
        assert!(matches!(answer, response::Kind::TabOpened(_)), "{answer:?}");
        assert_eq!(loads(&shell)[loaded..], [SHOP_CLEAN.to_owned()]);
        assert_eq!(front(&shell, subscription).address.unwrap().url, SHOP_CLEAN);

        // A link rule names the Space it opens in (087), which the window
        // then shows; a Quick window or not.
        let work = space(&mut shell, "Work").await;
        let added = shell
            .request(request::Kind::AddLinkRule(AddLinkRule {
                pattern: "tracker.example.net".to_owned(),
                how: LinkRuleHow::Contains.into(),
                space_id: work,
            }))
            .await;
        assert!(
            matches!(added, response::Kind::LinkRuleAdded(_)),
            "{added:?}"
        );
        for quick in [false, true] {
            show(&mut shell, window, home).await;
            let answer = share(&mut shell, window, &format!("The board: <{BOARD}>"), quick).await;
            assert!(matches!(answer, response::Kind::TabOpened(_)), "{answer:?}");
            assert_eq!(shell.window(subscription).space_id, work);
            assert_eq!(front(&shell, subscription).address.unwrap().url, BOARD);
        }

        // Where the shell draws a Quick window and no rule names a Space, it
        // opens in one (101), and the window is as it was.
        show(&mut shell, window, home).await;
        let tabs = ids(&shell, subscription);
        let answer = share(&mut shell, window, &format!("({STORY})"), true).await;
        let response::Kind::QuickWindowOpened(quick) = answer else {
            panic!("expected a Quick window, got {answer:?}");
        };
        assert_ne!(quick.window_id, window);
        assert_eq!(loads(&shell).last().map(String::as_str), Some(STORY));
        assert_eq!(ids(&shell, subscription), tabs);
        assert_eq!(shell.window(subscription).space_id, home);
    });
}

#[test]
fn text_with_no_whole_address_of_the_web_is_searched_for_whatever_it_looks_like() {
    run(async {
        let mut shell = FakeShell::fake();
        let (window, subscription, first, second) = a_window(&mut shell).await;
        let loaded = loads(&shell).len();

        // In a new tab in front, after the tab that was in front, at the
        // chosen engine: a Quick window is for an address, not a search.
        let answer = share(&mut shell, window, "tigers in the wild", true).await;
        let response::Kind::TabOpened(opened) = answer else {
            panic!("expected the tab that opened, got {answer:?}");
        };
        assert_eq!(ids(&shell, subscription), [first, opened.tab_id, second]);
        assert_eq!(loads(&shell)[loaded..], [TIGERS.to_owned()]);
        let new = front(&shell, subscription);
        assert_eq!(new.tab_id, opened.tab_id);
        assert_eq!(new.address.unwrap().url, TIGERS);

        // What is not a whole address of the web is a word: a host, a path
        // without a scheme, and what would be run if anything ran it, are
        // each searched for, and sent nowhere else.
        let looks_like = [
            "example.org",
            "www.example.org/page",
            "news.example.com/story?id=7",
            "https:// example.org",
            "javascript:alert(document.cookie)",
            "file:///etc/passwd",
            "data:text/html,<script>alert(1)</script>",
            "ftp://files.example.com/a",
            "intent://scan/#Intent;scheme=zxing;end",
            "mailto:somebody@example.com",
            "about:blank",
        ];
        for text in looks_like {
            let answer = share(&mut shell, window, text, false).await;

            assert!(matches!(answer, response::Kind::TabOpened(_)), "{text}");
            let loaded = loads(&shell).last().cloned().unwrap();
            assert!(
                loaded.starts_with("https://duckduckgo.com/?q="),
                "{text} was sent to {loaded}"
            );
            let shown = front(&shell, subscription).address.unwrap();
            assert_eq!(shown.host, "duckduckgo.com", "{text}");
        }
        // Nothing but searches was loaded since the first.
        let since: Vec<String> = loads(&shell).into_iter().skip(loaded + 1).collect();
        assert_eq!(since.len(), looks_like.len());
        assert!(
            since
                .iter()
                .all(|url| url.starts_with("https://duckduckgo.com/?q="))
        );
    });
}

#[test]
fn the_words_are_tidied_and_cut_and_no_words_and_no_window_are_refused() {
    run(async {
        let mut shell = FakeShell::fake();
        let (window, subscription, _, _) = a_window(&mut shell).await;

        share(&mut shell, window, "  tigers \n in\tthe   wild \r\n", false).await;
        assert_eq!(loads(&shell).last().map(String::as_str), Some(TIGERS));
        let long = "w".repeat(SEARCHED_LENGTH + 250);
        share(&mut shell, window, &long, false).await;
        let expected = format!("https://duckduckgo.com/?q={}", "w".repeat(SEARCHED_LENGTH));
        assert_eq!(loads(&shell).last(), Some(&expected));

        let tabs = ids(&shell, subscription);
        let before = front(&shell, subscription);
        let loaded = loads(&shell).len();
        for nothing in ["", " ", " \n\t \r\n "] {
            assert_eq!(
                error_code(share(&mut shell, window, nothing, false).await),
                "search.no_words"
            );
        }
        // A window that is not there is said first, whatever the text.
        let with_address = format!("see {STORY}");
        for (text, quick) in [
            ("tigers", false),
            ("", false),
            (with_address.as_str(), false),
            (with_address.as_str(), true),
        ] {
            assert_eq!(
                error_code(share(&mut shell, window + 999, text, quick).await),
                "window.unknown",
                "{text:?}"
            );
        }

        assert_eq!(ids(&shell, subscription), tabs);
        assert_eq!(front(&shell, subscription), before);
        assert_eq!(loads(&shell).len(), loaded, "nothing was loaded");
    });
}

#[test]
fn nothing_shared_opens_in_a_private_window() {
    run(async {
        let mut shell = FakeShell::fake();
        a_window(&mut shell).await;
        let (private, _, private_seen) = shell.open_private_window().await;
        let tabs = ids(&shell, private_seen);
        let loaded = loads(&shell).len();

        // What comes from outside the browser never opens in it (037): an
        // address, in a tab or a Quick window, or words.
        let with_address = format!("see {STORY}");
        for (text, quick) in [
            (with_address.as_str(), false),
            (with_address.as_str(), true),
            ("tigers in the wild", false),
            ("tigers in the wild", true),
        ] {
            assert_eq!(
                error_code(share(&mut shell, private, text, quick).await),
                "window.private",
                "{text:?}"
            );
        }
        assert_eq!(ids(&shell, private_seen), tabs, "no tab was opened there");
        assert_eq!(loads(&shell).len(), loaded, "and nothing was loaded");
    });
}
