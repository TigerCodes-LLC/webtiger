//! What a window is told of Guard's three switches for the page in front
//! (078), through the contract, against the scripted engine: what each
//! switch says, and the name the page's site goes by; a tab that shows no
//! page of a site; a switch turned from another window; Spaces that share
//! logins; and a private window, which has no Space.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test's helpers fail the test the way its assertions do"
)]

use wt_proto::v1::{
    CreateSpace, GuardLevel, GuardSwitch, GuardView, SetGuard, SwitchSpace, request, response,
    set_guard,
};
use wt_testkit::{FakeShell, run};

const NEWS: &str = "https://news.example.com/story";
const SHOP: &str = "https://shop.example.com/basket";
const OTHER: &str = "https://www.example.org/";
const GONE: &str = "https://gone.example.net/";
const NUMBERED: &str = "http://127.0.0.1:8080/";

fn web(shell: &mut FakeShell) {
    for (url, title) in [
        (NEWS, "News"),
        (SHOP, "Shop"),
        (OTHER, "Other"),
        (NUMBERED, "Numbered"),
    ] {
        shell.engine.page(url, title);
    }
}

use GuardSwitch::{Off, On, Unspecified};

async fn set(shell: &mut FakeShell, of: set_guard::Of, switch: GuardSwitch) {
    let answer = shell
        .request(request::Kind::SetGuard(SetGuard {
            of: Some(of),
            switch: switch.into(),
        }))
        .await;
    assert!(matches!(answer, response::Kind::Ack(_)), "{answer:?}");
}

fn everywhere() -> set_guard::Of {
    set_guard::Of::Everywhere(true)
}

fn space(id: u64) -> set_guard::Of {
    set_guard::Of::SpaceId(id)
}

fn site_of(tab: u64) -> set_guard::Of {
    set_guard::Of::TabId(tab)
}

/// What the window is told of Guard for the page in front.
fn told(shell: &FakeShell, subscription: u64) -> GuardView {
    shell
        .window(subscription)
        .tab
        .expect("a tab")
        .guard
        .expect("a tab's view says what Guard is")
}

/// What a window is to be told: whether Guard is on and who says so; what
/// the site's switch, the Space's and everywhere's say; and the site's name.
fn view(
    on: bool,
    said_by: GuardLevel,
    switches: (GuardSwitch, GuardSwitch, bool),
    site_name: &str,
) -> GuardView {
    GuardView {
        on,
        said_by: said_by.into(),
        site: switches.0.into(),
        space: switches.1.into(),
        everywhere_on: switches.2,
        site_name: site_name.to_owned(),
    }
}

/// A window whose tab shows the news site's page: the window, the tab, the
/// subscription, and the Space the window shows.
async fn a_page(shell: &mut FakeShell) -> (u64, u64, u64, u64) {
    web(shell);
    let (window, tab, subscription) = shell.open_window().await;
    shell.submit(tab, NEWS).await;
    let home = shell.window(subscription).space_id;
    (window, tab, subscription, home)
}

