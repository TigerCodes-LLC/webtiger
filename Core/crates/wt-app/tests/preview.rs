//! A link pressed in a Site's page that leads to another site opens in a
//! Preview over the Site (100), through the contract, against the scripted
//! engine: when one opens, what it is, kept, closed, and back to the Site.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test's helpers fail the test the way its assertions do"
)]

use std::path::Path;

use wt_app::PROMPT_DELAY;
use wt_core::{PreviewRole, WebViewId};
use wt_proto::v1::{
    AnswerPrompt, CloseWindow, CreateSpace, DeleteSpace, DialogKind, NavigationCommand,
    SwitchSpace, TabCommand, TabView, WindowSnapshot, host_request, request, response,
};
use wt_testkit::{FakeEngine, FakeShell, run};

/// The Site's home.
const MAIL: &str = "https://mail.example.com/";
/// The site the Site's pages are of, as a document's origin.
const MAIL_ORIGIN: &str = "https://mail.example.com";
/// A page of the same site.
const MESSAGE: &str = "https://mail.example.com/message";
/// A page of another site.
const SHOP: &str = "https://shop.example.org/order";
/// The same, with what is there to follow a click from one site to another.
const SHOP_FOLLOWED: &str = "https://shop.example.org/order?utm_source=mail&fbclid=AbC123";
/// A page of a third site, that is no Site.
const ELSEWHERE: &str = "https://example.net/";
/// Where a sign-in begun in a Preview comes back to.
const SIGNED_IN: &str = "https://mail.example.com/signed-in";

fn web(shell: &mut FakeShell) {
    for (url, title) in [
        (MAIL, "Mail"),
        (MESSAGE, "A message"),
        (SHOP, "Your order"),
        (ELSEWHERE, "Elsewhere"),
        (SIGNED_IN, "Signed in"),
    ] {
        shell.engine.page(url, title);
    }
}

/// A window whose one tab is a Site at the mail's home: its window, the
/// Site's tab, the subscription, and the Site's web view.
async fn a_site(shell: &mut FakeShell) -> (u64, u64, u64, u64) {
    web(shell);
    let (window, tab, subscription) = shell.open_window().await;
    shell.submit(tab, MAIL).await;
    acked(&shell.keep_tab(tab).await);
    let web_view = front(shell, subscription).web_view_id;
    (window, tab, subscription, web_view)
}

/// A link pressed in a web view's page, refused there for a Preview, as the
/// shell reports it: in a page of the mail's site.
async fn press(shell: &mut FakeShell, web_view: u64, url: &str) {
    shell.report(FakeEngine::preview_requested(web_view, url, MAIL_ORIGIN));
    shell.settle().await;
}

fn snapshot(shell: &FakeShell, subscription: u64) -> WindowSnapshot {
    shell.window(subscription)
}

fn front(shell: &FakeShell, subscription: u64) -> TabView {
    snapshot(shell, subscription).tab.expect("a tab in front")
}

fn preview(shell: &FakeShell, subscription: u64) -> TabView {
    snapshot(shell, subscription).preview.expect("a Preview")
}

fn row(shell: &FakeShell, subscription: u64) -> Vec<u64> {
    snapshot(shell, subscription)
        .tabs
        .iter()
        .map(|tab| tab.tab_id)
        .collect()
}

/// What web views were asked to load: each web view, the address, and
/// whether as a page's navigation.
fn loads(shell: &FakeShell) -> Vec<(u64, String, bool)> {
    shell
        .host_requests
        .iter()
        .filter_map(|request| match request {
            host_request::Kind::WebViewLoad(load) => {
                Some((load.web_view_id, load.url.clone(), load.as_a_page))
            }
            _ => None,
        })
        .collect()
}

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

fn acked(answer: &response::Kind) {
    assert!(matches!(answer, response::Kind::Ack(_)), "{answer:?}");
}

fn code(answer: response::Kind) -> String {
    match answer {
        response::Kind::Error(error) => error.code,
        other => panic!("expected an error, got {other:?}"),
    }
}

