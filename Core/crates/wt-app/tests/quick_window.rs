//! The Quick window (101), through the contract, against the scripted
//! engine: an address from another app that no link rule sends to a Space
//! opens in a window of the core's with one tab, in the logins of the Space
//! the window it was handed to shows, and that window is as it was. Its tab
//! is in no list and kept nowhere; what its page opens is a Quick window of
//! its own; it is moved into its Space, or closed by the person, by its page
//! or with its Space, and its subscribers are told when the core closes it.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test's helpers fail the test the way its assertions do"
)]

use std::path::Path;

use wt_proto::v1::{
    AddLinkRule, CloseWindow, CreateSpace, DeleteSpace, FindInPage, LinkRuleHow, MoveQuickWindow,
    NavigationCommand, OpenAddress, OpenTab, OpenWindow, QueryHistory, Subscribe, SuggestAddresses,
    SwitchSpace, TabCommand, Undo, WindowSnapshot, WindowTopic, ZoomChange, ZoomPage, host_request,
    request, response, subscribe,
};
use wt_testkit::{FakeEngine, FakeShell, run};

const MAIL: &str = "https://mail.example.com/";
const NEWS: &str = "https://news.example.net/story?id=7";
const SHOP: &str = "https://shop.example.org/order";
const BANK: &str = "https://bank.example.com/statement";
const HELP: &str = "https://help.example.net/";
const SIGN_IN: &str = "https://accounts.example.org/sign-in";
const MAPS: &str = "https://maps.example.org/route";

fn web(shell: &mut FakeShell) {
    for (url, title) in [
        (MAIL, "Mail"),
        (NEWS, "A Story"),
        (SHOP, "Your Order"),
        (BANK, "Statement"),
        (HELP, "Help"),
        (SIGN_IN, "Sign In"),
    ] {
        shell.engine.page(url, title);
    }
}

/// A window whose one tab shows Mail: the window, its tab, its subscription.
async fn a_window(shell: &mut FakeShell) -> (u64, u64, u64) {
    let (window, tab, subscription) = shell.open_window().await;
    shell.submit(tab, MAIL).await;
    (window, tab, subscription)
}

/// The shell hands the core an address from another app, saying it draws a
/// Quick window (or not).
async fn handed(shell: &mut FakeShell, window: u64, url: &str, quick: bool) -> response::Kind {
    shell
        .request(request::Kind::OpenAddress(OpenAddress {
            window_id: window,
            url: url.to_owned(),
            draws_quick_window: quick,
        }))
        .await
}

/// The Quick window an address opened in: its window and its tab.
async fn quick(shell: &mut FakeShell, window: u64, url: &str) -> (u64, u64) {
    let answer = handed(shell, window, url, true).await;
    let response::Kind::QuickWindowOpened(opened) = answer else {
        panic!("a Quick window, not {answer:?}");
    };
    (opened.window_id, opened.tab_id)
}

/// Subscribes to a window, as a shell that draws it does: the subscription.
async fn subscribe_to(shell: &mut FakeShell, window: u64) -> u64 {
    let answer = shell
        .request(request::Kind::Subscribe(Subscribe {
            topic: Some(subscribe::Topic::Window(WindowTopic { window_id: window })),
        }))
        .await;
    let response::Kind::Subscribed(subscribed) = answer else {
        panic!("subscribed, not {answer:?}");
    };
    subscribed.subscription_id
}

