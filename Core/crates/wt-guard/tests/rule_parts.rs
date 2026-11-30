//! Guard's list for WebKit, in parts (081 §3.4): one list of all the rules
//! is more than a message of the contract carries where a person has added
//! a list of the public lists' size, so the rules are cut into several, each
//! within what a part may be. WebKit lets a rule of one list undo only rules
//! of the same list (measured, and held by the adapter's suite): so every
//! part that refuses anything has every exception, and the rule for a page's
//! own document. Held here: that the parts between them say what the one
//! list says, no more and no less.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test's helpers fail the test the way its assertions do"
)]

#[path = "support/corpus.rs"]
mod support;
#[path = "support/webkit.rs"]
mod webkit;

use std::fmt::Write as _;

use serde_json::Value;
use support::{corpus, fixture};
use webkit::List;
use wt_guard::{Kind, MOST_BYTES_A_PART, MOST_RULES_A_PART, RuleList, RuleLists};

/// A kind of request in WebKit's words.
fn in_webkits_words(kind: Kind) -> &'static str {
    match kind {
        Kind::Document => "top-document",
        Kind::Subdocument => "child-document",
        Kind::Script => "script",
        Kind::Stylesheet => "style-sheet",
        Kind::Image => "image",
        Kind::Font => "font",
        Kind::Media => "media",
        Kind::Xhr => "fetch",
        Kind::Websocket => "websocket",
        Kind::Ping => "ping",
        Kind::Other => "other",
    }
}

/// The rules of a part, as JSON.
fn rules_of(part: &RuleList) -> Vec<Value> {
    serde_json::from_str::<Value>(&part.rules)
        .unwrap()
        .as_array()
        .unwrap()
        .clone()
}

/// What a rule is, by what it does: "refuses", "undoes" (an exception, or
/// the rule for a page's own document, which is said apart), or "hides".
fn what(rule: &Value) -> &'static str {
    match rule["action"]["type"].as_str().unwrap() {
        "block" => "refuses",
        "ignore-previous-rules"
            if rule["trigger"]["resource-type"] == serde_json::json!(["top-document"])
                && rule["trigger"]["url-filter"] == ".*" =>
        {
            "own document"
        }
        "ignore-previous-rules" => "undoes",
        "css-display-none" => "hides",
        other => panic!("an action nobody makes: {other}"),
    }
}

/// Made-up rules: so many that refuse, exceptions to some of them, rules
/// that hold whatever an exception says, and rules that hide.
fn rules(refusing: usize, exceptions: usize, whatever: usize, hiding: usize) -> String {
    let mut text = String::new();
    for n in 0..refusing {
        writeln!(text, "||ads{n}.example.net^").unwrap();
    }
    for n in 0..exceptions {
        writeln!(text, "@@||ads{n}.example.net/allowed.js").unwrap();
    }
    for n in 0..whatever {
        writeln!(text, "||hard{n}.example.net^$important").unwrap();
    }
    for n in 0..hiding {
        writeln!(text, "##.ad-slot-{n}").unwrap();
    }
    text
}

#[test]
fn the_corpus_through_the_parts_is_answered_as_through_the_one_list() {
    let rules = fixture("rules.txt");
    let whole = RuleList::of_rules([rules.as_str()]);
    let one = List::read(&whole.rules);
    // Two exceptions and the rule for a page's own document are in every
    // part: with room for one rule more, for two, and for five; and by bytes.
    for (most_rules, most_bytes) in [
        (4, usize::MAX),
        (5, usize::MAX),
        (8, usize::MAX),
        (usize::MAX, 700),
        (6, 900),
    ] {
        let cut = RuleLists::of_rules_within([rules.as_str()], most_rules, most_bytes);
        assert!(
            cut.parts.len() > 1,
            "{most_rules} rules, {most_bytes} bytes: one part"
        );
        assert_eq!((cut.kept, cut.left_out), (whole.kept, whole.left_out));
        let parts: Vec<List> = cut
            .parts
            .iter()
            .map(|part| List::read(&part.rules))
            .collect();
        for part in &cut.parts {
            assert!(
                rules_of(part).len() <= most_rules,
                "{} rules in a part of {most_rules}",
                rules_of(part).len()
            );
            assert!(
                part.rules.len() <= most_bytes,
                "{} bytes in a part of {most_bytes}",
                part.rules.len()
            );
        }
        // Several lists on a web view: a request is refused when any of
        // them refuses it, each by its own rules alone.
        for asked in corpus() {
            let kind = in_webkits_words(asked.kind);
            let by_the_parts = parts
                .iter()
                .any(|part| part.refuses(&asked.url, &asked.page, kind));
            assert_eq!(
                by_the_parts,
                one.refuses(&asked.url, &asked.page, kind),
                "{} ({:?}), with {most_rules} rules and {most_bytes} bytes a part",
                asked.url,
                asked.kind
            );
        }
    }
}