#[test]
fn a_link_to_another_site_pressed_in_a_site_opens_over_it() {
    run(async {
        let mut shell = FakeShell::fake();
        let (_, site, subscription, web_view) = a_site(&mut shell).await;

        press(&mut shell, web_view, SHOP).await;

        // The Site is as it was: in front, with its page, the row's one tab.
        let now = front(&shell, subscription);
        assert_eq!(
            (now.tab_id, now.web_view_id, now.title.as_str()),
            (site, web_view, "Mail")
        );
        assert_eq!(row(&shell, subscription), [site]);
        // Over it, the Preview: a tab of its own, in none of the window's
        // lists, with a web view of its own made in the Site's logins, sent to
        // the link as a page's navigation; and its page arrived.
        let over = preview(&shell, subscription);
        assert!(over.tab_id != site && over.tab_id != 0);
        assert!(over.web_view_id != web_view && over.web_view_id != 0);
        assert_eq!(created(&shell).last(), Some(&over.web_view_id));
        assert_eq!(
            loads(&shell).last(),
            Some(&(over.web_view_id, SHOP.to_owned(), true))
        );
        assert_eq!(over.login_set_id, now.login_set_id);
        assert_eq!(over.title, "Your order");
        assert!(!over.kept, "a Preview is no Site");
    });
}

#[test]
fn a_favourites_link_opens_one_too() {
    run(async {
        let mut shell = FakeShell::fake();
        let (_, site, subscription, web_view) = a_site(&mut shell).await;
        acked(&shell.set_favourite(site, true).await);
        assert!(front(&shell, subscription).favourite);

        press(&mut shell, web_view, SHOP).await;

        assert_eq!(preview(&shell, subscription).title, "Your order");
    });
}

#[test]
fn a_link_within_the_site_or_from_a_tab_that_is_no_site_goes_where_it_led() {
    run(async {
        let mut shell = FakeShell::fake();
        let (window, site, subscription, web_view) = a_site(&mut shell).await;

        // Within the site: the Site at work. It goes there itself, as the
        // person's own navigation, and is away from its home.
        press(&mut shell, web_view, MESSAGE).await;
        assert!(window_has_no_preview(&shell, subscription));
        assert_eq!(
            loads(&shell).last(),
            Some(&(web_view, MESSAGE.to_owned(), false))
        );
        let now = front(&shell, subscription);
        assert_eq!((now.tab_id, now.title.as_str()), (site, "A message"));
        assert!(now.away);

        // A tab that is no Site goes there itself, as a page's navigation.
        let other = shell.open_tab(window, ELSEWHERE).await;
        let other_view = front(&shell, subscription).web_view_id;
        assert_eq!(front(&shell, subscription).tab_id, other);
        shell.report(FakeEngine::preview_requested(
            other_view,
            SHOP,
            "https://example.net",
        ));
        shell.settle().await;
        assert!(window_has_no_preview(&shell, subscription));
        assert_eq!(
            loads(&shell).last(),
            Some(&(other_view, SHOP.to_owned(), true))
        );
        assert_eq!(front(&shell, subscription).title, "Your order");

        // A link whose document the shell did not say leads to another site,
        // as 073 holds it: a page's navigation, wherever it goes.
        shell.report(FakeEngine::preview_requested(other_view, ELSEWHERE, ""));
        shell.settle().await;
        assert_eq!(
            loads(&shell).last(),
            Some(&(other_view, ELSEWHERE.to_owned(), true))
        );
    });
}

fn window_has_no_preview(shell: &FakeShell, subscription: u64) -> bool {
    snapshot(shell, subscription).preview.is_none()
}

#[test]
fn the_link_is_loaded_without_what_is_there_to_follow_the_click() {
    run(async {
        let mut shell = FakeShell::fake();
        let (_, _, subscription, web_view) = a_site(&mut shell).await;

        press(&mut shell, web_view, SHOP_FOLLOWED).await;

        let over = preview(&shell, subscription);
        assert_eq!(
            loads(&shell).last(),
            Some(&(over.web_view_id, SHOP.to_owned(), true))
        );
    });
}