/// The ids of a window's tabs, in the order they stand.
fn ids(shell: &FakeShell, subscription: u64) -> Vec<u64> {
    shell
        .window(subscription)
        .tabs
        .iter()
        .map(|tab| tab.tab_id)
        .collect()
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

/// The web views the core has asked the shell to destroy, in order.
fn destroyed(shell: &FakeShell) -> Vec<u64> {
    shell
        .host_requests
        .iter()
        .filter_map(|request| match request {
            host_request::Kind::WebViewDestroy(destroy) => Some(destroy.web_view_id),
            _ => None,
        })
        .collect()
}

/// Whether each load of `url` the core asked for was asked as a page's
/// (072): `false` for the person's own.
fn as_a_page(shell: &FakeShell, url: &str) -> Vec<bool> {
    shell
        .host_requests
        .iter()
        .filter_map(|request| match request {
            host_request::Kind::WebViewLoad(load) if load.url == url => Some(load.as_a_page),
            _ => None,
        })
        .collect()
}

/// The web views the core has asked the shell to make, in order.
fn created(shell: &FakeShell) -> Vec<u64> {
    shell
        .host_requests
        .iter()
        .filter_map(|request| match request {
            host_request::Kind::WebViewCreate(create) => Some(create.web_view_id),
            _ => None,
        })
        .collect()
}

/// A link of a Quick window's page, the person asked for in a tab of its
/// own, which no shell has drawn: the Quick window it opened in, and that
/// window's web view.
async fn opened_undrawn(shell: &mut FakeShell, shown: u64, url: &str) -> (u64, u64) {
    let view = shell.window(shown).tab.unwrap().web_view_id;
    shell.report(FakeEngine::link_open_requested(view, url, false, true));
    shell.settle().await;
    let opened = shell.window(shown).opened_windows;
    assert_eq!(opened.len(), 1);
    (opened[0], *created(shell).last().unwrap())
}

fn error_code(answer: &response::Kind) -> String {
    match answer {
        response::Kind::Error(error) => error.code.clone(),
        other => panic!("expected an error, got {other:?}"),
    }
}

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
    let answer = shell
        .request(request::Kind::SwitchSpace(SwitchSpace {
            window_id: window,
            space_id: space,
        }))
        .await;
    assert!(matches!(answer, response::Kind::Ack(_)), "{answer:?}");
}

async fn move_in(shell: &mut FakeShell, quick: u64) -> response::Kind {
    shell
        .request(request::Kind::MoveQuickWindow(MoveQuickWindow {
            window_id: quick,
        }))
        .await
}

/// The window a Quick window's tab went to, as the answer names it.
async fn moved_to(shell: &mut FakeShell, quick: u64) -> u64 {
    let answer = move_in(shell, quick).await;
    let response::Kind::QuickWindowMoved(moved) = answer else {
        panic!("where it went, not {answer:?}");
    };
    moved.window_id
}

/// Whether a subscription's last word is that the core closed its window.
fn said_closed(shell: &FakeShell, subscription: u64) -> bool {
    let last = shell.window(subscription);
    last.closed
        && last
            == WindowSnapshot {
                window_id: last.window_id,
                closed: true,
                ..WindowSnapshot::default()
            }
}

#[test]
fn an_address_from_outside_that_no_rule_sends_to_a_space_opens_in_a_quick_window() {
    run(async {
        let mut shell = FakeShell::fake();
        web(&mut shell);
        let (window, mail, subscription) = a_window(&mut shell).await;
        let before = shell.window(subscription);

        let (quick, tab) = quick(&mut shell, window, NEWS).await;
        let shown = subscribe_to(&mut shell, quick).await;

        // A window of its own, with one tab, which loaded the address as it
        // was given: the person's own address, in the field from the start.
        assert_ne!(quick, window);
        assert_eq!(loads(&shell).last().map(String::as_str), Some(NEWS));
        assert_eq!(
            as_a_page(&shell, NEWS),
            [false],
            "the person's own, not a page's load"
        );
        let said = shell.window(shown);
        assert!(said.quick_window);
        assert!(!said.closed);
        let front = said.tab.clone().unwrap();
        assert_eq!(front.tab_id, tab);
        assert_eq!(front.title, "A Story");
        assert_eq!(front.address.clone().unwrap().url, NEWS);
        assert_eq!(
            said.tabs.iter().map(|tab| tab.tab_id).collect::<Vec<_>>(),
            [tab]
        );
        assert_eq!(said.row_tabs, 1);
        // In the logins of the Space the window showed, which it names.
        assert_eq!(said.space_id, before.space_id);
        assert_eq!(said.space_name, before.space_name);
        assert_eq!(front.login_set_id, before.tab.clone().unwrap().login_set_id);
        assert!(said.opened_windows.is_empty());
        assert!(said.preview.is_none());

        // The window it was handed to is as it was: no tab added, the same
        // tab in front, the same Space.
        let after = shell.window(subscription);
        assert_eq!(ids(&shell, subscription), [mail]);
        assert_eq!(after.tab.unwrap().tab_id, mail);
        assert_eq!(after.space_id, before.space_id);
    });
}

