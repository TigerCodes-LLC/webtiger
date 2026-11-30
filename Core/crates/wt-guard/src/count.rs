//! How many of a text's lines are rules in force (079): what the page where
//! a person writes their rules says of them, so that a line that does
//! nothing is not silent.
//!
//! A line that is blank or a comment is nothing. A line that is a rule for
//! requests is in force on an engine that asks about each request; on one
//! that reads the rules as a list (076), only if that list can say it.
//! A line that hides what a selector names (080) is in force on either, by
//! the same reckoning. Every other line is one Guard cannot use: a rule
//! that mends a page's content or puts a script in it (064 §2), a rule
//! with something in it the blocker does not know, a rule the list cannot
//! say.

use adblock::filters::network::NetworkFilter;
use adblock::lists::{ParseOptions, ParsedLine, RuleTypes, parse_filter};

use crate::RuleList;
use crate::hiding::{Line, MOST_FOUND_BY_NOTHING};

/// How many of a text's lines are rules in force, and how many are lines
/// Guard cannot use.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RuleCount {
    /// Rules that hold requests back, or let them by.
    pub in_force: u32,
    /// Lines that are neither blank, nor a comment, nor in force.
    pub unused: u32,
}

impl RuleCount {
    /// The count for these rules: a text, a rule to a line, as
    /// [`crate::Guard::with_rules`] takes it. `as_a_list`: for an engine
    /// that reads the rules as the list [`RuleList::of_rules`] makes, where
    /// a rule that list cannot say is not in force.
    ///
    /// A rule that says another is no rule, and the rule it takes away, are
    /// counted as neither: they do what was written, which is nothing.
    #[must_use]
    pub fn of_rules(text: &str, as_a_list: bool) -> RuleCount {
        RuleCount::count(text, as_a_list, false)
    }

    /// The count for a list a person added (081), by itself: as
    /// [`RuleCount::of_rules`], but that where each page is asked what is
    /// hidden in it (not `as_a_list`), of a list's rules that hide for every
    /// site and are found by no class or id (082) only so many are in
    /// force, and the rest are counted among the lines Guard cannot use
    /// there (see [`crate::Guard::hides`]).
    #[must_use]
    pub fn of_a_list(text: &str, as_a_list: bool) -> RuleCount {
        RuleCount::count(text, as_a_list, true)
    }

    fn count(text: &str, as_a_list: bool, of_a_list: bool) -> RuleCount {
        crate::sites::tell_the_blocker();
        let requests_only = ParseOptions {
            rule_types: RuleTypes::NetworkOnly,
            ..ParseOptions::default()
        };
        let content_only = ParseOptions {
            rule_types: RuleTypes::CosmeticOnly,
            ..ParseOptions::default()
        };
        let mut rules: Vec<NetworkFilter<'_>> = Vec::new();
        // The lines that hide, and their exceptions (080).
        let mut hiding = 0_u32;
        // A list's that are for every page, found by no name (082).
        let mut by_nothing = 0_usize;
        let mut unused = 0_u32;
        for line in text.lines().map(str::trim) {
            if line.is_empty() || is_comment(line) {
                continue;
            }
            if let Ok(ParsedLine::Network(rule)) = parse_filter(line, true, requests_only) {
                rules.push(rule);
                continue;
            }
            let read = match parse_filter(line, true, content_only) {
                Ok(ParsedLine::Cosmetic(rule)) => Line::read(&rule),
                _ => Line::Unusable,
            };
            match read {
                Line::Unusable => unused = unused.saturating_add(1),
                // Of a list's rules for every site that are found by no
                // name, a page is given so many and no more.
                Line::Hide(hide)
                    if of_a_list
                        && !as_a_list
                        && hide.is_for_every_site()
                        && !hide.is_found_by_a_name() =>
                {
                    if by_nothing < MOST_FOUND_BY_NOTHING {
                        by_nothing = by_nothing.saturating_add(1);
                        hiding = hiding.saturating_add(1);
                    } else {
                        unused = unused.saturating_add(1);
                    }
                }
                Line::Hide(_) | Line::Unhide(_) => hiding = hiding.saturating_add(1),
            }
        }
        if as_a_list {
            // The list's own count: what it kept, and what it left out.
            let list = RuleList::of_rules([text]);
            return RuleCount {
                in_force: list.kept,
                unused: unused.saturating_add(list.left_out),
            };
        }
        // (A rule that says another is no rule has that one's name: both
        // are among what is undone.)
        let undone: std::collections::HashSet<_> = rules
            .iter()
            .filter(|rule| rule.is_badfilter())
            .map(NetworkFilter::get_id)
            .collect();
        let standing = rules
            .iter()
            .filter(|rule| !undone.contains(&rule.get_id()))
            .count();
        RuleCount {
            in_force: u32::try_from(standing)
                .unwrap_or(u32::MAX)
                .saturating_add(hiding),
            unused,
        }
    }
}

/// Whether a line is a comment, as the blocker reads one: it begins `!`, or
/// `[Adblock` (a list's first line), or `#` and a space.
fn is_comment(line: &str) -> bool {
    line.starts_with('!')
        || line.starts_with("[Adblock")
        || line
            .strip_prefix('#')
            .is_some_and(|rest| rest.starts_with(char::is_whitespace))
}