#[test]
fn back_forward_reload_and_stop_are_sent_by_the_previews_own_tab() {
    run(async {
        let mut shell = FakeShell::fake();
        let (_, _, subscription, web_view) = a_site(&mut shell).await;
        press(&mut shell, web_view, SHOP).await;
        let over = preview(&shell, subscription);

        for command in [
            NavigationCommand::Reload,
            NavigationCommand::Stop,
            NavigationCommand::Back,
            NavigationCommand::Forward,
        ] {
            let answer = shell
                .request(request::Kind::TabCommand(TabCommand {
                    tab_id: over.tab_id,
                    command: command as i32,
                }))
                .await;
            acked(&answer);
            let sent = shell
                .host_requests
                .iter()
                .rev()
                .find_map(|request| match request {
                    host_request::Kind::WebViewCommand(sent) => {
                        Some((sent.web_view_id, sent.command))
                    }
                    _ => None,
                });
            assert_eq!(
                sent,
                Some((over.web_view_id, command as i32)),
                "{command:?}"
            );
        }
        // And the Site's page was told none of it.
        assert_eq!(front(&shell, subscription).web_view_id, web_view);
    });
}

/// A web view's page says something (016), as the shell reports it: an
/// alert, from a page of the origin given.
async fn says(shell: &mut FakeShell, web_view: u64, request: u64, origin: &str) {
    shell.report(FakeEngine::dialog_requested(
        web_view,
        request,
        origin,
        DialogKind::Alert,
        "Your basket is empty.",
        "",
    ));
    shell.settle().await;
}

/// The person's OK to a prompt of a tab's, by its id, as it is sent.
async fn ok(shell: &mut FakeShell, tab: u64, prompt: u64) -> response::Kind {
    shell
        .request(request::Kind::AnswerPrompt(AnswerPrompt {
            tab_id: tab,
            prompt_id: prompt,
            allow: true,
            ..Default::default()
        }))
        .await
}

#[test]
fn what_a_previews_page_asks_is_answered_for_it_and_the_sites_waits_until_it_has_gone() {
    run(async {
        let mut shell = FakeShell::fake();
        let (window, site, subscription, web_view) = a_site(&mut shell).await;
        press(&mut shell, web_view, SHOP).await;
        let over = preview(&shell, subscription);

        // The Preview's page says something: the Preview shows it, which the
        // window's bar asks (D9), and the person answers it for the
        // Preview's tab, not in the moment it appeared. The page has its
        // answer.
        says(&mut shell, over.web_view_id, 1, "https://shop.example.org").await;
        let asked = preview(&shell, subscription)
            .prompt
            .expect("the Preview shows it")
            .prompt_id;
        assert_eq!(front(&shell, subscription).prompt, None);
        assert_eq!(
            code(ok(&mut shell, over.tab_id, asked).await),
            "prompt.too_soon"
        );
        tokio::time::advance(PROMPT_DELAY).await;
        acked(&ok(&mut shell, over.tab_id, asked).await);
        assert_eq!(shell.engine.dialog_answers, [(1, true, String::new())]);
        assert_eq!(preview(&shell, subscription).prompt, None);

        // The Site's page says something while the Preview is over it: the
        // Site keeps it, waiting, and it cannot be answered, for nobody has
        // been shown it. Once the Preview has gone it is before the person,
        // from then.
        says(&mut shell, web_view, 2, MAIL_ORIGIN).await;
        let waiting = front(&shell, subscription)
            .prompt
            .expect("the Site keeps it")
            .prompt_id;
        tokio::time::advance(PROMPT_DELAY).await;
        assert_eq!(
            code(ok(&mut shell, site, waiting).await),
            "prompt.unknown",
            "the Preview is over it"
        );
        acked(&shell.close_preview(window).await);
        assert_eq!(
            code(ok(&mut shell, site, waiting).await),
            "prompt.too_soon",
            "before the person only now"
        );
        tokio::time::advance(PROMPT_DELAY).await;
        acked(&ok(&mut shell, site, waiting).await);
        assert_eq!(
            shell.engine.dialog_answers,
            [(1, true, String::new()), (2, true, String::new())]
        );
    });
}

#[test]
fn kept_it_is_a_tab_in_front_with_its_page_and_nothing_loaded_again() {
    run(async {
        let mut shell = FakeShell::fake();
        let (window, site, subscription, web_view) = a_site(&mut shell).await;
        press(&mut shell, web_view, SHOP).await;
        let over = preview(&shell, subscription);
        let loaded = loads(&shell).len();

        acked(&shell.keep_preview(window).await);

        assert!(window_has_no_preview(&shell, subscription));
        assert_eq!(row(&shell, subscription), [site, over.tab_id]);
        let now = front(&shell, subscription);
        assert_eq!(
            (now.tab_id, now.web_view_id, now.title.as_str()),
            (over.tab_id, over.web_view_id, "Your order")
        );
        assert_eq!(loads(&shell).len(), loaded, "nothing was loaded again");
        assert!(destroyed(&shell).is_empty());
        // The Site is where it was, at its home.
        shell.activate_tab(site).await;
        let back = front(&shell, subscription);
        assert_eq!((back.web_view_id, back.title.as_str()), (web_view, "Mail"));
    });
}

