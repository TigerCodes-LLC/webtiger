//! What Guard's rules hide (080): the rules that name part of a page by a
//! selector. Which pages a rule is for; what an exception does; which lines
//! are taken, and how a selector is handed on; and the list WebKit is given
//! of them, with the list's own reckoning of what it could not say.
//!
//! What an engine does with a selector is not known from any of this: that
//! is the adapter suites', against the engines.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test's helpers fail the test the way its assertions do"
)]

#[path = "support/corpus.rs"]
mod support;

use serde_json::Value;
use support::{fixture, fixture_path};
use wt_guard::{Guard, RuleCount, RuleList};

const SHOP: &str = "https://shop.example.com/basket?x=1";
const UNDER_SHOP: &str = "https://www.eu.shop.example.com/";
const NEWS: &str = "https://news.example.org/story";
const OTHER: &str = "https://other.example.net/";

/// What rules hide in a page.
fn hidden(rules: &str, page: &str) -> Vec<String> {
    Guard::with_rules([rules])
        .hides(page)
        .into_iter()
        .map(str::to_owned)
        .collect()
}

/// The list of some rules, as JSON; nothing when there is no list.
fn list(rules: &str) -> Vec<Value> {
    let made = RuleList::of_rules([rules]);
    if made.is_empty() {
        return Vec::new();
    }
    serde_json::from_str::<Value>(&made.rules)
        .unwrap()
        .as_array()
        .unwrap()
        .clone()
}

/// A rule of a list that hides: its selector, and the sites it is for
/// ("if") or not for ("unless"), as WebKit's form writes them.
fn hides_in(list: &[Value]) -> Vec<(String, String)> {
    list.iter()
        .filter(|rule| rule["action"]["type"] == "css-display-none")
        .map(|rule| {
            let sites = |key: &str| {
                rule["trigger"][key].as_array().map(|sites| {
                    let sites: Vec<&str> = sites.iter().map(|s| s.as_str().unwrap()).collect();
                    format!("{key} {}", sites.join(" "))
                })
            };
            assert_eq!(rule["trigger"]["url-filter"], ".*", "every address");
            (
                rule["action"]["selector"].as_str().unwrap().to_owned(),
                sites("if-domain")
                    .or_else(|| sites("unless-domain"))
                    .unwrap_or_else(|| "every".to_owned()),
            )
        })
        .collect()
}

#[test]
fn what_a_rule_names_is_hidden_in_pages_of_its_sites_and_of_names_under_them() {
    let rules = "##.box\nshop.example.com##.offer\n~shop.example.com##.newsletter\nshop.example.com,news.example.org##.promo\n";
    // On the site: what is for every site, for it, and for it among others.
    assert_eq!(hidden(rules, SHOP), [".box", ".offer", ".promo"]);
    // A name under the site is the site's: so is a rule that is not for it.
    assert_eq!(hidden(rules, UNDER_SHOP), [".box", ".offer", ".promo"]);
    assert_eq!(hidden(rules, NEWS), [".box", ".newsletter", ".promo"]);
    assert_eq!(hidden(rules, OTHER), [".box", ".newsletter"]);
    // A site is a host and the names under it, and nothing that only ends
    // as it does; whatever the scheme, the port, the path and the case.
    assert_eq!(
        hidden(rules, "https://notshop.example.com/"),
        [".box", ".newsletter"]
    );
    assert_eq!(
        hidden(rules, "http://SHOP.example.com:8080/a/b?c#d"),
        [".box", ".offer", ".promo"]
    );
    assert_eq!(
        hidden("SHOP.Example.COM##.offer", SHOP),
        [".offer"],
        "a site is written in any case"
    );
    // A host that is a number is a site as any other.
    assert_eq!(
        hidden("127.0.0.1##.box", "http://127.0.0.1:8080/boxed"),
        [".box"]
    );
    assert_eq!(
        hidden("127.0.0.1##.box", "http://localhost:8080/boxed"),
        [] as [&str; 0]
    );
}