#[test]
fn a_window_is_told_what_each_switch_says_and_the_sites_name() {
    run(async {
        let mut shell = FakeShell::fake();
        let (_, tab, subscription, home) = a_page(&mut shell).await;
        let site = "example.com";
        // Nothing turned: the site and the Space say nothing, and everywhere is on.
        assert_eq!(
            told(&shell, subscription),
            view(
                true,
                GuardLevel::Everywhere,
                (Unspecified, Unspecified, true),
                site
            )
        );

        // Each switch in turn: every one that says is said, and not only the nearest.
        set(&mut shell, everywhere(), Off).await;
        assert_eq!(
            told(&shell, subscription),
            view(
                false,
                GuardLevel::Everywhere,
                (Unspecified, Unspecified, false),
                site
            )
        );
        set(&mut shell, space(home), On).await;
        assert_eq!(
            told(&shell, subscription),
            view(true, GuardLevel::Space, (Unspecified, On, false), site)
        );
        set(&mut shell, site_of(tab), Off).await;
        assert_eq!(
            told(&shell, subscription),
            view(false, GuardLevel::Site, (Off, On, false), site)
        );
        // A site's switch that says only what the level above says is still said: it is
        // what the person chose here, whatever the Space is turned to later.
        set(&mut shell, space(home), Off).await;
        assert_eq!(
            told(&shell, subscription),
            view(false, GuardLevel::Site, (Off, Off, false), site)
        );
        set(&mut shell, space(home), On).await;
        set(&mut shell, site_of(tab), On).await;
        assert_eq!(
            told(&shell, subscription),
            view(true, GuardLevel::Site, (On, On, false), site)
        );
        // And said no more once it says nothing again.
        set(&mut shell, site_of(tab), Unspecified).await;
        set(&mut shell, everywhere(), On).await;
        assert_eq!(
            told(&shell, subscription),
            view(true, GuardLevel::Space, (Unspecified, On, true), site)
        );
        set(&mut shell, space(home), Unspecified).await;
        assert_eq!(
            told(&shell, subscription),
            view(
                true,
                GuardLevel::Everywhere,
                (Unspecified, Unspecified, true),
                site
            )
        );
    });
}

#[test]
fn the_sites_name_and_its_switch_are_those_of_the_page_in_front() {
    run(async {
        let mut shell = FakeShell::fake();
        let (window, tab, subscription, _) = a_page(&mut shell).await;
        set(&mut shell, site_of(tab), Off).await;
        assert_eq!(
            told(&shell, subscription),
            view(
                false,
                GuardLevel::Site,
                (Off, Unspecified, true),
                "example.com"
            )
        );

        // Another host of the same site: the same name, and the same switch.
        shell.submit(tab, SHOP).await;
        assert_eq!(
            told(&shell, subscription),
            view(
                false,
                GuardLevel::Site,
                (Off, Unspecified, true),
                "example.com"
            )
        );
        // Another site in the same tab: its own name, and its switch says nothing.
        shell.submit(tab, OTHER).await;
        assert_eq!(
            told(&shell, subscription),
            view(
                true,
                GuardLevel::Everywhere,
                (Unspecified, Unspecified, true),
                "example.org"
            )
        );
        // A host with nothing registered goes by the host itself, whatever its port.
        shell.submit(tab, NUMBERED).await;
        assert_eq!(told(&shell, subscription).site_name, "127.0.0.1");

        // Another tab in front, at the first site: that tab's page is what is said.
        let second = shell.open_tab(window, NEWS).await;
        assert_eq!(
            told(&shell, subscription),
            view(
                false,
                GuardLevel::Site,
                (Off, Unspecified, true),
                "example.com"
            )
        );
        let _ = second;
    });
}

#[test]
fn a_tab_that_shows_no_page_of_a_site_has_no_site_to_name_and_still_says_the_rest() {
    run(async {
        let mut shell = FakeShell::fake();
        web(&mut shell);
        let (_, tab, subscription) = shell.open_window().await;
        let home = shell.window(subscription).space_id;
        // An empty tab.
        assert_eq!(
            told(&shell, subscription),
            view(
                true,
                GuardLevel::Everywhere,
                (Unspecified, Unspecified, true),
                ""
            )
        );
        // The Space's switch and everywhere's are said all the same.
        set(&mut shell, space(home), Off).await;
        set(&mut shell, everywhere(), Off).await;
        assert_eq!(
            told(&shell, subscription),
            view(false, GuardLevel::Space, (Unspecified, Off, false), "")
        );

        // A load that fails before any page arrives: there is still no page of a site.
        shell.engine.fail(GONE, "net.dns");
        shell.submit(tab, GONE).await;
        assert_eq!(told(&shell, subscription).site_name, "");
        assert_eq!(told(&shell, subscription).site(), Unspecified);

        // A page arrives: its site is named. While the tab loads the next one, the site
        // is still that of the page that is shown.
        shell.submit(tab, NEWS).await;
        assert_eq!(told(&shell, subscription).site_name, "example.com");
        shell.submit(tab, GONE).await;
        assert_eq!(
            told(&shell, subscription).site_name,
            "example.com",
            "a load that failed leaves the page that was there"
        );
    });
}