#[test]
fn a_rule_sends_it_to_its_space_and_a_shell_that_draws_no_quick_window_has_a_tab_as_before() {
    run(async {
        let mut shell = FakeShell::fake();
        web(&mut shell);
        let (window, mail, subscription) = a_window(&mut shell).await;
        let money = make_space(&mut shell, "Money").await;
        let ruled = shell
            .request(request::Kind::AddLinkRule(AddLinkRule {
                pattern: "bank.example.com".to_owned(),
                how: LinkRuleHow::Contains.into(),
                space_id: money,
            }))
            .await;
        assert!(
            matches!(ruled, response::Kind::LinkRuleAdded(_)),
            "{ruled:?}"
        );

        // A rule's address: the window shows the rule's Space, with the
        // address in a new tab in front, and no Quick window.
        let answer = handed(&mut shell, window, BANK, true).await;
        let response::Kind::TabOpened(banked) = answer else {
            panic!("a tab, not {answer:?}");
        };
        let said = shell.window(subscription);
        assert_eq!(said.space_id, money);
        assert_eq!(said.tab.unwrap().tab_id, banked.tab_id);

        // A shell that draws no Quick window: a tab after the tab in front,
        // in front, as before.
        let home = make_space(&mut shell, "Home").await;
        show(&mut shell, window, home).await;
        let first = shell.window(subscription).tab.unwrap().tab_id;
        let answer = handed(&mut shell, window, NEWS, false).await;
        let response::Kind::TabOpened(opened) = answer else {
            panic!("a tab, not {answer:?}");
        };
        assert_eq!(ids(&shell, subscription), [first, opened.tab_id]);
        assert_ne!(first, mail);
    });
}

#[test]
fn what_cannot_open_in_a_tab_from_outside_cannot_open_in_a_quick_window_either() {
    run(async {
        let mut shell = FakeShell::fake();
        web(&mut shell);
        let (window, _, _) = a_window(&mut shell).await;
        let loaded = loads(&shell).len();

        for not_the_webs in [
            "",
            "news.example.net",
            "javascript:alert(1)",
            "file:///etc/passwd",
            "mailto:a@example.com",
        ] {
            let answer = handed(&mut shell, window, not_the_webs, true).await;
            assert_eq!(error_code(&answer), "address.not_web", "{not_the_webs}");
        }
        assert_eq!(
            error_code(&handed(&mut shell, window + 1000, NEWS, true).await),
            "window.unknown"
        );
        let (private, _, _) = shell.open_private_window().await;
        assert_eq!(
            error_code(&handed(&mut shell, private, NEWS, true).await),
            "window.private"
        );
        assert_eq!(loads(&shell).len(), loaded, "nothing was loaded");
    });
}

#[test]
fn what_follows_a_click_is_taken_off_as_from_any_address_from_outside() {
    run(async {
        let mut shell = FakeShell::fake();
        web(&mut shell);
        let followed = "https://shop.example.org/order?utm_source=mail&fbclid=AbC";
        let (window, _, _) = a_window(&mut shell).await;
        let (quick, _) = quick(&mut shell, window, followed).await;
        let shown = subscribe_to(&mut shell, quick).await;
        assert_eq!(loads(&shell).last().map(String::as_str), Some(SHOP));
        assert_eq!(shell.window(shown).tab.unwrap().address.unwrap().url, SHOP);
    });
}

