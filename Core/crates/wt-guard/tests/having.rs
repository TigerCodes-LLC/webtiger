//! Hidden by what a page has (082): of a list a person added, the rules
//! that hide for every site are found by the classes and ids a document
//! has, and those found by no name are for every document, so many of a
//! list and no more.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test's helpers fail the test the way its assertions do"
)]

use std::fmt::Write as _;

use wt_guard::{Guard, RuleCount, RuleList};

const SHOP: &str = "https://shop.example.com/basket?x=1";
const NEWS: &str = "https://news.example.org/story";
const OTHER: &str = "https://other.example.net/";

/// A list of one rule: this selector hidden on every site.
fn of_a_list(selector: &str) -> Guard {
    Guard::of([format!("##{selector}\n").as_str()], [])
}

#[test]
fn a_selector_is_found_by_the_first_class_or_id_outside_every_bracket() {
    // The selector as a list writes it; the names it is found by; and names
    // in it that it is not found by.
    let found: &[(&str, &[&str], &[&str])] = &[
        (".ad-banner", &[".ad-banner"], &["#ad-banner", ".ad"]),
        ("#sponsored", &["#sponsored"], &[".sponsored"]),
        (".ad-banner > img", &[".ad-banner"], &[".img"]),
        // What an element must not have is not what the rule is found by.
        (".ad-banner:not(.kept)", &[".ad-banner"], &[".kept"]),
        // The first of them: one name is enough to find a rule by.
        ("div#sponsored.wide", &["#sponsored"], &[".wide"]),
        ("div.wide#sponsored", &[".wide"], &["#sponsored"]),
        ("ins.adsbygoogle", &[".adsbygoogle"], &[".ins"]),
        // Several, with commas between: found by any of them.
        (".a-side, .b-side", &[".a-side", ".b-side"], &[".side"]),
        (".a-side, .a-side > b", &[".a-side"], &[]),
        // A comma inside brackets is not between two selectors.
        (":is(.one, .two) .three", &[".three"], &[".one", ".two"]),
        // Inside square brackets it is no name at all.
        ("a[href*=\".ads.\"].tracked", &[".tracked"], &[".ads"]),
        ("div[title=\"a]b\"].closed", &[".closed"], &[".b"]),
        // What is between quotes is read to the quote that ends it, whatever
        // is in it: a bracket, a name, a quote that is escaped.
        ("div[title=\"a].inside\"].after", &[".after"], &[".inside"]),
        (
            "div[title=\"a\\\"].inside\"].after",
            &[".after"],
            &[".inside"],
        ),
        ("div[title='a].inside'].after", &[".after"], &[".inside"]),
        // A name's letters: `-` and `_` among them.
        (".ad_box", &[".ad_box"], &[".ad"]),
        // An escaped dot in an element's name begins no class.
        ("x\\.y .real", &[".real"], &[".y"]),
        // After a colon that is not a bracket: still outside.
        (".listing:nth-child(2n+1)", &[".listing"], &[]),
        ("li:nth-child(2n+1) .inner", &[".inner"], &[]),
    ];
    for (selector, names, not_names) in found {
        let guard = of_a_list(selector);
        assert!(
            guard.hides(OTHER).is_empty(),
            "{selector} is not for a page whatever it has"
        );
        for name in *names {
            assert_eq!(
                guard.hides_having(OTHER, name).len(),
                1,
                "{selector} by {name}"
            );
        }
        for name in *not_names {
            assert!(
                guard.hides_having(OTHER, name).is_empty(),
                "{selector} not by {name}"
            );
        }
        assert!(
            guard
                .hides_having(OTHER, ".nothing-like-it\n#nor-this")
                .is_empty()
        );
        // The page's every name at once: the rule, once.
        let all = names.join("\n");
        assert_eq!(
            guard.hides_having(OTHER, &all).len(),
            1,
            "{selector} by {all:?}"
        );
    }
}

#[test]
fn a_selector_with_no_such_name_is_found_by_nothing_and_is_for_every_document() {
    for selector in [
        "[data-ad-slot]",
        "a[href^=\"https://ads.example.com/\"]",
        "a[href*=\".ads.\"]",
        "a[href*=\"#promo\"]",
        "div:not(.kept)",
        ":is(.one, .two)",
        // Several, one of which has no name: a page with none of the names
        // may still have what the other half names.
        ".a-side, [data-ad]",
        "[data-ad], .a-side",
        "aside",
    ] {
        let guard = of_a_list(selector);
        assert_eq!(
            guard.hides(OTHER).len(),
            1,
            "{selector} is for every document"
        );
        for name in [".a-side", ".kept", ".one", ".ads", "#promo", ".data-ad"] {
            assert!(
                guard.hides_having(OTHER, name).is_empty(),
                "{selector} not by {name}"
            );
        }
    }
}