#[test]
fn closed_its_page_goes_and_there_is_nothing_to_bring_back() {
    run(async {
        let mut shell = FakeShell::fake();
        let (window, site, subscription, web_view) = a_site(&mut shell).await;
        press(&mut shell, web_view, SHOP).await;
        let over = preview(&shell, subscription);

        acked(&shell.close_preview(window).await);

        assert!(window_has_no_preview(&shell, subscription));
        assert_eq!(destroyed(&shell), [over.web_view_id]);
        assert_eq!(row(&shell, subscription), [site]);
        assert_eq!(front(&shell, subscription).web_view_id, web_view);
        assert_eq!(
            snapshot(&shell, subscription).undo,
            "",
            "nothing in the journal"
        );
    });
}

#[test]
fn it_closes_when_its_tab_is_left_sent_elsewhere_or_closed() {
    run(async {
        let mut shell = FakeShell::fake();
        let (window, site, subscription, web_view) = a_site(&mut shell).await;
        let other = shell.open_tab(window, ELSEWHERE).await;
        shell.activate_tab(site).await;

        // Another tab chosen.
        press(&mut shell, web_view, SHOP).await;
        let first = preview(&shell, subscription).web_view_id;
        shell.activate_tab(other).await;
        assert!(window_has_no_preview(&shell, subscription));
        assert_eq!(destroyed(&shell), [first]);

        // The person sends the Site somewhere.
        shell.activate_tab(site).await;
        press(&mut shell, web_view, SHOP).await;
        let second = preview(&shell, subscription).web_view_id;
        shell.submit(site, MESSAGE).await;
        assert!(window_has_no_preview(&shell, subscription));
        assert_eq!(destroyed(&shell), [first, second]);

        // Its own tab closed: the Preview, and not the Site.
        press(&mut shell, web_view, SHOP).await;
        let third = preview(&shell, subscription);
        acked(&shell.close_tab(third.tab_id).await);
        assert!(window_has_no_preview(&shell, subscription));
        assert_eq!(destroyed(&shell), [first, second, third.web_view_id]);
        assert_eq!(front(&shell, subscription).tab_id, site);

        // The Site closed: it sleeps, and its Preview goes.
        press(&mut shell, web_view, SHOP).await;
        let fourth = preview(&shell, subscription).web_view_id;
        acked(&shell.close_tab(site).await);
        assert!(window_has_no_preview(&shell, subscription));
        assert!(destroyed(&shell).contains(&fourth));
    });
}

#[test]
fn it_goes_with_its_window() {
    run(async {
        let mut shell = FakeShell::fake();
        let (window, _, subscription, web_view) = a_site(&mut shell).await;
        press(&mut shell, web_view, SHOP).await;
        let over = preview(&shell, subscription).web_view_id;

        let answer = shell
            .request(request::Kind::CloseWindow(CloseWindow {
                window_id: window,
            }))
            .await;

        acked(&answer);
        assert!(destroyed(&shell).contains(&over));
    });
}