#[test]
fn a_site_whose_name_is_not_ascii_is_named_as_an_address_has_it() {
    // A page's host is in an address as ASCII says it: a rule names it so.
    let page = "https://bücher.example.com/regal";
    assert_eq!(hidden("xn--bcher-kva.example.com##.box", page), [".box"]);
    assert_eq!(hidden("example.com##.box", page), [".box"]);
    // Written as it is read, it is no host's name here, and no rule.
    assert!(hidden("bücher.example.com##.box", page).is_empty());
    // A rule's site is in small letters whatever it was written in, as a
    // page's host is.
    assert_eq!(hidden("Shop.Example.COM##.box", SHOP), [".box"]);
    assert_eq!(
        hidden("shop.example.com##.box", "https://SHOP.example.com/"),
        [".box"]
    );
}

#[test]
fn a_sites_name_is_as_long_as_a_hosts_can_be_and_no_longer() {
    // A part of sixty-three letters is a part; of sixty-four, none.
    let part = "a".repeat(63);
    let page = format!("https://{part}.example.com/");
    assert_eq!(
        hidden(&format!("{part}.example.com##.box"), &page),
        [".box"]
    );
    assert!(hidden(&format!("a{part}.example.com##.box"), &page).is_empty());
    // A name of two hundred and fifty-three letters is a name; of one more, none.
    let long = format!(
        "{}.{}.{}.{}",
        "b".repeat(63),
        "c".repeat(63),
        "d".repeat(63),
        "e".repeat(61)
    );
    assert_eq!(long.len(), 253);
    assert_eq!(
        hidden(&format!("{long}##.box"), &format!("https://{long}/")),
        [".box"]
    );
    let longer = format!(
        "{}.{}.{}.{}",
        "b".repeat(63),
        "c".repeat(63),
        "d".repeat(63),
        "e".repeat(62)
    );
    assert!(hidden(&format!("{longer}##.box"), "https://shop.example.com/").is_empty());
    assert_eq!(
        RuleCount::of_rules(&format!("{longer}##.box"), false).unused,
        1
    );
}

#[test]
fn each_selector_is_said_once_in_the_order_it_was_written() {
    let rules = "##.b\n##.a\nshop.example.com##.b\n##.c\n##.a\n";
    assert_eq!(hidden(rules, SHOP), [".b", ".a", ".c"]);
    // A rule that is not for this site settles nothing here of what it
    // names: the rule after it, which is for this site, hides it.
    let rules = "news.example.org##.box\n~shop.example.com##.box\nshop.example.com##.box\n";
    assert_eq!(hidden(rules, SHOP), [".box"]);
    assert_eq!(hidden(rules, NEWS), [".box"]);
    // Lists of rules are one set of rules.
    let guard = Guard::with_rules(["##.one\n", "shop.example.com##.two\n##.one\n"]);
    assert_eq!(guard.hides(SHOP), [".one", ".two"]);
    assert_eq!(guard.hides(OTHER), [".one"]);
}

#[test]
fn a_page_that_is_nobodys_site_has_nothing_hidden() {
    let guard = Guard::with_rules(["##.box\n"]);
    for page in [
        "",
        "about:blank",
        "data:text/html,<p>",
        "not an address",
        "file:///tmp/a.html",
    ] {
        assert!(guard.hides(page).is_empty(), "{page:?}");
    }
    // And with no rules, or none that hide, nothing is hidden anywhere.
    assert!(Guard::with_rules([]).hides(SHOP).is_empty());
    assert!(Guard::default().hides(SHOP).is_empty());
    assert!(
        Guard::with_rules(["||ads.example.net^\n"])
            .hides(SHOP)
            .is_empty()
    );
}

