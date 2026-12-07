//! Link rules (087), through the contract, against the scripted engine: the
//! rules are asked for, added and taken away; an address that comes from
//! another app opens in the Space of the first rule that means it, which
//! the window then shows; and nothing else is sent anywhere by a rule.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test's helpers fail the test the way its assertions do"
)]

use wt_proto::v1::{
    AddLinkRule, CreateSpace, GuardSwitch, LinkRuleHow, OpenAddress, QueryLinkRules,
    RemoveLinkRule, SetGuard, SwitchSpace, TabView, host_request, request, response, set_guard,
};
use wt_testkit::{FakeShell, run};

const HOME: &str = "https://example.com/";
const BOARD: &str = "https://tracker.example.net/board/7?view=mine";
const NEWS: &str = "https://news.example.org/story";
const MEET: &str = "https://meet.example.org/room/blue";

fn error_code(answer: response::Kind) -> String {
    match answer {
        response::Kind::Error(error) => error.code,
        other => panic!("expected an error, got {other:?}"),
    }
}

/// The rules as the core says them, in its order: `id how text -> space`.
async fn rules(shell: &mut FakeShell) -> Vec<String> {
    match shell
        .request(request::Kind::QueryLinkRules(QueryLinkRules {}))
        .await
    {
        response::Kind::LinkRules(said) => said
            .rules
            .into_iter()
            .map(|rule| {
                let how = match LinkRuleHow::try_from(rule.how) {
                    Ok(LinkRuleHow::Contains) => "contains",
                    Ok(LinkRuleHow::Is) => "is",
                    _ => "?",
                };
                format!("{} {how} {} -> {}", rule.id, rule.pattern, rule.space_id)
            })
            .collect(),
        other => panic!("QueryLinkRules answers LinkRules, not {other:?}"),
    }
}

async fn add(shell: &mut FakeShell, pattern: &str, how: LinkRuleHow, space: u64) -> response::Kind {
    shell
        .request(request::Kind::AddLinkRule(AddLinkRule {
            pattern: pattern.to_owned(),
            how: how.into(),
            space_id: space,
        }))
        .await
}

/// Adds a rule that is to be taken: its id.
async fn rule(shell: &mut FakeShell, pattern: &str, how: LinkRuleHow, space: u64) -> u64 {
    match add(shell, pattern, how, space).await {
        response::Kind::LinkRuleAdded(added) => added.id,
        other => panic!("AddLinkRule answers LinkRuleAdded, not {other:?}"),
    }
}

async fn remove(shell: &mut FakeShell, id: u64) -> response::Kind {
    shell
        .request(request::Kind::RemoveLinkRule(RemoveLinkRule { id }))
        .await
}

/// A Space with logins of its own: its id.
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

/// The shell hands the core an address for a window, as the system handed
/// it to the shell.
async fn open(shell: &mut FakeShell, window: u64, url: &str) -> response::Kind {
    shell
        .request(request::Kind::OpenAddress(OpenAddress {
            window_id: window,
            url: url.to_owned(),
            draws_quick_window: false,
        }))
        .await
}

/// The tab in front, whole.
fn front(shell: &FakeShell, subscription: u64) -> TabView {
    shell.window(subscription).tab.expect("a window has a tab")
}