#[test]
fn every_part_that_refuses_has_every_exception_and_the_rule_for_a_pages_own_document() {
    let text = rules(200, 7, 5, 50);
    let whole = rules_of(&RuleList::of_rules([text.as_str()]));
    let cut = RuleLists::of_rules_within([text.as_str()], 40, usize::MAX);
    assert_eq!((cut.kept, cut.left_out), (262, 0));
    let exceptions: Vec<&Value> = whole.iter().filter(|rule| what(rule) == "undoes").collect();
    assert_eq!(exceptions.len(), 7);

    let mut refusing = Vec::new();
    let mut hiding = Vec::new();
    for part in &cut.parts {
        let rules = rules_of(part);
        assert!(rules.len() <= 40);
        let kinds: Vec<&str> = rules.iter().map(what).collect();
        if kinds.contains(&"refuses") || kinds.contains(&"undoes") {
            // Every exception, in the order they have; one rule for a
            // page's own document; and the order that is the rules'
            // meaning: what refuses, what undoes, what refuses whatever
            // that says, a page's own document, and then what hides.
            let undoing: Vec<&Value> = rules.iter().filter(|rule| what(rule) == "undoes").collect();
            assert_eq!(undoing, exceptions);
            assert_eq!(
                kinds.iter().filter(|kind| **kind == "own document").count(),
                1
            );
            let own_document = kinds
                .iter()
                .position(|kind| *kind == "own document")
                .unwrap();
            let first_undoing = kinds.iter().position(|kind| *kind == "undoes").unwrap();
            assert!(first_undoing < own_document);
            assert!(
                kinds
                    .iter()
                    .skip(own_document + 1)
                    .all(|kind| *kind == "hides")
            );
            assert!(
                kinds
                    .iter()
                    .take(first_undoing)
                    .all(|kind| *kind == "refuses")
            );
        } else {
            // A part of what hides alone has nothing else.
            assert!(kinds.iter().all(|kind| *kind == "hides"), "{kinds:?}");
        }
        refusing.extend(rules.iter().filter(|rule| what(rule) == "refuses").cloned());
        hiding.extend(rules.into_iter().filter(|rule| what(rule) == "hides"));
        // A part is named by what is in it, and by nothing else.
        assert!(part.name.starts_with("guard-"));
        assert_eq!(
            part.name,
            RuleLists::of_rules_within([text.as_str()], 40, usize::MAX).parts
                [cut.parts.iter().position(|other| other == part).unwrap()]
            .name
        );
    }
    // Between them the parts have every rule that refuses and every rule
    // that hides, once each, in the order they have in the one list.
    let of_the_whole = |kind: &str| -> Vec<Value> {
        whole
            .iter()
            .filter(|rule| what(rule) == kind)
            .cloned()
            .collect()
    };
    assert_eq!(refusing, of_the_whole("refuses"));
    assert_eq!(hiding, of_the_whole("hides"));
    assert_eq!(refusing.len(), 205);
    assert_eq!(hiding.len(), 50);
    // Thirty-two rules of a part's own to forty, with the seven and the one:
    // seven parts for the 205, and what hides begins in the last of them. A
    // part is filled to the last rule it may have.
    assert_eq!(cut.parts.len(), 8);
    assert_eq!(rules_of(&cut.parts[0]).len(), 40);
    assert_eq!(
        rules_of(&cut.parts[6]).len(),
        40,
        "thirteen that refuse, the eight, and nineteen that hide"
    );
    let names: std::collections::BTreeSet<&str> =
        cut.parts.iter().map(|part| part.name.as_str()).collect();
    assert_eq!(
        names.len(),
        cut.parts.len(),
        "each part has a name of its own"
    );
}