#[test]
fn an_exception_takes_a_site_out_of_the_rules_that_name_the_same_thing() {
    let rules = "##.cookie\nnews.example.org#@#.cookie\nshop.example.com,news.example.org##.rail\nnews.example.org#@#.rail\n##.other\n";
    assert_eq!(hidden(rules, SHOP), [".cookie", ".rail", ".other"]);
    assert_eq!(hidden(rules, NEWS), [".other"]);
    assert_eq!(hidden(rules, "https://live.news.example.org/"), [".other"]);
    assert_eq!(hidden(rules, OTHER), [".cookie", ".other"]);

    // Wherever it stands among the rules.
    assert_eq!(
        hidden("news.example.org#@#.cookie\n##.cookie\n", NEWS),
        [] as [&str; 0]
    );
    // It names a thing as its rule does, to the letter: another selector is
    // another thing.
    assert_eq!(
        hidden("##.cookie\nnews.example.org#@#div.cookie\n", NEWS),
        [".cookie"]
    );
}

#[test]
fn an_exception_with_no_rule_to_take_from_does_nothing_anywhere() {
    for rules in [
        "news.example.org#@#.cookie\n",
        "news.example.org#@#.cookie\n##.other\n",
    ] {
        // (The blocker's library, converting for WebKit, makes of such a
        // line a rule that hides on every other site: not taken from it.)
        let others: Vec<String> = hidden(rules, OTHER)
            .into_iter()
            .filter(|s| s == ".cookie")
            .collect();
        assert!(others.is_empty(), "{rules:?}");
        assert!(
            !hides_in(&list(rules))
                .iter()
                .any(|(selector, _)| selector == ".cookie"),
            "{rules:?}"
        );
    }
}

#[test]
fn a_selector_is_handed_on_as_the_reader_of_css_wrote_it_out() {
    for (written, read) in [
        (".box", ".box"),
        ("#side", "#side"),
        ("div.box  >  p", "div.box > p"),
        (".box,.other", ".box, .other"),
        ("[class^='b']", "[class^=\"b\"]"),
        (".box /* a comment */", ".box"),
        ("DIV.Box", "DIV.Box"),
        (".bóx", ".bóx"),
    ] {
        assert_eq!(hidden(&format!("##{written}"), SHOP), [read], "{written}");
    }
}

#[test]
fn what_does_more_than_hide_and_what_is_no_selector_is_not_taken() {
    for line in [
        // What reads a page's text or shape, in the lists' own words.
        "##.box:has-text(Sponsored)",
        "##.box:contains(Sponsored)",
        "##.box:upward(2)",
        "##.box:matches-css(display: block)",
        "##.box:matches-attr(a=b)",
        "##.box:xpath(//div)",
        "##.box:-abp-has(p)",
        "shop.example.com#?#.box:has-text(x)",
        // What changes a page: a style, a removal, a script.
        "shop.example.com##.box:style(color: red)",
        "shop.example.com#$#.box { color: red }",
        "##.box:remove()",
        "##+js(nowebrtc)",
        "shop.example.com##+js(set-constant, a, 1)",
        // What is no selector.
        "##.box{",
        "##.box}",
        "##<<<",
        "##",
        "## ",
        "##.a..b",
        "##div[",
        "##@media",
        "##.box; color: red",
        "##.box { display: block }",
        // A name after a colon that is not one of CSS's own that the
        // engines take: nobody's, or one engine's.
        "##:nonsense",
        "##.box:nonsense(x)",
        "##.box::nonsense",
        "##.box:-webkit-any(div)",
        "##.box:-moz-any(div)",
        "##.box:not(:nonsense)",
        // Sites that are no hosts: a company's every country, a name that
        // is not ASCII, a pattern.
        "shop.*##.box",
        "bücher.example##.box",
        "*.example.com##.box",
        "shop.example.com/path##.box",
        // A site's name longer than a host's can be, or with a part of it
        // longer than a part can be.
        "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa.example.com##.box",
        // A site's name with a mark in it that is no letter, digit or
        // hyphen: a port, an address in numbers and colons, an underline.
        "shop.example.com:8080##.box",
        "[::1]##.box",
        "shop_one.example.com##.box",
        "shop!.example.com##.box",
        // An exception for every site but some, and one for every site:
        // neither is a rule the blocker reads. One for a site but not for
        // a name under it is read, and is more than an exception can say.
        "~shop.example.com#@#.box",
        "#@#.box",
        "shop.example.com,~www.shop.example.com#@#.box",
    ] {
        assert!(hidden(line, SHOP).is_empty(), "{line}");
        assert!(hidden(line, OTHER).is_empty(), "{line}");
        assert!(RuleList::of_rules([line]).is_empty(), "{line}");
        // Counted as a line Guard cannot use, on either engine; and it is
        // nothing to the list, which counts rules it could not say.
        for as_a_list in [false, true] {
            let count = RuleCount::of_rules(line, as_a_list);
            assert_eq!((count.in_force, count.unused), (0, 1), "{line}");
        }
        let made = RuleList::of_rules([line]);
        assert_eq!((made.kept, made.left_out), (0, 0), "{line}");
        // Beside a rule that hides, that one holds, and this is still nothing.
        let beside = format!("{line}\n##.kept\n");
        assert_eq!(hidden(&beside, SHOP), [".kept"], "{line}");
    }
}

