//! Guard made of the lists a person added and of their own rules (081): one
//! set for requests, with a person's exceptions over a list's rules; and for
//! what is hidden in a page, a person's rules all asked about, a list's for
//! named sites found by the page's site, and a list's for every site not
//! among what every page of a site is given (they are found by what a page
//! has in it: 082, `having.rs`).
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test's helpers fail the test the way its assertions do"
)]

use wt_guard::{Guard, Kind, RuleCount, RuleList, Verdict};

const SHOP: &str = "https://shop.example.com/basket?x=1";
const NEWS: &str = "https://news.example.org/story";

/// What a blocker hides in a page.
fn hidden(guard: &Guard, page: &str) -> Vec<String> {
    guard.hides(page).into_iter().map(str::to_owned).collect()
}

fn verdict(guard: &Guard, url: &str) -> Verdict {
    guard.decide(url, NEWS, Kind::Script)
}

#[test]
fn the_lists_and_a_persons_rules_are_one_set_for_requests() {
    let list = "! Title: A list\n||ads.tracker.example.net^\n||metrics.example.org^\n";
    let another = "||banners.example.net^\n@@||metrics.example.org/needed.js\n";
    let own = "@@||ads.tracker.example.net/consent.js\n||mine.example.net^\n";
    let guard = Guard::of([list, another], [own]);
    // What a list refuses is refused; and a person's own rule beside them.
    assert_eq!(
        verdict(&guard, "https://ads.tracker.example.net/show.js"),
        Verdict::Block
    );
    assert_eq!(
        verdict(&guard, "https://banners.example.net/b.js"),
        Verdict::Block
    );
    assert_eq!(
        verdict(&guard, "https://mine.example.net/x.js"),
        Verdict::Block
    );
    // A person's exception lets by what a list refuses; and one list's
    // exception what another refuses.
    assert_eq!(
        verdict(&guard, "https://ads.tracker.example.net/consent.js"),
        Verdict::Allow
    );
    assert_eq!(
        verdict(&guard, "https://metrics.example.org/needed.js"),
        Verdict::Allow
    );
    assert_eq!(
        verdict(&guard, "https://metrics.example.org/other.js"),
        Verdict::Block
    );
    assert_eq!(
        verdict(&guard, "https://cdn.example.org/app.js"),
        Verdict::Allow
    );

    // The lists alone, and a person's rules alone.
    let lists_only = Guard::of([list, another], []);
    assert_eq!(
        verdict(&lists_only, "https://ads.tracker.example.net/consent.js"),
        Verdict::Block
    );
    assert_eq!(
        verdict(&lists_only, "https://mine.example.net/x.js"),
        Verdict::Allow
    );
    let own_only = Guard::of([], [own]);
    assert_eq!(
        verdict(&own_only, "https://ads.tracker.example.net/show.js"),
        Verdict::Allow
    );
    assert_eq!(
        verdict(&own_only, "https://mine.example.net/x.js"),
        Verdict::Block
    );
    // With neither, and with texts of nothing, nothing is refused.
    for none in [Guard::of([], []), Guard::of(["", "\n"], [""])] {
        assert_eq!(
            verdict(&none, "https://ads.tracker.example.net/show.js"),
            Verdict::Allow
        );
        assert!(hidden(&none, SHOP).is_empty());
    }
}

#[test]
fn a_lists_rules_that_hide_for_named_sites_are_answered_for_a_page_and_those_for_every_site_by_what_it_has()
 {
    let text = "##.ad\nshop.example.com##.promo\n~news.example.org##.side\nexample.com,news.example.org##.both\n";
    // As a list: what names the page's site, or a name it is under. Its
    // rules for every site are not for a page whatever it has in it: they
    // are found by what it has (082).
    let guard = Guard::of([text], ["##.mine\n"]);
    assert_eq!(hidden(&guard, SHOP), [".promo", ".both", ".mine"]);
    assert_eq!(hidden(&guard, NEWS), [".both", ".mine"]);
    assert_eq!(hidden(&guard, "https://other.example.net/"), [".mine"]);
    assert_eq!(
        guard.hides_having(SHOP, ".ad\n.side\n.promo\n.mine"),
        [".ad", ".side"]
    );
    assert_eq!(guard.hides_having(NEWS, ".ad\n.side"), [".ad"]);
    // As a person's own rules, the same text is answered whole.
    let own = Guard::with_rules([text]);
    assert_eq!(hidden(&own, SHOP), [".ad", ".promo", ".side", ".both"]);
    assert_eq!(hidden(&own, NEWS), [".ad", ".both"]);
    assert_eq!(hidden(&own, "https://other.example.net/"), [".ad", ".side"]);
    assert!(
        own.hides_having(SHOP, ".ad\n.side").is_empty(),
        "and nothing of it waits to be found"
    );
    // An engine that holds a list has all of it, whoever's the rules are.
    let listed = RuleList::of_rules([text, "##.mine\n"]);
    for selector in [".ad", ".promo", ".side", ".both", ".mine"] {
        assert!(
            listed
                .rules
                .contains(&format!("\"selector\":\"{selector}\"")),
            "{selector} is in the list"
        );
    }
    assert_eq!((listed.kept, listed.left_out), (5, 0));
}