#[test]
fn a_part_is_no_longer_than_a_part_may_be_in_bytes() {
    let text = rules(120, 3, 2, 40);
    let whole = RuleList::of_rules([text.as_str()]);
    for most_bytes in [1_000, 2_500, 10_000] {
        let cut = RuleLists::of_rules_within([text.as_str()], usize::MAX, most_bytes);
        assert!(cut.parts.len() > 1);
        for part in &cut.parts {
            assert!(
                part.rules.len() <= most_bytes,
                "{} bytes of {most_bytes}",
                part.rules.len()
            );
            // And it is a list: an array of rules, written as one list is.
            assert!(!rules_of(part).is_empty());
        }
        assert_eq!((cut.kept, cut.left_out), (whole.kept, whole.left_out));
        // A larger part is fewer parts.
        let fewer = RuleLists::of_rules_within([text.as_str()], usize::MAX, most_bytes * 2);
        assert!(fewer.parts.len() < cut.parts.len());
    }
    // A part that is just as long as a part may be is one part; a byte less
    // to a part, and it is two.
    assert_eq!(
        RuleLists::of_rules_within([text.as_str()], usize::MAX, whole.rules.len())
            .parts
            .len(),
        1
    );
    assert_eq!(
        RuleLists::of_rules_within([text.as_str()], usize::MAX, whole.rules.len() - 1)
            .parts
            .len(),
        2
    );
}

#[test]
fn exceptions_with_nothing_to_except_and_what_hides_are_parts_each_within_what_a_part_may_be() {
    // Exceptions alone are a part, as they have always been a list; what
    // hides has no room beside them here, and is in parts of its own.
    let text = rules(0, 6, 0, 9);
    let fixed: usize = rules_of(&RuleList::of_rules([text.as_str()]))
        .iter()
        .filter(|rule| matches!(what(rule), "undoes" | "own document"))
        .map(|rule| serde_json::to_string(rule).unwrap().len() + 1)
        .sum();
    let most_bytes = fixed + 40;
    let cut = RuleLists::of_rules_within([text.as_str()], usize::MAX, most_bytes);
    assert_eq!((cut.kept, cut.left_out), (15, 0));
    for part in &cut.parts {
        assert!(
            part.rules.len() <= most_bytes,
            "{} bytes of {most_bytes}",
            part.rules.len()
        );
    }
    let kinds: Vec<Vec<&str>> = cut
        .parts
        .iter()
        .map(|part| rules_of(part).iter().map(what).collect())
        .collect();
    assert_eq!(kinds[0].iter().filter(|kind| **kind == "undoes").count(), 6);
    assert_eq!(kinds[0].last(), Some(&"own document"));
    assert!(
        kinds[1..]
            .iter()
            .all(|part| part.iter().all(|kind| *kind == "hides"))
    );
    assert_eq!(kinds[1..].iter().map(Vec::len).sum::<usize>(), 9);
}

#[test]
fn rules_that_fit_in_a_part_are_the_one_list_as_it_always_was() {
    for text in [
        fixture("rules.txt"),
        fixture("hides.txt"),
        rules(30, 4, 2, 10),
        "@@||only.example.net^\n".to_owned(),
        "##.only-hides\n".to_owned(),
    ] {
        let one = RuleList::of_rules([text.as_str()]);
        let cut = RuleLists::of_rules([text.as_str()]);
        assert_eq!(cut.parts.len(), 1);
        assert_eq!(cut.parts[0].rules, one.rules);
        assert_eq!(cut.parts[0].name, one.name);
        assert_eq!((cut.kept, cut.left_out), (one.kept, one.left_out));
    }
    // And rules of which a list can say nothing are no part at all.
    for text in [
        "",
        "! a comment\n",
        "not a rule ##\n",
        "shop.example.com##.box\nshop.example.com#@#.box\n",
    ] {
        let cut = RuleLists::of_rules([text]);
        assert!(cut.parts.is_empty(), "{text:?}");
        assert!(RuleList::of_rules([text]).is_empty());
    }
}