#[test]
fn a_name_after_a_colon_is_text_where_it_is_in_quotes_in_brackets_or_said_as_itself() {
    for (line, read) in [
        ("##[title=\":nonsense\"]", "[title=\":nonsense\"]"),
        ("##[title=':nonsense(']", "[title=\":nonsense(\"]"),
        ("##[data-x=\"a]:nonsense\"]", "[data-x=\"a]:nonsense\"]"),
        ("##.a\\:nonsense", ".a\\:nonsense"),
        ("##[title=\"a\\\":nonsense\"]", "[title=\"a\\\":nonsense\"]"),
    ] {
        assert_eq!(hidden(line, SHOP), [read], "{line}");
    }
    // And after such text, a name is a name again.
    assert!(hidden("##[title=\"x\"]:nonsense", SHOP).is_empty());
    assert!(hidden("##.a\\:b:nonsense", SHOP).is_empty());
    assert_eq!(
        hidden("##[title=\"x\"]:hover", SHOP),
        ["[title=\"x\"]:hover"]
    );
}

#[test]
fn the_list_says_what_hides_after_the_rule_for_a_pages_own_document() {
    let rules = "||ads.example.net^\n##.box\n@@||ads.example.net/ok.js\nshop.example.com##.offer\n";
    let made = list(rules);
    let kinds: Vec<&str> = made
        .iter()
        .map(|rule| rule["action"]["type"].as_str().unwrap())
        .collect();
    // What refuses, what undoes, the rule for a page's own document, and
    // then what hides: that rule would undo what stood before it (080 §3.3).
    assert_eq!(
        kinds,
        [
            "block",
            "ignore-previous-rules",
            "ignore-previous-rules",
            "css-display-none",
            "css-display-none"
        ]
    );
    assert_eq!(
        made[2]["trigger"]["resource-type"],
        serde_json::json!(["top-document"])
    );
    assert_eq!(
        hides_in(&made),
        [
            (".box".to_owned(), "every".to_owned()),
            (
                ".offer".to_owned(),
                "if-domain *shop.example.com".to_owned()
            ),
        ]
    );
    let counted = RuleList::of_rules([rules]);
    assert_eq!((counted.kept, counted.left_out), (4, 0));

    // Rules that hide, alone: a list of them, with no rule for a page's own
    // document, which undoes nothing that refuses.
    let alone = list("##.box\n~shop.example.com##.newsletter\n");
    assert_eq!(alone.len(), 2);
    assert_eq!(
        hides_in(&alone),
        [
            (".box".to_owned(), "every".to_owned()),
            (
                ".newsletter".to_owned(),
                "unless-domain *shop.example.com".to_owned()
            ),
        ]
    );
    // And the same rules have the same list, under the same name.
    assert_eq!(
        RuleList::of_rules(["##.box\n"]),
        RuleList::of_rules(["##.box\n"])
    );
    assert_ne!(
        RuleList::of_rules(["##.box\n"]).name,
        RuleList::of_rules(["##.other\n"]).name
    );
}