#[test]
fn a_switch_turned_from_another_window_is_told_to_this_one() {
    run(async {
        let mut shell = FakeShell::fake();
        let (_, _, first, home) = a_page(&mut shell).await;
        let (_, second_tab, second) = shell.open_window().await;
        shell.submit(second_tab, SHOP).await;
        assert_eq!(shell.window(second).space_id, home);

        // The site's switch, turned in the second window: the first, at the same site
        // with the same logins, is told.
        set(&mut shell, site_of(second_tab), Off).await;
        assert_eq!(
            told(&shell, first),
            view(
                false,
                GuardLevel::Site,
                (Off, Unspecified, true),
                "example.com"
            )
        );
        // The Space's and everywhere's, turned by nobody's window in particular.
        set(&mut shell, space(home), On).await;
        set(&mut shell, everywhere(), Off).await;
        for subscription in [first, second] {
            assert_eq!(
                told(&shell, subscription),
                view(false, GuardLevel::Site, (Off, On, false), "example.com")
            );
        }
    });
}

#[test]
fn spaces_that_share_logins_are_told_one_sites_switch_and_each_its_own_spaces() {
    run(async {
        let mut shell = FakeShell::fake();
        let (window, tab, subscription, home) = a_page(&mut shell).await;
        let answer = shell
            .request(request::Kind::CreateSpace(CreateSpace {
                name: "Shares".to_owned(),
                share_logins_with: home,
                ..CreateSpace::default()
            }))
            .await;
        let response::Kind::SpaceCreated(shares) = answer else {
            panic!("a Space, not {answer:?}");
        };
        set(&mut shell, site_of(tab), Off).await;
        set(&mut shell, space(home), On).await;

        // In the Space that shares the first's logins: the site's switch is the same one,
        // and the Space's is its own, which says nothing.
        shell
            .request(request::Kind::SwitchSpace(SwitchSpace {
                window_id: window,
                space_id: shares.space_id,
            }))
            .await;
        let front = shell.window(subscription).tab.unwrap().tab_id;
        shell.submit(front, SHOP).await;
        assert_eq!(
            told(&shell, subscription),
            view(
                false,
                GuardLevel::Site,
                (Off, Unspecified, true),
                "example.com"
            )
        );
    });
}

#[test]
fn a_private_window_is_told_no_spaces_switch_and_its_own_sites() {
    run(async {
        let mut shell = FakeShell::fake();
        let (_, tab, subscription, home) = a_page(&mut shell).await;
        let (_, private_tab, private) = shell.open_private_window().await;
        shell.submit(private_tab, NEWS).await;

        // The ordinary window's Space says off, and its site says on: neither is the
        // private window's, which has no Space and logins of its own.
        set(&mut shell, space(home), Off).await;
        set(&mut shell, site_of(tab), On).await;
        assert_eq!(
            told(&shell, private),
            view(
                true,
                GuardLevel::Everywhere,
                (Unspecified, Unspecified, true),
                "example.com"
            )
        );
        // Its own site's switch, and everywhere's.
        set(&mut shell, site_of(private_tab), Off).await;
        set(&mut shell, everywhere(), Off).await;
        assert_eq!(
            told(&shell, private),
            view(
                false,
                GuardLevel::Site,
                (Off, Unspecified, false),
                "example.com"
            )
        );
        assert_eq!(
            told(&shell, subscription),
            view(true, GuardLevel::Site, (On, Off, false), "example.com")
        );
    });
}