#[test]
fn where_the_exceptions_leave_no_room_no_rule_for_requests_is_said_and_what_hides_is() {
    let text = rules(20, 7, 2, 12);
    // Seven exceptions and the rule for a page's own document are eight: a
    // part of eight has no room for a rule beside them.
    let cut = RuleLists::of_rules_within([text.as_str()], 8, usize::MAX);
    assert_eq!(
        (cut.kept, cut.left_out),
        (12, 29),
        "what hides is kept; every rule for requests is left out"
    );
    let all: Vec<Value> = cut.parts.iter().flat_map(rules_of).collect();
    assert_eq!(all.len(), 12);
    assert!(all.iter().all(|rule| what(rule) == "hides"));
    assert!(cut.parts.iter().all(|part| rules_of(part).len() <= 8));
    // With room for one: said, a rule to a part.
    let cut = RuleLists::of_rules_within([text.as_str()], 9, usize::MAX);
    assert_eq!((cut.kept, cut.left_out), (41, 0));
    assert_eq!(
        cut.parts
            .iter()
            .filter(|part| rules_of(part).iter().any(|rule| what(rule) == "refuses"))
            .count(),
        22
    );
    // The same by bytes: no room for the longest rule beside the exceptions.
    let fixed: usize = rules_of(&RuleList::of_rules([text.as_str()]))
        .iter()
        .filter(|rule| matches!(what(rule), "undoes" | "own document"))
        .map(|rule| serde_json::to_string(rule).unwrap().len() + 1)
        .sum();
    let cut = RuleLists::of_rules_within([text.as_str()], usize::MAX, fixed + 20);
    assert_eq!((cut.kept, cut.left_out), (12, 29));
    assert!(cut.parts.iter().all(|part| part.rules.len() <= fixed + 20));
}

#[test]
fn a_rule_that_hides_and_is_longer_than_a_part_by_itself_is_left_out_alone() {
    let sites: Vec<String> = (0..40).map(|n| format!("site{n}.example.com")).collect();
    let text = format!("##.short\n{}##.long\n##.other\n", sites.join(","));
    let cut = RuleLists::of_rules_within([text.as_str()], usize::MAX, 300);
    assert_eq!((cut.kept, cut.left_out), (2, 1));
    let all: Vec<Value> = cut.parts.iter().flat_map(rules_of).collect();
    let selectors: Vec<&str> = all
        .iter()
        .map(|rule| rule["action"]["selector"].as_str().unwrap())
        .collect();
    assert_eq!(selectors, [".short", ".other"]);
}

#[test]
fn a_list_of_a_public_lists_size_is_parts_each_within_what_a_message_carries() {
    // Thirty thousand made-up rules of the public lists' shapes, with their
    // exceptions, and five thousand that hide.
    let mut text = String::new();
    for n in 0..30_000 {
        match n % 5 {
            0 => writeln!(text, "||ads{n}.tracker{}.example.com^", n % 977),
            1 => writeln!(text, "/banner/{n}/*$image,third-party"),
            2 => writeln!(text, "||metrics{n}.example.net^$script,third-party"),
            3 => writeln!(text, "@@||good{n}.example.com^$script"),
            _ => writeln!(text, "-ad-unit-{n}."),
        }
        .unwrap();
    }
    for n in 0..5_000 {
        writeln!(text, "site{n}.example.com##.promo-{n}").unwrap();
    }
    let cut = RuleLists::of_rules([text.as_str()]);
    assert_eq!((cut.kept, cut.left_out), (35_000, 0));
    assert!(
        cut.parts.len() > 1,
        "it is more than one part: {}",
        cut.parts.len()
    );
    let mut rules = 0;
    for part in &cut.parts {
        assert!(
            part.rules.len() <= MOST_BYTES_A_PART,
            "{} bytes",
            part.rules.len()
        );
        let count = part.rules.matches("\"action\"").count();
        assert!(count <= MOST_RULES_A_PART);
        rules += count;
    }
    // Every rule once, and the six thousand exceptions and the rule for a
    // page's own document in each part that refuses.
    let refusing = cut
        .parts
        .iter()
        .filter(|part| part.rules.contains("\"block\""))
        .count();
    assert_eq!(rules, 24_000 + 5_000 + refusing * 6_001);
    // The parts are found again by the same names, whenever they are made.
    let again = RuleLists::of_rules([text.as_str()]);
    assert_eq!(again, cut);
}
