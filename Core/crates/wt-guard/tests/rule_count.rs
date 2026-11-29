//! How many of a text's lines are rules in force (079): for the page where a
//! person writes their rules, so that a line that does nothing is not
//! silent. Counted for an engine that asks about each request, and for one
//! that reads the rules as a list (076), where a rule that list cannot say
//! is not in force.

use wt_guard::{Guard, Kind, RuleCount, RuleList, Verdict};

const PAGE: &str = "https://www.example.org/";

/// The count where each request is asked about: rules in force, and lines
/// that cannot be used.
fn asked(text: &str) -> (u32, u32) {
    let count = RuleCount::of_rules(text, false);
    (count.in_force, count.unused)
}

/// The count where the rules are a list the engine reads.
fn listed(text: &str) -> (u32, u32) {
    let count = RuleCount::of_rules(text, true);
    (count.in_force, count.unused)
}

#[test]
fn blank_lines_and_comments_are_nothing() {
    for text in [
        "",
        "\n\n   \n\t\n",
        "! a comment",
        "! a comment\n[Adblock Plus 2.0]\n# a note\n  ! one set in\n",
        "! Größe: a comment that is not ASCII\r\n\r\n",
    ] {
        assert_eq!(asked(text), (0, 0), "{text:?}");
        assert_eq!(listed(text), (0, 0), "{text:?}");
    }
}

#[test]
fn a_rule_for_requests_is_in_force_on_either_engine() {
    let rules = "||ads.example.net^\n@@||ads.example.net/consent.js$script\n/banner/*$image\n";
    assert_eq!(asked(rules), (3, 0));
    assert_eq!(listed(rules), (3, 0));
    // However its line ends, and with room about it.
    let spaced =
        "  ||ads.example.net^  \r\n\r\n@@||ads.example.net/consent.js$script\r\n\t/banner/*$image";
    assert_eq!(asked(spaced), (3, 0));
    assert_eq!(listed(spaced), (3, 0));
    // And it is what holds a request back: the count says what the blocker does.
    assert_eq!(
        Guard::with_rules([rules]).decide("https://ads.example.net/a.js", PAGE, Kind::Script),
        Verdict::Block
    );
}

#[test]
fn a_line_guard_cannot_use_is_counted_and_is_not_in_force() {
    for line in [
        // What hides or mends a page's content, which Guard does not take.
        "example.com##.ad",
        "example.com#@#.ad",
        "##.banner",
        // A rule with something in it the blocker does not know, or will not hold.
        "||x.example.com^$match-case",
        "||x.example.com^$popup",
        "||x.example.com^$no-such-option",
        // A line that is no rule at all.
        "*",
        "|",
    ] {
        assert_eq!(asked(line), (0, 1), "{line}");
        assert_eq!(listed(line), (0, 1), "{line}");
        // Beside a rule: that rule is in force, and the line still cannot be used.
        let beside = format!("||ads.example.net^\n{line}\n! and a comment\n");
        assert_eq!(asked(&beside), (1, 1), "{line}");
        assert_eq!(listed(&beside), (1, 1), "{line}");
        // It holds nothing back: what the count says is so.
        assert_eq!(
            Guard::with_rules([line]).decide("https://x.example.com/a.js", PAGE, Kind::Script),
            Verdict::Allow,
            "{line}"
        );
    }
}

#[test]
fn a_rule_a_list_cannot_say_is_in_force_where_requests_are_asked_about_and_not_as_a_list() {
    for rule in [
        "||x.example.com^$object",
        "||x.example.com^$method=post",
        "/ad[0-9]+x/",
        "||*.example.com^",
        "||x.example.com^$to=y.example.com",
    ] {
        assert_eq!(asked(rule), (1, 0), "{rule}");
        assert_eq!(listed(rule), (0, 1), "{rule}");
        // As the list itself says: nothing kept, one left out.
        let list = RuleList::of_rules([rule]);
        assert_eq!((list.kept, list.left_out), (0, 1), "{rule}");
    }
    // Among others: each engine's count is of what holds there.
    let rules = "||ads.example.net^\n/ad[0-9]+x/\nexample.com##.ad\n||x.example.com^$object\n";
    assert_eq!(asked(rules), (3, 1));
    assert_eq!(listed(rules), (1, 3));
}

#[test]
fn a_rule_that_is_taken_away_and_the_rule_that_takes_it_are_neither() {
    let rules = "||ads.example.net^\n||gone.example.net^\n||gone.example.net^$badfilter\n";
    assert_eq!(asked(rules), (1, 0));
    assert_eq!(listed(rules), (1, 0));
    // The two alone: nothing in force, and nothing that could not be used.
    let two = "||gone.example.net^\n||gone.example.net^$badfilter";
    assert_eq!(asked(two), (0, 0));
    assert_eq!(listed(two), (0, 0));
    // One that takes away a rule that is not there is none either.
    assert_eq!(asked("||never.example.net^$badfilter"), (0, 0));
}

#[test]
fn every_line_is_counted_once_as_it_is_written() {
    // A person's rules as they might be: a comment, a rule, a blank line, an
    // exception, a comment that is not ASCII, and a line that hides content.
    let rules = "! What I do not want fetched.\n||ads.tracker.example.net^\n\n@@||ads.tracker.example.net/consent.js$script\n! Größe\nexample.com##.box\n";
    assert_eq!(asked(rules), (2, 1));
    assert_eq!(listed(rules), (2, 1));
    // The same rule twice is two lines, and both are in force.
    assert_eq!(asked("||ads.example.net^\n||ads.example.net^\n"), (2, 0));
    assert_eq!(listed("||ads.example.net^\n||ads.example.net^\n"), (2, 0));
    // Many lines: each a rule, each counted.
    let many: String = (0..500)
        .map(|n| format!("||ads{n}.example.net^\n"))
        .collect();
    assert_eq!(asked(&many), (500, 0));
    assert_eq!(listed(&many), (500, 0));
}