#[test]
fn an_exception_is_said_by_the_rule_it_takes_a_site_from() {
    // From a rule for every site: every site but that one, and but those the
    // rule itself is not for.
    assert_eq!(
        hides_in(&list("##.cookie\nnews.example.org#@#.cookie\n")),
        [(
            ".cookie".to_owned(),
            "unless-domain *news.example.org".to_owned()
        )]
    );
    assert_eq!(
        hides_in(&list(
            "~shop.example.com##.cookie\nnews.example.org#@#.cookie\nnews.example.org#@#.cookie\n"
        )),
        [(
            ".cookie".to_owned(),
            "unless-domain *shop.example.com *news.example.org".to_owned()
        )]
    );
    // A site the rule itself is not for, which an exception takes away too,
    // is said once.
    assert_eq!(
        hides_in(&list(
            "~news.example.org,~shop.example.com##.cookie\nnews.example.org#@#.cookie\n"
        )),
        [(
            ".cookie".to_owned(),
            "unless-domain *news.example.org *shop.example.com".to_owned()
        )]
    );
    // From a rule for some sites: the rest of them. A site is gone when it,
    // or a site it is a name under, is taken away.
    assert_eq!(
        hides_in(&list(
            "shop.example.com,news.example.org##.rail\nnews.example.org#@#.rail\n"
        )),
        [(".rail".to_owned(), "if-domain *shop.example.com".to_owned())]
    );
    assert_eq!(
        hides_in(&list(
            "eu.shop.example.com,news.example.org##.rail\nshop.example.com#@#.rail\n"
        )),
        [(".rail".to_owned(), "if-domain *news.example.org".to_owned())]
    );
    // Every site it was for taken away: no rule is written, and the two
    // lines are said by that.
    for rules in [
        "shop.example.com##.rail\nshop.example.com#@#.rail\n",
        "eu.shop.example.com##.rail\nshop.example.com#@#.rail\n",
    ] {
        assert!(list(rules).is_empty(), "{rules:?}");
        let made = RuleList::of_rules([rules]);
        assert_eq!((made.kept, made.left_out), (2, 0), "{rules:?}");
        assert_eq!(
            (made.rules.as_str(), made.name.as_str()),
            ("", ""),
            "{rules:?}"
        );
    }
    // An exception that names a site the rule is not for anyway changes nothing.
    assert_eq!(
        hides_in(&list("shop.example.com##.rail\nnews.example.org#@#.rail\n")),
        [(".rail".to_owned(), "if-domain *shop.example.com".to_owned())]
    );
}

#[test]
fn a_rule_for_some_sites_and_not_for_others_at_once_is_left_out_of_the_list_and_counted() {
    for (rules, kept, left_out) in [
        // The rule says both itself.
        ("shop.example.com,~eu.shop.example.com##.box\n", 0, 1),
        // An exception takes a name under a site the rule is for.
        ("shop.example.com##.box\neu.shop.example.com#@#.box\n", 1, 1),
    ] {
        let made = RuleList::of_rules([rules]);
        assert!(
            made.is_empty(),
            "{rules:?}: hidden nowhere there, and never where it was not written"
        );
        assert_eq!((made.kept, made.left_out), (kept, left_out), "{rules:?}");
        // Where each page is asked about, it is as it was written.
        assert_eq!(hidden(rules, SHOP), [".box"], "{rules:?}");
        assert!(
            hidden(rules, "https://eu.shop.example.com/").is_empty(),
            "{rules:?}"
        );
        // Beside other rules: those are the list.
        let beside = format!("{rules}##.other\n||ads.example.net^\n");
        assert_eq!(
            hides_in(&list(&beside)),
            [(".other".to_owned(), "every".to_owned())]
        );
    }
    // A rule for a site and not for that same site hides on no page; what
    // the form would make of it is a rule for the site, so it is left out.
    let rules = "shop.example.com,~shop.example.com##.box\n";
    let made = RuleList::of_rules([rules]);
    assert!(made.is_empty());
    assert_eq!((made.kept, made.left_out), (0, 1));
    assert!(hidden(rules, SHOP).is_empty());
    assert!(hidden(rules, UNDER_SHOP).is_empty());
    // A rule that is not for a site that is no name under one it is for is
    // for those it names: the other says nothing.
    assert_eq!(
        hides_in(&list("shop.example.com,~news.example.org##.box\n")),
        [(".box".to_owned(), "if-domain *shop.example.com".to_owned())]
    );
    assert_eq!(
        hidden("shop.example.com,~news.example.org##.box\n", SHOP),
        [".box"]
    );
}