#[test]
fn its_tab_is_in_no_list_kept_as_no_site_never_asleep_and_acted_on_by_its_id() {
    run(async {
        let mut shell = FakeShell::fake();
        web(&mut shell);
        let (window, mail, subscription) = a_window(&mut shell).await;
        let (quick, tab) = quick(&mut shell, window, NEWS).await;
        let shown = subscribe_to(&mut shell, quick).await;

        // Not a Site, and in no window's row.
        assert_eq!(error_code(&shell.keep_tab(tab).await), "tab.unknown");
        assert_eq!(ids(&shell, subscription), [mail]);
        // Nor among the open tabs the command bar offers (038): its page's
        // words find no tab in the window it was handed to.
        let offered = shell
            .request(request::Kind::SuggestAddresses(SuggestAddresses {
                window_id: window,
                text: "story".to_owned(),
                ..SuggestAddresses::default()
            }))
            .await;
        let response::Kind::AddressSuggestions(offered) = offered else {
            panic!("SuggestAddresses answers AddressSuggestions, not {offered:?}");
        };
        assert!(
            offered.suggestions.iter().all(|row| row.tab_id != tab),
            "{offered:?}"
        );
        // A request that needs a row: none.
        let opened = shell
            .request(request::Kind::OpenTab(OpenTab {
                window_id: quick,
                ..OpenTab::default()
            }))
            .await;
        assert_eq!(error_code(&opened), "window.unknown");
        let switched = shell
            .request(request::Kind::SwitchSpace(SwitchSpace {
                window_id: quick,
                space_id: shell.window(subscription).space_id,
            }))
            .await;
        assert_eq!(error_code(&switched), "window.unknown");
        let undone = shell
            .request(request::Kind::Undo(Undo { window_id: quick }))
            .await;
        assert_eq!(error_code(&undone), "window.unknown");
        // Nor is an address from outside handed to it: that is a window's
        // with a row.
        assert_eq!(
            error_code(&handed(&mut shell, quick, SHOP, true).await),
            "window.unknown"
        );
        assert_eq!(
            error_code(&handed(&mut shell, quick, SHOP, false).await),
            "window.unknown"
        );
        assert!(shell.window(shown).quick_window);
        assert_eq!(ids(&shell, shown), [tab]);

        // Reload, zoom and Find, by its tab.
        let reload = shell
            .request(request::Kind::TabCommand(TabCommand {
                tab_id: tab,
                command: NavigationCommand::Reload.into(),
            }))
            .await;
        assert!(matches!(reload, response::Kind::Ack(_)), "{reload:?}");
        let zoomed = shell
            .request(request::Kind::ZoomPage(ZoomPage {
                tab_id: tab,
                change: ZoomChange::In.into(),
            }))
            .await;
        assert!(!matches!(zoomed, response::Kind::Error(_)), "{zoomed:?}");
        assert!(shell.window(shown).tab.unwrap().zoom.unwrap().percent > 100);
        let found = shell
            .request(request::Kind::FindInPage(FindInPage {
                tab_id: tab,
                text: "story".to_owned(),
                ..FindInPage::default()
            }))
            .await;
        assert!(!matches!(found, response::Kind::Error(_)), "{found:?}");

        // Out of sight for hours, the tab behind it sleeps; the Quick
        // window's, in sight, does not.
        let mail_view = shell.window(subscription).tab.unwrap().web_view_id;
        let quick_view = shell.window(shown).tab.unwrap().web_view_id;
        let help = shell.open_tab(window, HELP).await;
        assert_ne!(help, mail);
        for _ in 0..61 {
            shell.a_minute_passes().await;
        }
        assert!(
            destroyed(&shell).contains(&mail_view),
            "the tab out of sight slept"
        );
        assert!(
            !destroyed(&shell).contains(&quick_view),
            "the Quick window's did not"
        );
        assert!(!shell.window(shown).tabs[0].asleep);
    });
}

