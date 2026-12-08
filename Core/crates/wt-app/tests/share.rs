//! Sharing a page with another app (106), through the contract, against the
//! scripted engine: what the window's snapshot says the page it shows would
//! be shared as, its address without what follows a click where Guard is on
//! for its site, and its title; and where it says nothing.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test's helpers fail the test the way its assertions do"
)]

use wt_proto::v1::{
    ActivateTab, ClosePreview, GuardSwitch, OpenAddress, SetGuard, SleepOthers, SplitTab,
    SubmitAddress, Subscribe, TabView, WindowTopic, request, response, set_guard, subscribe,
};
use wt_testkit::{FakeEngine, FakeShell, run};

const PAGE: &str = "https://www.example.com/";
const PAGE_ORIGIN: &str = "https://www.example.com";
const NEXT: &str = "https://www.example.com/next";
const ORDER: &str = "https://shop.example.com/orders/42?token=secret";
const UNTITLED: &str = "https://www.example.org/untitled";
const OTHER: &str = "https://news.example.net/";
const BROKEN: &str = "https://broken.example.com/";
const EXPIRED: &str = "https://expired.example.com/";
/// A page whose address carries what follows a click (068) among parts of
/// its own, and the same without it.
const FOLLOWED: &str =
    "https://shop.example.org/item?utm_source=news&id=42&fbclid=AbC123&colour=sea%20green&gclid=9";
const FOLLOWED_CLEAN: &str = "https://shop.example.org/item?id=42&colour=sea%20green";
/// One whose query is nothing else.
const ONLY_FOLLOWED: &str = "https://shop.example.org/sale?utm_campaign=winter";
const ONLY_FOLLOWED_CLEAN: &str = "https://shop.example.org/sale";

fn web(shell: &mut FakeShell) {
    for (url, title) in [
        (PAGE, "Example"),
        (NEXT, "Next"),
        (ORDER, "  Your order  "),
        (UNTITLED, ""),
        (OTHER, "News"),
        (FOLLOWED, "Sea green"),
        (FOLLOWED_CLEAN, "Sea green"),
        (ONLY_FOLLOWED, "Winter sale"),
    ] {
        shell.engine.page(url, title);
    }
    shell.engine.fail(BROKEN, "net.dns");
    shell
        .engine
        .untrusted(EXPIRED, "Expired", "net.cert_expired");
}

/// A window whose one tab shows a page: the window, the tab, the
/// subscription and the tab's web view.
async fn a_page(shell: &mut FakeShell, url: &str) -> (u64, u64, u64, u64) {
    web(shell);
    let (window, tab, subscription) = shell.open_window().await;
    shell.submit(tab, url).await;
    let web_view = front(shell, subscription).web_view_id;
    (window, tab, subscription, web_view)
}

/// The tab in front, whole.
fn front(shell: &FakeShell, subscription: u64) -> TabView {
    shell.window(subscription).tab.expect("a tab in front")
}

/// What the address field shows.
fn field(shell: &FakeShell, subscription: u64) -> String {
    front(shell, subscription).address.unwrap_or_default().url
}

/// What the window's snapshot says its page would be shared as: the address
/// and the title.
fn shared(shell: &FakeShell, subscription: u64) -> Option<(String, String)> {
    shell
        .window(subscription)
        .share
        .map(|share| (share.url, share.title))
}

fn shared_as(url: &str, title: &str) -> Option<(String, String)> {
    Some((url.to_owned(), title.to_owned()))
}

fn acked(answer: &response::Kind) {
    assert!(matches!(answer, response::Kind::Ack(_)), "{answer:?}");
}

async fn set_guard(shell: &mut FakeShell, of: set_guard::Of, switch: GuardSwitch) {
    let answer = shell
        .request(request::Kind::SetGuard(SetGuard {
            of: Some(of),
            switch: switch.into(),
        }))
        .await;
    acked(&answer);
}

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

// What may be shared

#[test]
fn the_page_in_front_is_shared_as_its_address_and_its_title() {
    run(async {
        let mut shell = FakeShell::fake();
        let (window, _, subscription, _) = a_page(&mut shell, PAGE).await;
        assert_eq!(shared(&shell, subscription), shared_as(PAGE, "Example"));
        // Its title as its tab shows it; a part of the address that follows
        // no click stays.
        let order = shell.open_tab(window, ORDER).await;
        assert_eq!(shared(&shell, subscription), shared_as(ORDER, "Your order"));
        // A page with no title is called by its site.
        shell.open_tab(window, UNTITLED).await;
        assert_eq!(
            shared(&shell, subscription),
            shared_as(UNTITLED, "example.org")
        );
        // The tab in front is the one, and never a tab behind.
        acked(&shell.activate_tab(order).await);
        assert_eq!(shared(&shell, subscription), shared_as(ORDER, "Your order"));
    });
}