/// How many sites the rules of a list that hide say they are not for,
/// between them: what a list has a bound on.
fn sites_not_for_in(list: &[Value]) -> usize {
    list.iter()
        .filter(|rule| rule["action"]["type"] == "css-display-none")
        .filter_map(|rule| rule["trigger"]["unless-domain"].as_array())
        .map(Vec::len)
        .sum()
}

/// Twenty rules for every site but one of their own, each naming the same
/// thing, and nine thousand exceptions to it, with `after` written after
/// them: as many as a person's rules have room for. Each of the twenty must
/// say every exception, 9,001 sites a rule that it is not for; a list may
/// say a hundred thousand, which is eleven of them, with room for 989 more.
fn eleven_of_twenty_and(after: &str) -> String {
    use std::fmt::Write as _;
    let mut rules = String::new();
    for n in 0..20 {
        writeln!(rules, "~not{n}.example.net##.box").unwrap();
    }
    for n in 0..9_000 {
        writeln!(rules, "e{n}.example.org#@#.box").unwrap();
    }
    rules.push_str(after);
    assert!(
        rules.len() <= 256 * 1024,
        "as long as a person's rules may be"
    );
    rules
}

/// So many sites, by names of their own, with `before` before each.
fn sites(count: usize, before: &str) -> String {
    let names: Vec<String> = (0..count)
        .map(|n| format!("{before}w{n}.example.com"))
        .collect();
    names.join(",")
}

#[test]
fn a_list_says_no_more_sites_it_is_not_for_than_a_list_may_and_a_rule_past_that_is_left_out_and_counted()
 {
    // After the eleven: a rule for every site, which is not for none; a rule
    // for one site, and a rule for a thousand, which are for named sites and
    // are no part of what is bounded; and a rule for one again.
    let rules = eleven_of_twenty_and(&format!(
        "##.other\nshop.example.com##.third\n{}##.wide\nnews.example.org##.last\n",
        sites(1_000, "")
    ));
    let made = RuleList::of_rules([rules.as_str()]);
    assert_eq!(
        (made.kept, made.left_out),
        (9_000 + 11 + 4, 9),
        "the exceptions, eleven of the twenty, and the four after them; nine left out"
    );
    let list = list(&rules);
    let said = hides_in(&list);
    assert_eq!(said.len(), 15);
    assert_eq!(sites_not_for_in(&list), 11 * 9_001);
    assert!(
        made.rules.len() < 4 * 1024 * 1024,
        "{} bytes of list",
        made.rules.len()
    );
    // The eleven are the first eleven written, each whole: its own site, and
    // every exception.
    for (n, (selector, sites)) in said.iter().take(11).enumerate() {
        assert_eq!(selector, ".box");
        assert!(sites.starts_with(&format!(
            "unless-domain *not{n}.example.net *e0.example.org "
        )));
        assert!(sites.ends_with(" *e8999.example.org"));
    }
    let after: Vec<&str> = said
        .iter()
        .skip(11)
        .map(|(selector, _)| selector.as_str())
        .collect();
    assert_eq!(after, [".other", ".third", ".wide", ".last"]);
    // The count a person is shown, as a list, is the list's.
    let count = RuleCount::of_rules(&rules, true);
    assert_eq!((count.in_force, count.unused), (made.kept, made.left_out));

    // Where each page is asked about, nothing is left out: there is no list.
    assert_eq!(RuleCount::of_rules(&rules, false).unused, 0);
    assert_eq!(hidden(&rules, SHOP), [".box", ".other", ".third"]);
    assert_eq!(
        hidden(&rules, "https://w999.example.com/"),
        [".box", ".other", ".wide"]
    );
    assert_eq!(hidden(&rules, "https://e77.example.org/"), [".other"]);
    assert_eq!(hidden(&rules, NEWS), [".box", ".other", ".last"]);
}