#[test]
fn it_goes_with_its_space_before_the_store_of_its_logins_is_asked_to_go() {
    run(async {
        let mut shell = FakeShell::fake();
        web(&mut shell);
        let (window, _, subscription) = shell.open_window().await;
        let answer = shell
            .request(request::Kind::CreateSpace(CreateSpace {
                name: "Work".to_owned(),
                ..CreateSpace::default()
            }))
            .await;
        let response::Kind::SpaceCreated(work) = answer else {
            panic!("a Space, not {answer:?}");
        };
        acked(
            &shell
                .request(request::Kind::SwitchSpace(SwitchSpace {
                    window_id: window,
                    space_id: work.space_id,
                }))
                .await,
        );
        let tab = front(&shell, subscription).tab_id;
        shell.submit(tab, MAIL).await;
        acked(&shell.keep_tab(tab).await);
        let site = front(&shell, subscription).web_view_id;
        press(&mut shell, site, SHOP).await;
        let over = preview(&shell, subscription).web_view_id;
        let logins = shell.engine.web_views[&over].login_set.clone();

        acked(
            &shell
                .request(request::Kind::DeleteSpace(DeleteSpace {
                    space_id: work.space_id,
                }))
                .await,
        );

        // Its page went with the Site's, before the engine's store of their
        // logins was asked to go: with no page of them left, it went.
        assert!(window_has_no_preview(&shell, subscription));
        let asked = |wanted: &dyn Fn(&host_request::Kind) -> bool| {
            shell.host_requests.iter().position(wanted).unwrap()
        };
        let gone = asked(
            &|request| matches!(request, host_request::Kind::WebViewDestroy(destroy) if destroy.web_view_id == over),
        );
        let store = asked(&|request| matches!(request, host_request::Kind::LoginSetDelete(_)));
        assert!(gone < store, "{gone} {store}");
        assert_eq!(shell.engine.login_set_deletes, [(logins, true)]);
    });
}

#[test]
fn a_previews_page_going_back_to_the_site_is_loaded_in_the_site() {
    run(async {
        let mut shell = FakeShell::fake();
        let (_, site, subscription, web_view) = a_site(&mut shell).await;
        press(&mut shell, web_view, SHOP).await;
        let over = preview(&shell, subscription).web_view_id;

        shell.report(FakeEngine::preview_came_back(over, SIGNED_IN));
        shell.settle().await;

        assert!(window_has_no_preview(&shell, subscription));
        assert_eq!(destroyed(&shell), [over]);
        assert_eq!(
            loads(&shell).last(),
            Some(&(web_view, SIGNED_IN.to_owned(), true)),
            "as a page's navigation: it comes from another site's page"
        );
        let now = front(&shell, subscription);
        assert_eq!((now.tab_id, now.title.as_str()), (site, "Signed in"));

        // Of a web view that is no Preview's, nothing comes.
        let loaded = loads(&shell).len();
        shell.report(FakeEngine::preview_came_back(web_view, SIGNED_IN));
        shell.settle().await;
        assert_eq!(loads(&shell).len(), loaded);
    });
}

#[test]
fn keeping_or_closing_where_there_is_none_does_nothing() {
    run(async {
        let mut shell = FakeShell::fake();
        let (window, site, subscription, _) = a_site(&mut shell).await;

        acked(&shell.keep_preview(window).await);
        acked(&shell.close_preview(window).await);

        assert_eq!(row(&shell, subscription), [site]);
        assert!(destroyed(&shell).is_empty());
        assert_eq!(
            code(shell.keep_preview(window + 1000).await),
            "window.unknown"
        );
        assert_eq!(
            code(shell.close_preview(window + 1000).await),
            "window.unknown"
        );
    });
}

#[test]
fn a_previews_tab_is_kept_as_a_tab_before_it_can_be_kept_as_a_site() {
    run(async {
        let mut shell = FakeShell::fake();
        let (window, site, subscription, web_view) = a_site(&mut shell).await;
        press(&mut shell, web_view, SHOP).await;
        let over = preview(&shell, subscription);

        assert_eq!(code(shell.keep_tab(over.tab_id).await), "tab.unknown");
        assert!(!preview(&shell, subscription).kept);

        acked(&shell.keep_preview(window).await);
        acked(&shell.keep_tab(over.tab_id).await);
        assert_eq!(row(&shell, subscription), [site, over.tab_id]);
        assert!(front(&shell, subscription).kept);
    });
}

#[test]
fn one_at_a_time() {
    run(async {
        let mut shell = FakeShell::fake();
        let (_, _, subscription, web_view) = a_site(&mut shell).await;
        press(&mut shell, web_view, SHOP).await;
        let over = preview(&shell, subscription);
        let loaded = loads(&shell).len();

        // A second press reported from the Site, which a shell does not let
        // be pressed behind a Preview: it is loaded in the Site, and the
        // Preview, which a load in its tab closes, goes.
        press(&mut shell, web_view, ELSEWHERE).await;

        assert!(window_has_no_preview(&shell, subscription));
        assert_eq!(destroyed(&shell), [over.web_view_id]);
        assert_eq!(loads(&shell).len(), loaded + 1);
        assert_eq!(
            loads(&shell).last(),
            Some(&(web_view, ELSEWHERE.to_owned(), true))
        );
    });
}