#[test]
fn a_name_is_read_as_css_writes_it_and_capitals_are_not_minded() {
    // An escaped letter is the letter; by its number too.
    for selector in [".ad\\:top", ".ad\\3a top", ".ad\\3atop"] {
        let guard = of_a_list(selector);
        assert_eq!(guard.hides_having(OTHER, ".ad:top").len(), 1, "{selector}");
        assert!(guard.hides_having(OTHER, ".ad").is_empty(), "{selector}");
    }
    // Letters beyond ASCII are a name's own.
    assert_eq!(of_a_list(".été").hides_having(OTHER, ".été").len(), 1);
    // Capitals: the rule's, and the page's.
    let guard = of_a_list(".AdBanner");
    for name in [".adbanner", ".AdBanner", ".ADBANNER"] {
        assert_eq!(guard.hides_having(OTHER, name), [".AdBanner"], "{name}");
    }
    assert_eq!(
        of_a_list("#Sponsored")
            .hides_having(OTHER, "#sponsored")
            .len(),
        1
    );
    // A class is not an id of the same letters.
    assert!(of_a_list(".same").hides_having(OTHER, "#same").is_empty());
}

#[test]
fn only_a_lists_rules_for_every_site_are_found_by_what_a_page_has() {
    let list = "##.ad\nshop.example.com##.promo\n##[data-ad]\n";
    let guard = Guard::of([list], ["##.mine\n###mine\n"]);
    // Whatever a page has: a person's own rules, a list's for the page's
    // site, and a list's that are found by nothing.
    assert_eq!(guard.hides(SHOP), [".promo", "[data-ad]", ".mine", "#mine"]);
    assert_eq!(guard.hides(NEWS), ["[data-ad]", ".mine", "#mine"]);
    // By what it has: the list's rule for every site, and nothing that was
    // given already.
    assert_eq!(
        guard.hides_having(SHOP, ".ad\n.promo\n.mine\n#mine\n.data-ad"),
        [".ad"]
    );
    // With no list, nothing is found by anything.
    assert!(
        Guard::with_rules(["##.ad\n"])
            .hides_having(SHOP, ".ad")
            .is_empty()
    );
    assert!(Guard::with_rules([""]).hides_having(SHOP, ".ad").is_empty());
}

#[test]
fn exceptions_and_the_sites_a_rule_is_not_for_hold_for_what_is_found_by_name() {
    let list = "##.ad\n~news.example.org##.side\nshop.example.com#@#.ad\n##[data-ad]\n~news.example.org##[data-side]\n";
    let guard = Guard::of([list], ["other.example.net#@#[data-ad]\n"]);
    // Not for the site it says it is not for; excepted on the site an
    // exception names, and under it; whoever's the exception is.
    assert_eq!(guard.hides_having(SHOP, ".ad\n.side"), [".side"]);
    assert_eq!(
        guard.hides_having("https://www.shop.example.com/", ".ad\n.side"),
        [".side"]
    );
    assert_eq!(guard.hides_having(NEWS, ".ad\n.side"), [".ad"]);
    assert_eq!(
        guard.hides_having("https://m.news.example.org/", ".ad\n.side"),
        [".ad"]
    );
    assert_eq!(guard.hides_having(OTHER, ".ad\n.side"), [".ad", ".side"]);
    // The same of what is found by nothing.
    assert_eq!(guard.hides(SHOP), ["[data-ad]", "[data-side]"]);
    assert_eq!(guard.hides(NEWS), ["[data-ad]"]);
    assert_eq!(guard.hides(OTHER), ["[data-side]"]);
}

#[test]
fn what_is_found_is_said_in_the_order_written_each_once() {
    let first = "##.b-thing\n##.a-thing\n##.a-thing, .b-thing\n";
    let second = "##.a-thing\n##.c-thing > .a-thing\n";
    let guard = Guard::of([first, second], []);
    // Whatever order the names are asked in, and however often.
    for names in [
        ".a-thing\n.b-thing\n.c-thing",
        ".c-thing\n.b-thing\n.a-thing\n.a-thing\n.b-thing",
    ] {
        assert_eq!(
            guard.hides_having(OTHER, names),
            [
                ".b-thing",
                ".a-thing",
                ".a-thing, .b-thing",
                ".c-thing > .a-thing"
            ],
            "{names:?}"
        );
    }
    // A rule that is several is given where the page has any of its names.
    assert_eq!(
        guard.hides_having(OTHER, ".b-thing"),
        [".b-thing", ".a-thing, .b-thing"]
    );
    assert_eq!(
        guard.hides_having(OTHER, ".c-thing"),
        [".c-thing > .a-thing"]
    );
}