#[test]
fn moved_in_it_is_a_tab_of_its_space_after_the_tab_in_front_alive_and_the_quick_window_is_closed() {
    run(async {
        let mut shell = FakeShell::fake();
        web(&mut shell);
        let (window, mail, subscription) = a_window(&mut shell).await;
        let help = shell.open_tab(window, HELP).await;
        shell.activate_tab(mail).await;
        let (quick, tab) = quick(&mut shell, window, NEWS).await;
        let shown = subscribe_to(&mut shell, quick).await;
        let view = shell.window(shown).tab.unwrap().web_view_id;
        let loaded = loads(&shell).len();

        assert_eq!(moved_to(&mut shell, quick).await, window);
        // After the tab that was in front, in front, with its page: nothing
        // was loaded again, and its web view is the one it had.
        assert_eq!(ids(&shell, subscription), [mail, tab, help]);
        let front = shell.window(subscription).tab.unwrap();
        assert_eq!(front.tab_id, tab);
        assert_eq!(front.web_view_id, view);
        assert_eq!(front.title, "A Story");
        assert_eq!(loads(&shell).len(), loaded);
        assert!(!destroyed(&shell).contains(&view));
        // The Quick window is closed, and said to be, last.
        assert!(said_closed(&shell, shown));
        assert_eq!(
            error_code(&move_in(&mut shell, quick).await),
            "window.unknown"
        );
        assert_eq!(
            error_code(&move_in(&mut shell, window).await),
            "window.unknown"
        );
        // A tab now: it may be kept as a Site.
        assert!(matches!(shell.keep_tab(tab).await, response::Kind::Ack(_)));
    });
}

#[test]
fn moved_in_where_the_window_shows_another_space_that_window_shows_its_own_again() {
    run(async {
        let mut shell = FakeShell::fake();
        web(&mut shell);
        let (window, mail, subscription) = a_window(&mut shell).await;
        let home = shell.window(subscription).space_id;
        let (quick, tab) = quick(&mut shell, window, NEWS).await;
        let work = make_space(&mut shell, "Work").await;
        show(&mut shell, window, work).await;

        assert_eq!(moved_to(&mut shell, quick).await, window);
        let said = shell.window(subscription);
        assert_eq!(said.space_id, home);
        assert_eq!(ids(&shell, subscription), [mail, tab]);
        assert_eq!(said.tab.unwrap().tab_id, tab);
    });
}

#[test]
fn moved_in_it_goes_to_the_window_it_came_from_then_to_the_first_and_with_none_to_a_window_opened_with_it()
 {
    run(async {
        let mut shell = FakeShell::fake();
        web(&mut shell);
        let (first, _, first_subscription) = a_window(&mut shell).await;
        let (second, _, second_subscription) = a_window(&mut shell).await;
        let (quick_one, one) = quick(&mut shell, second, NEWS).await;
        let (quick_two, two) = quick(&mut shell, second, SHOP).await;
        let shown_two = subscribe_to(&mut shell, quick_two).await;

        // The window it was handed to, open still, though another is open
        // and came first.
        let (quick_zero, zero) = quick(&mut shell, second, HELP).await;
        assert_eq!(moved_to(&mut shell, quick_zero).await, second);
        assert_eq!(shell.window(second_subscription).tab.unwrap().tab_id, zero);

        // The window it was handed to has closed: the first that is open.
        let closed = shell
            .request(request::Kind::CloseWindow(CloseWindow {
                window_id: second,
            }))
            .await;
        assert!(matches!(closed, response::Kind::Ack(_)), "{closed:?}");
        assert_eq!(moved_to(&mut shell, quick_one).await, first);
        assert_eq!(shell.window(first_subscription).tab.unwrap().tab_id, one);

        // None open: the answer names none, and nothing has changed.
        let closed = shell
            .request(request::Kind::CloseWindow(CloseWindow { window_id: first }))
            .await;
        assert!(matches!(closed, response::Kind::Ack(_)), "{closed:?}");
        assert_eq!(moved_to(&mut shell, quick_two).await, 0);
        assert!(shell.window(shown_two).quick_window);
        assert!(!shell.window(shown_two).closed);
        // A window opened with its tab takes it, alive, and the Quick window
        // is closed.
        let view = shell.window(shown_two).tab.unwrap().web_view_id;
        let answer = shell
            .request(request::Kind::OpenWindow(OpenWindow {
                moved_tab_id: two,
                ..OpenWindow::default()
            }))
            .await;
        let response::Kind::WindowOpened(opened) = answer else {
            panic!("a window, not {answer:?}");
        };
        let new_subscription = subscribe_to(&mut shell, opened.window_id).await;
        let front = shell.window(new_subscription).tab.unwrap();
        assert_eq!(front.tab_id, two);
        assert_eq!(front.web_view_id, view);
        assert!(said_closed(&shell, shown_two));
    });
}