#[test]
fn a_rule_that_fills_a_list_to_the_last_site_is_kept_and_the_next_that_is_not_for_one_is_not() {
    // With room for 989 sites more: a rule for every site but just so many;
    // then a rule for one site, which is for a named site and takes no room;
    // a rule for every site but one, which is one too many; and a rule for
    // every site, which is not for none.
    let then = "shop.example.com##.third\n~news.example.org##.fourth\n##.other\n";
    let after = |rules: &str| -> Vec<String> {
        hides_in(&list(rules))
            .into_iter()
            .skip(11)
            .map(|(selector, _)| selector)
            .collect()
    };
    let rules = eleven_of_twenty_and(&format!("{}##.wide\n{then}", sites(989, "~")));
    let made = RuleList::of_rules([rules.as_str()]);
    assert_eq!(after(&rules), [".wide", ".third", ".other"]);
    assert_eq!(sites_not_for_in(&list(&rules)), 100_000, "to the last site");
    assert_eq!((made.kept, made.left_out), (9_000 + 11 + 3, 9 + 1));

    // One site more than there is room for: left out, and the rule after it
    // that is not for one site is kept.
    let rules = eleven_of_twenty_and(&format!("{}##.wide\n{then}", sites(990, "~")));
    assert_eq!(after(&rules), [".third", ".fourth", ".other"]);

    // A rule for named sites takes none of the room, however many it names:
    // there are never more of those than were written.
    let rules = eleven_of_twenty_and(&format!("{}##.wide\n{then}", sites(2_000, "")));
    let made = RuleList::of_rules([rules.as_str()]);
    assert_eq!(after(&rules), [".wide", ".third", ".fourth", ".other"]);
    assert_eq!((made.kept, made.left_out), (9_000 + 11 + 4, 9));
    assert_eq!(sites_not_for_in(&list(&rules)), 11 * 9_001 + 1);
}

#[test]
fn an_exception_written_twice_takes_room_in_a_list_once() {
    use std::fmt::Write as _;
    // Twenty-five rules for every site but one of their own that name one
    // thing, and 4,500 exceptions to it, each written twice: 4,501 sites a
    // rule, of which a list has room for twenty-two.
    let mut rules = String::new();
    for n in 0..25 {
        writeln!(rules, "~not{n}.example.net##.box").unwrap();
    }
    for n in 0..4_500 {
        for _ in 0..2 {
            writeln!(rules, "e{n}.example.org#@#.box").unwrap();
        }
    }
    let made = RuleList::of_rules([rules.as_str()]);
    assert_eq!((made.kept, made.left_out), (9_000 + 22, 3));
    assert_eq!(sites_not_for_in(&list(&rules)), 22 * 4_501);
}