/// The addresses of the window's tabs, in the order they stand.
fn hosts(shell: &FakeShell, subscription: u64) -> Vec<String> {
    shell
        .window(subscription)
        .tabs
        .iter()
        .map(|tab| tab.host.clone())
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

/// A shell with a window whose tab shows a page, in the app's own Space;
/// and a Space called Work, which no window shows. The window, its
/// subscription, the Space the window shows, and Work.
async fn a_window(shell: &mut FakeShell) -> (u64, u64, u64, u64) {
    shell.engine.page(HOME, "Example");
    shell.engine.page(BOARD, "The Board");
    shell.engine.page(NEWS, "A Story");
    shell.engine.page(MEET, "A Room");
    let (window, first, subscription) = shell.open_window().await;
    shell.submit(first, "example.com").await;
    let home = shell.window(subscription).space_id;
    let work = space(shell, "Work").await;
    (window, subscription, home, work)
}

#[test]
fn rules_are_asked_for_added_and_taken_away_and_are_tried_in_the_order_they_were_added() {
    run(async {
        let mut shell = FakeShell::fake();
        let (_window, _subscription, home, work) = a_window(&mut shell).await;
        assert_eq!(rules(&mut shell).await, Vec::<String>::new());

        let first = rule(
            &mut shell,
            "tracker.example.net",
            LinkRuleHow::Contains,
            work,
        )
        .await;
        // A rule's text is kept as one line, with no space round it.
        let second = rule(&mut shell, "  example.org/story \n", LinkRuleHow::Is, home).await;
        let third = rule(&mut shell, "meet", LinkRuleHow::Contains, work).await;
        assert!(first < second && second < third);
        assert_eq!(
            rules(&mut shell).await,
            [
                format!("{first} contains tracker.example.net -> {work}"),
                format!("{second} is example.org/story -> {home}"),
                format!("{third} contains meet -> {work}"),
            ]
        );

        // One is taken away: the others are as they were. It is not there to
        // take away again; nor is one that never was.
        assert!(matches!(
            remove(&mut shell, second).await,
            response::Kind::Ack(_)
        ));
        assert_eq!(
            rules(&mut shell).await,
            [
                format!("{first} contains tracker.example.net -> {work}"),
                format!("{third} contains meet -> {work}"),
            ]
        );
        assert_eq!(
            error_code(remove(&mut shell, second).await),
            "link_rule.unknown"
        );
        assert_eq!(
            error_code(remove(&mut shell, u64::MAX).await),
            "link_rule.unknown"
        );
        // One added afterwards is the last, with a number never used.
        let fourth = rule(&mut shell, "example.org/story", LinkRuleHow::Is, home).await;
        assert!(fourth > third);
        assert_eq!(rules(&mut shell).await.len(), 3);
    });
}

#[test]
fn a_rule_that_cannot_be_is_refused_by_its_code_and_nothing_is_added() {
    run(async {
        let mut shell = FakeShell::fake();
        let (_window, _subscription, home, work) = a_window(&mut shell).await;
        // Nothing to look for; more than a rule's text may be; no way of
        // looking; a Space there is not.
        for nothing in ["", "   ", "\n\t"] {
            assert_eq!(
                error_code(add(&mut shell, nothing, LinkRuleHow::Contains, work).await),
                "link_rule.pattern_empty"
            );
        }
        assert_eq!(
            error_code(add(&mut shell, &"a".repeat(2_049), LinkRuleHow::Contains, work).await),
            "link_rule.pattern_long"
        );
        assert_eq!(
            error_code(add(&mut shell, "meet", LinkRuleHow::Unspecified, work).await),
            "link_rule.how"
        );
        let unheard = shell
            .request(request::Kind::AddLinkRule(AddLinkRule {
                pattern: "meet".to_owned(),
                how: 7,
                space_id: work,
            }))
            .await;
        assert_eq!(error_code(unheard), "link_rule.how");
        assert_eq!(
            error_code(add(&mut shell, "meet", LinkRuleHow::Contains, work + 40).await),
            "space.unknown"
        );
        assert_eq!(rules(&mut shell).await, Vec::<String>::new());

        // As long as may be is taken. The same rule is not there twice,
        // however it was typed; one that differs in any of its three things
        // is another rule.
        rule(&mut shell, &"a".repeat(2_048), LinkRuleHow::Contains, work).await;
        rule(&mut shell, "meet", LinkRuleHow::Contains, work).await;
        assert_eq!(
            error_code(add(&mut shell, " meet ", LinkRuleHow::Contains, work).await),
            "link_rule.exists"
        );
        rule(&mut shell, "meet", LinkRuleHow::Is, work).await;
        rule(&mut shell, "meet", LinkRuleHow::Contains, home).await;
        rule(&mut shell, "Meet", LinkRuleHow::Contains, work).await;
        assert_eq!(rules(&mut shell).await.len(), 5);

        // Two hundred, and no more; one that is there is still said to be
        // there, and with one taken away there is room for one.
        for number in 0..195 {
            rule(
                &mut shell,
                &format!("site{number}.example"),
                LinkRuleHow::Contains,
                work,
            )
            .await;
        }
        assert_eq!(rules(&mut shell).await.len(), 200);
        assert_eq!(
            error_code(add(&mut shell, "one.more.example", LinkRuleHow::Contains, work).await),
            "link_rule.too_many"
        );
        assert_eq!(
            error_code(add(&mut shell, "meet", LinkRuleHow::Is, work).await),
            "link_rule.exists"
        );
        let last = rules(&mut shell).await.len();
        assert_eq!(last, 200);
        let one = rule_id(&rules(&mut shell).await[7]);
        assert!(matches!(
            remove(&mut shell, one).await,
            response::Kind::Ack(_)
        ));
        rule(&mut shell, "one.more.example", LinkRuleHow::Contains, work).await;
        assert_eq!(rules(&mut shell).await.len(), 200);
    });
}

/// The id a rule was said with.
fn rule_id(said: &str) -> u64 {
    said.split(' ').next().unwrap().parse().unwrap()
}

#[test]
fn an_address_from_another_app_opens_in_the_space_its_rule_names_which_the_window_then_shows() {
    run(async {
        let mut shell = FakeShell::fake();
        let (window, subscription, home, work) = a_window(&mut shell).await;
        let home_logins = front(&shell, subscription).login_set_id;
        rule(
            &mut shell,
            "tracker.example.net",
            LinkRuleHow::Contains,
            work,
        )
        .await;
        let loaded = loads(&shell);

        // The window shows the app's own Space. A link to the tracker comes:
        // the window shows Work, and the page is in a new tab in front
        // there, after the empty tab Work had, with Work's logins.
        let answer = open(&mut shell, window, BOARD).await;
        let response::Kind::TabOpened(opened) = answer else {
            panic!("expected the tab that opened, got {answer:?}");
        };
        let shown = shell.window(subscription);
        assert_eq!(shown.space_id, work);
        assert_eq!(hosts(&shell, subscription), ["", "tracker.example.net"]);
        let new = front(&shell, subscription);
        assert_eq!(new.tab_id, opened.tab_id);
        assert_eq!(new.address.clone().unwrap().url, BOARD);
        assert_eq!(new.title, "The Board");
        assert_ne!(new.login_set_id, home_logins, "with Work's own logins");
        // Only the link's page was loaded: nothing of the Space is woken by
        // being shown that way.
        assert_eq!(loads(&shell)[loaded.len()..], [BOARD.to_owned()]);

        // The Space the window showed has its row as it was.
        show(&mut shell, window, home).await;
        assert_eq!(hosts(&shell, subscription), ["example.com"]);

        // An address no rule means opens where the window is.
        let answer = open(&mut shell, window, NEWS).await;
        assert!(matches!(answer, response::Kind::TabOpened(_)), "{answer:?}");
        assert_eq!(shell.window(subscription).space_id, home);
        assert_eq!(
            hosts(&shell, subscription),
            ["example.com", "news.example.org"]
        );

        // It is after the tab that was in front of the rule's Space, which
        // need not be its last: Work is left with its first tab in front,
        // and another link for it comes while the window shows another Space.
        show(&mut shell, window, work).await;
        let first_of_work = shell.window(subscription).tabs[0].tab_id;
        shell.activate_tab(first_of_work).await;
        show(&mut shell, window, home).await;
        rule(&mut shell, "meet.example.org", LinkRuleHow::Contains, work).await;
        open(&mut shell, window, MEET).await;
        assert_eq!(shell.window(subscription).space_id, work);
        assert_eq!(
            hosts(&shell, subscription),
            ["", "meet.example.org", "tracker.example.net"]
        );
        assert_eq!(front(&shell, subscription).address.unwrap().url, MEET);
        // (Taken away again, for what follows.)
        let again = shell.window(subscription).tabs[1].tab_id;
        shell.close_tab(again).await;
        show(&mut shell, window, home).await;

        // Where the window shows the rule's Space already, it opens there,
        // after the tab in front.
        show(&mut shell, window, work).await;
        let answer = open(&mut shell, window, BOARD).await;
        assert!(matches!(answer, response::Kind::TabOpened(_)), "{answer:?}");
        assert_eq!(shell.window(subscription).space_id, work);
        assert_eq!(
            hosts(&shell, subscription),
            ["", "tracker.example.net", "tracker.example.net"]
        );
    });
}

#[test]
fn the_first_rule_that_means_an_address_is_the_one_in_the_order_they_were_added() {
    run(async {
        let mut shell = FakeShell::fake();
        let (window, subscription, home, work) = a_window(&mut shell).await;
        let play = space(&mut shell, "Play").await;
        // Three rules mean the room's address: the first added sends it.
        let first = rule(&mut shell, "example.org", LinkRuleHow::Contains, play).await;
        let second = rule(
            &mut shell,
            "meet.example.org/room/blue",
            LinkRuleHow::Is,
            work,
        )
        .await;
        rule(&mut shell, "MEET.", LinkRuleHow::Contains, home).await;
        open(&mut shell, window, MEET).await;
        assert_eq!(shell.window(subscription).space_id, play);
        // With the first taken away, the second: "is", whatever the scheme.
        remove(&mut shell, first).await;
        open(&mut shell, window, MEET).await;
        assert_eq!(shell.window(subscription).space_id, work);
        // An address the second is not, though it has all of it in it, goes
        // by the third: whose text is found whatever its capitals.
        open(
            &mut shell,
            window,
            "https://meet.example.org/room/blue/chat",
        )
        .await;
        assert_eq!(shell.window(subscription).space_id, home);
        // With the second gone too, the room goes by the third.
        show(&mut shell, window, play).await;
        remove(&mut shell, second).await;
        open(&mut shell, window, MEET).await;
        assert_eq!(shell.window(subscription).space_id, home);
        // And one that none of them means stays where the window is.
        show(&mut shell, window, play).await;
        open(&mut shell, window, BOARD).await;
        assert_eq!(shell.window(subscription).space_id, play);
    });
}

#[test]
fn nothing_but_an_address_from_another_app_is_sent_anywhere_by_a_rule() {
    run(async {
        let mut shell = FakeShell::fake();
        let (window, subscription, home, work) = a_window(&mut shell).await;
        rule(
            &mut shell,
            "tracker.example.net",
            LinkRuleHow::Contains,
            work,
        )
        .await;
        rule(&mut shell, "javascript", LinkRuleHow::Contains, work).await;

        // Typed in the field, and opened in a new tab by the person: where
        // the window is.
        let tab = front(&shell, subscription).tab_id;
        shell.submit(tab, BOARD).await;
        assert_eq!(shell.window(subscription).space_id, home);
        assert_eq!(front(&shell, subscription).address.unwrap().url, BOARD);
        shell.open_tab(window, BOARD).await;
        assert_eq!(shell.window(subscription).space_id, home);
        assert_eq!(
            hosts(&shell, subscription),
            ["tracker.example.net", "tracker.example.net"]
        );

        // What is no address of the web opens nothing, and moves nothing,
        // whatever a rule looks for.
        assert_eq!(
            error_code(open(&mut shell, window, "javascript:alert(1)").await),
            "address.not_web"
        );
        assert_eq!(shell.window(subscription).space_id, home);
        assert_eq!(hosts(&shell, subscription).len(), 2);

        // A private window is sent nowhere: it is refused what comes from
        // outside, as it was, and shows what it showed.
        let (private, _tab, private_subscription) = shell.open_private_window().await;
        let before = shell.window(private_subscription);
        assert_eq!(
            error_code(open(&mut shell, private, BOARD).await),
            "window.private"
        );
        let after = shell.window(private_subscription);
        assert!(after.private_window);
        assert_eq!(after.space_id, before.space_id);
        assert_eq!(after.tabs.len(), before.tabs.len());
        // A window there is not is refused first, as it was.
        assert_eq!(
            error_code(open(&mut shell, window + 400, BOARD).await),
            "window.unknown"
        );
    });
}

#[test]
fn what_guard_takes_off_an_address_from_outside_is_said_by_the_space_it_opens_in() {
    run(async {
        let mut shell = FakeShell::fake();
        let (window, subscription, home, work) = a_window(&mut shell).await;
        let followed = "https://tracker.example.net/board/7?view=mine&utm_source=mail";
        shell.engine.page(followed, "The Board");
        rule(
            &mut shell,
            "tracker.example.net",
            LinkRuleHow::Contains,
            work,
        )
        .await;

        // Guard is off for Work, and on for the Space the window shows: the
        // address opens in Work, as it was handed over.
        let off = shell
            .request(request::Kind::SetGuard(SetGuard {
                of: Some(set_guard::Of::SpaceId(work)),
                switch: GuardSwitch::Off.into(),
            }))
            .await;
        assert!(matches!(off, response::Kind::Ack(_)), "{off:?}");
        open(&mut shell, window, followed).await;
        assert_eq!(shell.window(subscription).space_id, work);
        assert_eq!(front(&shell, subscription).address.unwrap().url, followed);

        // On for Work, and off for the Space the window shows: it opens in
        // Work without what follows the click.
        show(&mut shell, window, home).await;
        for (of, switch) in [(work, GuardSwitch::On), (home, GuardSwitch::Off)] {
            let set = shell
                .request(request::Kind::SetGuard(SetGuard {
                    of: Some(set_guard::Of::SpaceId(of)),
                    switch: switch.into(),
                }))
                .await;
            assert!(matches!(set, response::Kind::Ack(_)), "{set:?}");
        }
        open(&mut shell, window, followed).await;
        assert_eq!(shell.window(subscription).space_id, work);
        assert_eq!(front(&shell, subscription).address.unwrap().url, BOARD);
    });
}

#[test]
fn rules_are_there_after_a_quit_and_send_an_address_as_they_did() {
    let folder = tempfile::tempdir().unwrap();
    let (work, first) = run(async {
        let mut shell = FakeShell::live(folder.path());
        let (_window, _subscription, _home, work) = a_window(&mut shell).await;
        let first = rule(
            &mut shell,
            "tracker.example.net",
            LinkRuleHow::Contains,
            work,
        )
        .await;
        rule(&mut shell, "example.org/story", LinkRuleHow::Is, work).await;
        (work, first)
    });
    run(async {
        let mut shell = FakeShell::live(folder.path());
        shell.engine.page(BOARD, "The Board");
        let (window, _tab, subscription) = shell.open_window().await;
        let said = rules(&mut shell).await;
        assert_eq!(said.len(), 2);
        assert_eq!(
            said[0],
            format!("{first} contains tracker.example.net -> {work}")
        );
        assert_ne!(shell.window(subscription).space_id, work);
        open(&mut shell, window, BOARD).await;
        assert_eq!(shell.window(subscription).space_id, work);
    });
}