#[test]
fn what_its_page_opens_is_a_quick_window_of_its_own_said_until_a_shell_draws_it() {
    run(async {
        let mut shell = FakeShell::fake();
        web(&mut shell);
        let (window, mail, subscription) = a_window(&mut shell).await;
        let (quick, tab) = quick(&mut shell, window, NEWS).await;
        let shown = subscribe_to(&mut shell, quick).await;
        let view = shell.window(shown).tab.unwrap().web_view_id;

        // A link the person asked for in a tab of its own.
        shell.report(FakeEngine::link_open_requested(view, HELP, false, true));
        shell.settle().await;
        let opened = shell.window(shown).opened_windows;
        assert_eq!(opened.len(), 1);
        let helped = subscribe_to(&mut shell, opened[0]).await;
        shell.settle().await;
        assert!(
            shell.window(shown).opened_windows.is_empty(),
            "drawn, it is said no more"
        );
        let said = shell.window(helped);
        assert!(said.quick_window);
        assert_eq!(said.space_id, shell.window(shown).space_id);
        assert_eq!(loads(&shell).last().map(String::as_str), Some(HELP));
        assert_eq!(
            ids(&shell, subscription),
            [mail],
            "nothing in the window's row"
        );
        // Opened by a link the person asked for, not by a page: its page may
        // not close it.
        let helped_view = shell.window(helped).tab.unwrap().web_view_id;
        shell.report(FakeEngine::close_requested(helped_view));
        shell.settle().await;
        assert!(!shell.window(helped).closed);

        // A window its script opened: a Quick window with the engine's web
        // view, which its page may close, and then the core closes it.
        let (popup, report) = shell.engine.ask_for_window(view, SIGN_IN, true);
        shell.report(report);
        shell.settle().await;
        let opened = shell.window(shown).opened_windows;
        assert_eq!(opened.len(), 1);
        let signing = subscribe_to(&mut shell, opened[0]).await;
        assert_eq!(shell.window(signing).tab.unwrap().web_view_id, popup);
        shell.report(FakeEngine::close_requested(popup));
        shell.settle().await;
        assert!(said_closed(&shell, signing));
        assert!(destroyed(&shell).contains(&popup));
        // The Quick window that opened it is as it was.
        assert_eq!(shell.window(shown).tab.unwrap().tab_id, tab);
        assert!(!shell.window(shown).closed);

        // A page that was not opened by a page may not close itself.
        shell.report(FakeEngine::close_requested(view));
        shell.settle().await;
        assert!(!shell.window(shown).closed);
    });
}

#[test]
fn closed_by_the_person_its_page_is_gone_and_with_its_space_the_core_closes_it() {
    run(async {
        let mut shell = FakeShell::fake();
        web(&mut shell);
        let (window, _, subscription) = a_window(&mut shell).await;
        let (quick_one, _) = quick(&mut shell, window, NEWS).await;
        let shown_one = subscribe_to(&mut shell, quick_one).await;
        let view = shell.window(shown_one).tab.unwrap().web_view_id;
        let closed = shell
            .request(request::Kind::CloseWindow(CloseWindow {
                window_id: quick_one,
            }))
            .await;
        assert!(matches!(closed, response::Kind::Ack(_)), "{closed:?}");
        assert!(destroyed(&shell).contains(&view));
        assert!(
            !shell.window(shown_one).closed,
            "a window its shell closed is not told"
        );

        // A Space deleted with a Quick window of its own open.
        let work = make_space(&mut shell, "Work").await;
        show(&mut shell, window, work).await;
        let (quick_two, _) = quick(&mut shell, window, SHOP).await;
        let shown_two = subscribe_to(&mut shell, quick_two).await;
        let view = shell.window(shown_two).tab.unwrap().web_view_id;
        let logins = shell.engine.web_views[&view].login_set.clone();
        let deleted = shell
            .request(request::Kind::DeleteSpace(DeleteSpace { space_id: work }))
            .await;
        assert!(matches!(deleted, response::Kind::Ack(_)), "{deleted:?}");
        assert!(said_closed(&shell, shown_two));
        assert!(destroyed(&shell).contains(&view));
        assert_ne!(shell.window(subscription).space_id, work);
        // Its page went before the engine's store of the Space's logins was
        // asked to go: with no page of them left, it went.
        assert_eq!(shell.engine.login_set_deletes, [(logins, true)]);
    });
}