#[test]
fn a_press_from_a_site_that_is_not_in_front_is_loaded_there() {
    run(async {
        let mut shell = FakeShell::fake();
        let (window, site, subscription, web_view) = a_site(&mut shell).await;
        let other = shell.open_tab(window, ELSEWHERE).await;
        let (made, loaded) = (created(&shell).len(), loads(&shell).len());

        // Reported from the Site once another tab has come in front of it (or
        // from a Site shown beside the page in use): there is no Preview for
        // it to be over. The link goes where it led, in the Site, as a page's
        // navigation, and the tab in front stays in front.
        press(&mut shell, web_view, SHOP).await;

        assert!(window_has_no_preview(&shell, subscription));
        assert_eq!(created(&shell).len(), made, "no web view for a Preview");
        assert_eq!(loads(&shell).len(), loaded + 1);
        assert_eq!(
            loads(&shell).last(),
            Some(&(web_view, SHOP.to_owned(), true))
        );
        assert_eq!(front(&shell, subscription).tab_id, other);
        assert_eq!(row(&shell, subscription), [site, other]);
    });
}

#[test]
fn a_preview_does_not_sleep_while_it_is_shown() {
    run(async {
        let mut shell = FakeShell::fake();
        let (_, _, subscription, web_view) = a_site(&mut shell).await;
        press(&mut shell, web_view, SHOP).await;
        let over = preview(&shell, subscription).web_view_id;

        // An hour, which puts any tab out of sight to sleep twice over.
        for _ in 0..60 {
            shell.a_minute_passes().await;
        }

        assert_eq!(preview(&shell, subscription).web_view_id, over);
        assert!(destroyed(&shell).is_empty());
    });
}

#[test]
fn the_fast_path_is_told_which_web_view_is_a_sites_and_which_a_previews() {
    run(async {
        let mut shell = FakeShell::fake();
        let told = shell.guard_switches_told();
        let (_, site, subscription, web_view) = a_site(&mut shell).await;
        let previews = || told.borrow().last().unwrap().0.previews.clone();
        assert_eq!(
            previews().into_iter().collect::<Vec<_>>(),
            [(WebViewId(web_view), PreviewRole::Site)]
        );

        press(&mut shell, web_view, SHOP).await;
        let over = preview(&shell, subscription).web_view_id;
        assert_eq!(
            previews().get(&WebViewId(over)),
            Some(&PreviewRole::Preview {
                scheme: "https".to_owned(),
                site: "example.com".to_owned(),
            })
        );
        // Told before the shell was asked to make its web view: its first
        // navigation is asked about under its role.
        let first = told
            .borrow()
            .iter()
            .position(|(switches, _)| switches.previews.contains_key(&WebViewId(over)))
            .unwrap();
        assert!(!told.borrow()[first].1.contains(&over));

        // Closed, it is no longer said; nor is the Site once it is let go.
        let window = snapshot(&shell, subscription).window_id;
        acked(&shell.close_preview(window).await);
        assert!(!previews().contains_key(&WebViewId(over)));
        acked(&shell.let_go_site(site).await);
        assert!(previews().is_empty());
    });
}

fn start(folder: &Path) -> FakeShell {
    FakeShell::live(folder)
}

#[test]
fn nothing_of_a_preview_is_kept_across_a_quit() {
    run(async {
        let folder = tempfile::tempdir().unwrap();
        let mut shell = start(folder.path());
        let (_, site, subscription, web_view) = a_site(&mut shell).await;
        press(&mut shell, web_view, SHOP).await;
        assert!(snapshot(&shell, subscription).preview.is_some());
        drop(shell);

        let mut shell = start(folder.path());
        web(&mut shell);
        let (_, _, subscription) = shell.open_window().await;
        assert!(window_has_no_preview(&shell, subscription));
        let tabs = snapshot(&shell, subscription).tabs;
        assert_eq!(tabs.len(), 1, "the Site alone: {tabs:?}");
        assert!(tabs[0].kept);
        let _ = site;
    });
}