#[test]
fn the_window_is_told_again_as_the_page_says_another_title() {
    run(async {
        let mut shell = FakeShell::fake();
        let (_, _, subscription, web_view) = a_page(&mut shell, PAGE).await;
        shell.report(FakeEngine::title(web_view, "Example, again"));
        shell.settle().await;
        assert_eq!(
            shared(&shell, subscription),
            shared_as(PAGE, "Example, again")
        );
        // A title of nothing but spaces: the page is called by its site.
        shell.report(FakeEngine::title(web_view, "   "));
        shell.settle().await;
        assert_eq!(shared(&shell, subscription), shared_as(PAGE, "example.com"));
    });
}

#[test]
fn what_is_no_committed_page_of_the_web_is_not_shared() {
    run(async {
        let mut shell = FakeShell::fake();
        web(&mut shell);
        let (_, tab, subscription) = shell.open_window().await;
        // A tab with no page yet.
        assert_eq!(shared(&shell, subscription), None);
        // A page, and then a load that failed: the app draws the failure in
        // the page's place.
        shell.submit(tab, PAGE).await;
        assert_eq!(shared(&shell, subscription), shared_as(PAGE, "Example"));
        shell.submit(tab, BROKEN).await;
        assert_eq!(shared(&shell, subscription), None);
        // Nor a certificate's error (021), which it draws there too.
        shell.submit(tab, PAGE).await;
        shell.submit(tab, EXPIRED).await;
        assert_eq!(shared(&shell, subscription), None);
    });
}

#[test]
fn a_page_that_is_not_the_webs_or_whose_renderer_has_gone_is_not_shared() {
    run(async {
        let mut shell = FakeShell::fake();
        let (_, tab, subscription, web_view) = a_page(&mut shell, PAGE).await;
        // The page sends itself to a page of no site's.
        shell.report(FakeEngine::navigation_committed(web_view, "about:blank"));
        shell.settle().await;
        assert_eq!(shared(&shell, subscription), None);

        shell.submit(tab, PAGE).await;
        assert_eq!(shared(&shell, subscription), shared_as(PAGE, "Example"));
        shell.report(FakeEngine::renderer_gone(web_view));
        shell.settle().await;
        assert_eq!(shared(&shell, subscription), None);
    });
}

#[test]
fn an_address_the_person_sent_is_not_shared_until_its_page_commits() {
    run(async {
        let mut shell = FakeShell::fake();
        let (_, tab, subscription, web_view) = a_page(&mut shell, PAGE).await;
        // The page starts a load of its own: the field still says the page,
        // and the page is shared, as it may be printed (105 D6).
        shell.report(FakeEngine::navigation_started(web_view, NEXT));
        shell.settle().await;
        assert_eq!(field(&shell, subscription), PAGE);
        assert_eq!(shared(&shell, subscription), shared_as(PAGE, "Example"));

        // The person sends the tab elsewhere, with the shell slow to begin
        // it: the field says where it is going, which is not yet the page's,
        // and nothing is shared.
        shell.hold_host = true;
        let sent = shell.send(request::Kind::SubmitAddress(SubmitAddress {
            tab_id: tab,
            text: OTHER.to_owned(),
        }));
        shell.settle().await;
        assert_eq!(field(&shell, subscription), OTHER);
        assert_eq!(shared(&shell, subscription), None);

        // Its page arrives.
        shell.release_host();
        shell.settle().await;
        acked(&shell.take_response(sent).expect("an answer"));
        assert_eq!(shared(&shell, subscription), shared_as(OTHER, "News"));
    });
}

#[test]
fn a_tab_asleep_is_not_shared_until_its_page_has_come_again() {
    run(async {
        let mut shell = FakeShell::fake();
        let (window, first, subscription, _) = a_page(&mut shell, PAGE).await;
        shell.open_tab(window, OTHER).await;
        acked(
            &shell
                .request(request::Kind::SleepOthers(SleepOthers {
                    window_id: window,
                }))
                .await,
        );
        assert_eq!(shared(&shell, subscription), shared_as(OTHER, "News"));

        // In front again, with the shell slow to begin anything: the tab is
        // woken, and its page has not arrived.
        shell.hold_host = true;
        shell.send(request::Kind::ActivateTab(ActivateTab {
            tab_id: first,
            chosen_while_typing: false,
        }));
        shell.settle().await;
        assert_eq!(front(&shell, subscription).tab_id, first);
        assert_eq!(shared(&shell, subscription), None);

        // Its page arrives.
        shell.release_host();
        shell.settle().await;
        assert_eq!(shared(&shell, subscription), shared_as(PAGE, "Example"));
    });
}

// The page the window shows

#[test]
fn of_a_split_the_page_in_use_is_the_one_shared() {
    run(async {
        let mut shell = FakeShell::fake();
        let (window, first, subscription, _) = a_page(&mut shell, PAGE).await;
        let second = shell.open_tab(window, OTHER).await;
        let answer = shell
            .request(request::Kind::SplitTab(SplitTab {
                tab_id: second,
                beside_tab_id: first,
            }))
            .await;
        let response::Kind::SplitMade(made) = answer else {
            panic!("a split, not {answer:?}");
        };
        assert_eq!(shell.window(subscription).panes.len(), 2);
        let (in_use, other, other_page) = if made.tab_id == first {
            (shared_as(PAGE, "Example"), second, shared_as(OTHER, "News"))
        } else {
            (shared_as(OTHER, "News"), first, shared_as(PAGE, "Example"))
        };
        assert_eq!(shared(&shell, subscription), in_use);
        // The other page put in use: it is the one shared.
        acked(&shell.activate_tab(other).await);
        assert_eq!(shell.window(subscription).panes.len(), 2);
        assert_eq!(shared(&shell, subscription), other_page);
    });
}