#[test]
fn what_its_page_opened_that_no_shell_has_drawn_goes_with_it_however_it_goes() {
    run(async {
        let mut shell = FakeShell::fake();
        web(&mut shell);
        let (window, _, _) = a_window(&mut shell).await;

        // Moved into its Space: what its page opened and no shell has drawn
        // is closed, its page gone, for nothing would ever close it. A link
        // to another site, loaded as a page's load is (072).
        let (moving, _) = quick(&mut shell, window, NEWS).await;
        let moving_shown = subscribe_to(&mut shell, moving).await;
        let (opened, view) = opened_undrawn(&mut shell, moving_shown, MAPS).await;
        assert_eq!(as_a_page(&shell, MAPS), [true], "a link to another site");
        assert_eq!(moved_to(&mut shell, moving).await, window);
        assert!(destroyed(&shell).contains(&view));
        assert_eq!(
            error_code(&move_in(&mut shell, opened).await),
            "window.unknown"
        );

        // Closed by the person: the same.
        let (closing, _) = quick(&mut shell, window, SHOP).await;
        let closing_shown = subscribe_to(&mut shell, closing).await;
        let (opened, view) = opened_undrawn(&mut shell, closing_shown, HELP).await;
        let closed = shell
            .request(request::Kind::CloseWindow(CloseWindow {
                window_id: closing,
            }))
            .await;
        assert!(matches!(closed, response::Kind::Ack(_)), "{closed:?}");
        assert!(destroyed(&shell).contains(&view));
        assert_eq!(
            error_code(&move_in(&mut shell, opened).await),
            "window.unknown"
        );

        // Its tab taken by a window opened with it: the same.
        let (taken, tab) = quick(&mut shell, window, BANK).await;
        let taken_shown = subscribe_to(&mut shell, taken).await;
        let (opened, view) = opened_undrawn(&mut shell, taken_shown, HELP).await;
        let answer = shell
            .request(request::Kind::OpenWindow(OpenWindow {
                moved_tab_id: tab,
                ..OpenWindow::default()
            }))
            .await;
        assert!(
            matches!(answer, response::Kind::WindowOpened(_)),
            "{answer:?}"
        );
        assert!(said_closed(&shell, taken_shown));
        assert!(destroyed(&shell).contains(&view));
        assert_eq!(
            error_code(&move_in(&mut shell, opened).await),
            "window.unknown"
        );
    });
}

fn live(folder: &Path) -> FakeShell {
    let mut shell = FakeShell::live(folder);
    web(&mut shell);
    shell
}

#[test]
fn nothing_of_it_is_kept_and_its_page_is_in_the_history() {
    run(async {
        let folder = tempfile::tempdir().unwrap();
        {
            let mut shell = live(folder.path());
            let (window, _, _) = a_window(&mut shell).await;
            let (quick, _) = quick(&mut shell, window, NEWS).await;
            subscribe_to(&mut shell, quick).await;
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
            assert!(history.entries.iter().any(|entry| entry.url == NEWS));
        }
        // Started again: the one window comes back, as it was, and none waits.
        let mut shell = live(folder.path());
        let answer = shell
            .request(request::Kind::OpenWindow(OpenWindow::default()))
            .await;
        let response::Kind::WindowOpened(opened) = answer else {
            panic!("a window, not {answer:?}");
        };
        assert_eq!(opened.kept_waiting, 0);
        let subscription = subscribe_to(&mut shell, opened.window_id).await;
        let said = shell.window(subscription);
        assert!(!said.quick_window);
        assert_eq!(said.tabs.len(), 1);
        assert_eq!(said.tabs[0].title, "Mail");
    });
}