/// Android asks what is hidden as every document starts, and a list is made
/// at every start of the app: neither may take a time that grows with the
/// square of the rules, whatever a person wrote. (A time depends on the
/// machine, and no test that runs every time holds one: this holds only
/// that what took a part of a second does not take minutes. Read each time
/// against all the others of its kind, each of these was a hundred times
/// the limit and more.)
#[test]
fn what_a_question_costs_grows_with_the_rules_and_not_with_their_square() {
    use std::fmt::Write as _;
    use std::time::{Duration, Instant};
    let limit = Duration::from_secs(30);

    // Five thousand rules that name one thing, each for every site but one
    // of its own, and five thousand exceptions to it for other sites.
    let mut one_thing = String::new();
    for n in 0..5_000 {
        writeln!(one_thing, "~n{n}.example.net##.box").unwrap();
        writeln!(one_thing, "e{n}.example.org#@#.box").unwrap();
    }
    // Twelve thousand rules, each naming a thing of its own on every site.
    let mut many_things = String::new();
    for n in 0..12_000 {
        writeln!(many_things, "##.box-{n}").unwrap();
    }
    // Five thousand rules that name one thing, each for a site of its own,
    // and five thousand exceptions to it.
    let mut one_thing_by_site = String::new();
    for n in 0..5_000 {
        writeln!(one_thing_by_site, "s{n}.example.com##.box").unwrap();
        writeln!(one_thing_by_site, "e{n}.example.org#@#.box").unwrap();
    }

    for (rules, lines, hidden_at_the_shop) in [
        (&one_thing, 10_000, 1),
        (&many_things, 12_000, 12_000),
        (&one_thing_by_site, 10_000, 0),
    ] {
        assert!(
            rules.len() <= 256 * 1024,
            "as long as a person's rules may be: {}",
            rules.len()
        );
        let guard = Guard::with_rules([rules.as_str()]);
        // A hundred documents start at the shop; and a hundred at the site
        // of the last exception written, where the one thing is not hidden.
        let started = Instant::now();
        for _ in 0..100 {
            assert_eq!(guard.hides(SHOP).len(), hidden_at_the_shop);
            let there = guard.hides("https://e4999.example.org/").len();
            assert_eq!(there, if lines == 12_000 { 12_000 } else { 0 });
            // (Asked each time round: what takes too long is stopped then,
            // and not after all of it.)
            assert!(
                started.elapsed() < limit,
                "questions took {:?}",
                started.elapsed()
            );
        }
        assert!(
            started.elapsed() < limit,
            "two hundred questions took {:?}",
            started.elapsed()
        );
        // And the list is made.
        let started = Instant::now();
        let made = RuleList::of_rules([rules.as_str()]);
        assert!(
            started.elapsed() < limit,
            "the list took {:?}",
            started.elapsed()
        );
        assert_eq!(made.kept + made.left_out, lines);
    }
}

/// The rules that hide which the adapter's suite gives WebKit (080 §3.3):
/// one of every kind the core takes, kept in `Fixtures/guard`, with the list
/// the core makes of them. `WEBTIGER_RECORD_FIXTURES=1` writes the list.
#[test]
fn the_list_of_what_hides_kept_for_webkit_is_the_list_the_core_makes() {
    let rules = fixture("hides.txt");
    let lines: Vec<&str> = rules
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('!'))
        .collect();
    // Every line of it is a rule in force, where each page is asked about and
    // as a list: nothing in it is unused, and nothing left out.
    let count = RuleCount::of_rules(&rules, false);
    assert_eq!((count.in_force as usize, count.unused), (lines.len(), 0));
    let made = RuleList::of_rules([rules.as_str()]);
    assert_eq!((made.kept as usize, made.left_out), (lines.len(), 0));
    assert!(!made.is_empty());

    let path = fixture_path("hides.list.json");
    if std::env::var_os("WEBTIGER_RECORD_FIXTURES").is_some() {
        std::fs::write(&path, format!("{}\n", made.rules)).unwrap();
    }
    let kept = std::fs::read_to_string(&path).unwrap_or_default();
    assert!(
        kept.trim_end() == made.rules,
        "hides.list.json is not what the core makes now: \
         WEBTIGER_RECORD_FIXTURES=1 cargo test -p wt-guard --test hiding"
    );
}