#[test]
fn a_rule_for_named_sites_is_found_by_the_pages_host_and_by_each_name_it_is_under() {
    let list = "example.com##.a\nshop.example.com##.b\nwww.shop.example.com##.c\nother.example.net##.d\ncom##.e\n";
    let guard = Guard::of([list], []);
    assert_eq!(
        hidden(&guard, "https://www.shop.example.com/"),
        [".a", ".b", ".c", ".e"]
    );
    assert_eq!(
        hidden(&guard, "https://shop.example.com/"),
        [".a", ".b", ".e"]
    );
    assert_eq!(hidden(&guard, "https://example.com/"), [".a", ".e"]);
    assert_eq!(hidden(&guard, "https://other.example.net/x"), [".d"]);
    // A host that only begins or ends like a site is not under it.
    assert!(hidden(&guard, "https://example.com.evil.example.net/").is_empty());
    assert_eq!(hidden(&guard, "https://notexample.com/"), [".e"]);
    assert_eq!(hidden(&guard, "https://ample.com/"), [".e"]);
    // A page that is nobody's site has nothing hidden.
    assert!(hidden(&guard, "about:blank").is_empty());
    // A rule that names a site and is not for a name under it holds as written.
    let guard = Guard::of(["example.com,~www.example.com##.f\n"], []);
    assert_eq!(hidden(&guard, "https://shop.example.com/"), [".f"]);
    assert!(hidden(&guard, "https://www.example.com/").is_empty());
    // A rule that names several of the names a host is under is said once.
    let guard = Guard::of(
        ["example.com,shop.example.com,www.shop.example.com##.g\n"],
        [],
    );
    assert_eq!(hidden(&guard, "https://www.shop.example.com/"), [".g"]);
}

#[test]
fn what_is_hidden_is_said_in_the_order_written_each_once_across_lists_and_a_persons_rules() {
    let first = "shop.example.com##.x\nshop.example.com##.w\n";
    let second = "shop.example.com##.x\nshop.example.com##.y\n";
    let own = "##.x\n##.z\nshop.example.com##.w\n";
    let guard = Guard::of([first, second], [own]);
    assert_eq!(hidden(&guard, SHOP), [".x", ".w", ".y", ".z"]);
    assert_eq!(hidden(&guard, NEWS), [".x", ".z"]);
}

#[test]
fn an_exception_is_over_every_rule_that_names_the_same_thing_whoevers_it_is() {
    // A person's exception shows what a list hides, on the site it names.
    let guard = Guard::of(
        ["shop.example.com,news.example.org##.promo\n"],
        ["shop.example.com#@#.promo\n"],
    );
    assert!(hidden(&guard, SHOP).is_empty());
    assert_eq!(hidden(&guard, NEWS), [".promo"]);
    // And a list's exception takes a site out of a person's rule.
    let guard = Guard::of(["shop.example.com#@#.mine\n"], ["##.mine\n"]);
    assert!(hidden(&guard, SHOP).is_empty());
    assert_eq!(hidden(&guard, NEWS), [".mine"]);
    // In the list an engine holds, the same.
    let listed = RuleList::of_rules(["shop.example.com#@#.mine\n", "##.mine\n"]);
    assert!(
        listed
            .rules
            .contains("\"unless-domain\":[\"*shop.example.com\"]")
    );
}

#[test]
fn a_lists_lines_are_counted_by_what_is_in_force_on_each_kind_of_engine() {
    let list = "! Title: A list\n[Adblock Plus 2.0]\n||ads.example.com^\n##.ad\n~news.example.org##.side\nshop.example.com##.promo\nshop.example.com#@#.ad\nshop.example.com##+js(nowebrtc)\n";
    // Where each page is asked what is hidden: a list's rules for every site
    // are found by what a page has (082), and are in force there too.
    let asked = RuleCount::of_a_list(list, false);
    assert_eq!((asked.in_force, asked.unused), (5, 1));
    // As a list an engine holds: every rule that hides is in force.
    let listed = RuleCount::of_a_list(list, true);
    assert_eq!((listed.in_force, listed.unused), (5, 1));
    // The same text as a person's own rules: all that hide are in force, on either.
    let own = RuleCount::of_rules(list, false);
    assert_eq!((own.in_force, own.unused), (5, 1));
    assert_eq!(RuleCount::of_rules(list, true), listed);
    // A list of nothing, and of comments, counts nothing.
    for nothing in ["", "! Title: Nothing\n\n"] {
        let count = RuleCount::of_a_list(nothing, false);
        assert_eq!((count.in_force, count.unused), (0, 0));
    }
}

/// A public list has tens of thousands of rules that hide, and Android asks
/// what is hidden as every document starts: the rules for a page's site are
/// found by its name, and not by going through them all. (A time depends on
/// the machine: this holds only that what takes a part of a second does not
/// take minutes, as 080's test of what a question costs does.)
#[test]
fn what_is_hidden_is_found_by_the_pages_site_among_a_lists_tens_of_thousands() {
    use std::fmt::Write as _;
    use std::time::{Duration, Instant};
    let mut list = String::new();
    for n in 0..15_000 {
        writeln!(list, "##.ad-slot-{n}").unwrap();
    }
    for n in 0..60_000 {
        writeln!(
            list,
            "site{}.example.com,shop{n}.example.org##.promo-{n}",
            n % 9_000
        )
        .unwrap();
    }
    let guard = Guard::of([list.as_str()], ["##.mine\n"]);
    let started = Instant::now();
    for round in 0..3_000 {
        let page = format!("https://www.site{}.example.com/", round % 9_000);
        let found = guard.hides(&page);
        // Its own six or seven of the sixty thousand, and a person's own rule.
        assert!((7..=8).contains(&found.len()), "{} at {page}", found.len());
        assert_eq!(found.last().copied(), Some(".mine"));
        // And a site that one rule names, whose name is early among the names.
        let found = guard.hides(&format!("https://shop{round}.example.org/"));
        assert_eq!(found, [format!(".promo-{round}").as_str(), ".mine"]);
        assert!(
            started.elapsed() < Duration::from_secs(30),
            "{round} questions took {:?}",
            started.elapsed()
        );
    }
    assert_eq!(guard.hides("https://nobody.example.net/"), [".mine"]);
}