#[test]
fn what_is_no_name_and_what_is_no_page_find_nothing() {
    let guard = Guard::of(["##.ad\n###ad\n"], []);
    assert_eq!(guard.hides_having(OTHER, ".ad\n#ad"), [".ad", "#ad"]);
    // Lines that are no names; blank ones; with spaces about them.
    assert!(guard.hides_having(OTHER, "").is_empty());
    assert!(
        guard
            .hides_having(OTHER, "ad\n.\n#\n\n   \n. ad\nad.ad")
            .is_empty()
    );
    assert_eq!(guard.hides_having(OTHER, "  .ad  \r\n\r\n"), [".ad"]);
    // A page that is nobody's, and what is no address.
    for page in [
        "",
        "about:blank",
        "data:text/html,x",
        "not an address",
        "null",
    ] {
        assert!(guard.hides_having(page, ".ad").is_empty(), "{page:?}");
    }
}

#[test]
fn no_more_of_one_lists_rules_found_by_nothing_are_given_than_two_thousand() {
    let mut long = String::new();
    for n in 0..2_005 {
        writeln!(long, "##[data-slot=\"{n}\"]").unwrap();
    }
    long.push_str("##.found-by-name\n");
    let short = "##[data-other]\n";
    // Of the long list, two thousand; of the list after it, its own.
    let guard = Guard::of([long.as_str(), short], []);
    let given = guard.hides(OTHER);
    assert_eq!(given.len(), 2_001);
    assert_eq!(given.first().copied(), Some("[data-slot=\"0\"]"));
    assert!(given.contains(&"[data-slot=\"1999\"]"));
    assert!(
        !given.contains(&"[data-slot=\"2000\"]"),
        "the first past the bound is left out"
    );
    assert_eq!(given.last().copied(), Some("[data-other]"));
    // What is found by a name is not counted against the bound.
    assert_eq!(
        guard.hides_having(OTHER, ".found-by-name"),
        [".found-by-name"]
    );
    // The count of the list by itself says so: where each page is asked,
    // five are lines Guard cannot use; in a list an engine holds, none.
    let asked = RuleCount::of_a_list(&long, false);
    assert_eq!((asked.in_force, asked.unused), (2_001, 5));
    let listed = RuleCount::of_a_list(&long, true);
    assert_eq!((listed.in_force, listed.unused), (2_006, 0));
    assert_eq!(RuleList::of_rules([long.as_str()]).kept, 2_006);
    // A person's own are all given, however many.
    let own = Guard::with_rules([long.as_str()]);
    assert_eq!(own.hides(OTHER).len(), 2_006);
    let counted = RuleCount::of_rules(&long, false);
    assert_eq!((counted.in_force, counted.unused), (2_006, 0));
}

/// A list has tens of thousands of rules for every site, and a document
/// asks about the names it has as it comes to have them: the rules are found
/// by name, and not by going through them all. (A time depends on the
/// machine: this holds only that what takes a part of a second does not take
/// minutes.)
#[test]
fn rules_are_found_by_name_among_a_lists_tens_of_thousands() {
    use std::time::{Duration, Instant};
    let mut list = String::new();
    for n in 0..40_000 {
        writeln!(list, "##.ad-slot-{n}").unwrap();
        if n % 4 == 0 {
            writeln!(list, "###ad-frame-{n} > .inner").unwrap();
        }
    }
    let guard = Guard::of([list.as_str()], []);
    // A page's names: fifteen hundred, of which every tenth is one a rule
    // is found by.
    let mut names = String::new();
    for n in 0..1_500 {
        if n % 10 == 0 {
            writeln!(names, ".ad-slot-{}", n * 20).unwrap();
        } else {
            writeln!(names, ".page-own-{n}").unwrap();
        }
    }
    let started = Instant::now();
    for round in 0..200 {
        assert_eq!(guard.hides_having(OTHER, &names).len(), 150);
        assert!(
            started.elapsed() < Duration::from_secs(30),
            "{round} questions took {:?}",
            started.elapsed()
        );
    }
    assert_eq!(
        guard.hides_having(OTHER, "#ad-frame-400"),
        ["#ad-frame-400 > .inner"]
    );
}

/// What a question takes, to be read and not held: `cargo test -p wt-guard
/// --release --test having -- --ignored --nocapture`.
#[test]
#[ignore = "a measure, printed"]
fn measure_a_question_by_names() {
    use std::time::Instant;
    let mut list = String::new();
    for n in 0..15_000 {
        writeln!(list, "##.ad-slot-{n}").unwrap();
    }
    let made = Instant::now();
    let guard = Guard::of([list.as_str()], []);
    println!("made of 15,000 rules found by name in {:?}", made.elapsed());
    for count in [75, 1_546, 5_046] {
        let mut names = String::new();
        for n in 0..count {
            if n % 10 == 0 {
                writeln!(names, ".ad-slot-{}", n * 2).unwrap();
            } else {
                writeln!(names, ".page-own-{n}").unwrap();
            }
        }
        let started = Instant::now();
        let mut found = 0;
        for _ in 0..100 {
            found = guard.hides_having(OTHER, &names).len();
        }
        println!(
            "{count} names: {found} selectors, {:?} a question",
            started.elapsed() / 100
        );
    }
}