#[test]
fn over_a_site_its_previews_page_is_the_one_shared() {
    run(async {
        let mut shell = FakeShell::fake();
        let (window, site, subscription, web_view) = a_page(&mut shell, PAGE).await;
        acked(&shell.keep_tab(site).await);
        shell.report(FakeEngine::preview_requested(web_view, OTHER, PAGE_ORIGIN));
        shell.settle().await;
        assert!(
            shell.window(subscription).preview.is_some(),
            "a link pressed in a Site's page opens a Preview"
        );
        assert_eq!(shared(&shell, subscription), shared_as(OTHER, "News"));

        // Closed, the Site's page is the one shown again.
        acked(
            &shell
                .request(request::Kind::ClosePreview(ClosePreview {
                    window_id: window,
                }))
                .await,
        );
        assert_eq!(shared(&shell, subscription), shared_as(PAGE, "Example"));
    });
}

#[test]
fn a_quick_windows_one_page_is_the_one_shared() {
    run(async {
        let mut shell = FakeShell::fake();
        let (window, _, _, _) = a_page(&mut shell, PAGE).await;
        let answer = shell
            .request(request::Kind::OpenAddress(OpenAddress {
                window_id: window,
                url: FOLLOWED.to_owned(),
                draws_quick_window: true,
            }))
            .await;
        let response::Kind::QuickWindowOpened(opened) = answer else {
            panic!("a Quick window, not {answer:?}");
        };
        let shown = subscribe_to(&mut shell, opened.window_id).await;
        assert!(shell.window(shown).quick_window);
        // Its page came from another app: it was cleaned as it came (068),
        // and is shared as the field says it.
        assert_eq!(field(&shell, shown), FOLLOWED_CLEAN);
        assert_eq!(
            shared(&shell, shown),
            shared_as(FOLLOWED_CLEAN, "Sea green")
        );
    });
}

#[test]
fn a_private_windows_page_is_shared_as_any_other() {
    run(async {
        let mut shell = FakeShell::fake();
        web(&mut shell);
        let (_, tab, subscription) = shell.open_private_window().await;
        shell.submit(tab, FOLLOWED).await;
        assert_eq!(
            shared(&shell, subscription),
            shared_as(FOLLOWED_CLEAN, "Sea green")
        );
    });
}

// What is shared of the address

#[test]
fn what_follows_a_click_is_taken_out_where_guard_is_on_for_the_site() {
    use GuardSwitch::{Off, On, Unspecified};
    run(async {
        let mut shell = FakeShell::fake();
        let (_, tab, subscription, _) = a_page(&mut shell, FOLLOWED).await;
        let home = shell.window(subscription).space_id;
        // The field says the page's own address; what is shared is without
        // what follows a click, the rest of its query as it was.
        assert_eq!(field(&shell, subscription), FOLLOWED);
        assert_eq!(
            shared(&shell, subscription),
            shared_as(FOLLOWED_CLEAN, "Sea green")
        );
        // A query of nothing else goes, with its `?`.
        shell.submit(tab, ONLY_FOLLOWED).await;
        assert_eq!(
            shared(&shell, subscription),
            shared_as(ONLY_FOLLOWED_CLEAN, "Winter sale")
        );
        shell.submit(tab, FOLLOWED).await;

        // Off for the page's site: the address as it is, to the letter; and
        // the window is told at once.
        set_guard(&mut shell, set_guard::Of::TabId(tab), Off).await;
        assert_eq!(
            shared(&shell, subscription),
            shared_as(FOLLOWED, "Sea green")
        );
        set_guard(&mut shell, set_guard::Of::TabId(tab), Unspecified).await;
        assert_eq!(
            shared(&shell, subscription),
            shared_as(FOLLOWED_CLEAN, "Sea green")
        );

        // Off for the Space the window shows: the same.
        set_guard(&mut shell, set_guard::Of::SpaceId(home), Off).await;
        assert_eq!(
            shared(&shell, subscription),
            shared_as(FOLLOWED, "Sea green")
        );
        set_guard(&mut shell, set_guard::Of::SpaceId(home), Unspecified).await;

        // Off everywhere: the same; and on for the site, which says more of
        // its pages than everywhere's, it is cleaned.
        set_guard(&mut shell, set_guard::Of::Everywhere(true), Off).await;
        assert_eq!(
            shared(&shell, subscription),
            shared_as(FOLLOWED, "Sea green")
        );
        set_guard(&mut shell, set_guard::Of::TabId(tab), On).await;
        assert_eq!(
            shared(&shell, subscription),
            shared_as(FOLLOWED_CLEAN, "Sea green")
        );
    });
}
