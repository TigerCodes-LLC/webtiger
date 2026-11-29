//! A reading of WebKit's rule lists, written for these tests (076): a list
//! in the form WebKit compiles is read here as WebKit reads it, and a
//! request is put to it.
//!
//! **It is a reading, and not WebKit.** It was written from WebKit's
//! documentation, and then held against WebKit itself in the adapter's
//! suite (076 §5.2), on a Mac and an iPhone simulator: each line below
//! marked *measured* is what WebKit was seen to do there. This says what
//! the list the core makes means *if* WebKit reads it as written here;
//! where the two differ, this is what is wrong.
//!
//! The reading:
//!
//! - The rules that hold for a request are acted on from the last to the
//!   first, and one that undoes the rules before it ends that: so a request
//!   is refused when a rule that refuses holds after the last that undoes.
//!   *Measured.*
//! - A rule holds when its pattern is found in the address (whatever the
//!   case of either, unless the rule says otherwise: *measured*), the
//!   request is of one of its kinds (any, when it names none: *measured*),
//!   is to the page's own site or another's as the rule says (either, when
//!   it says neither), and the page's host is, or is not, one of the rule's
//!   sites.
//! - A page's own document is always to its own site: the page it belongs
//!   to is itself. *Measured.*
//! - A site written `*name` is that host and every host under it; written
//!   without the `*`, that host alone. *Measured.*
//! - The kinds, by WebKit's words. A page's own document and a frame's are
//!   two kinds (`top-document`, `child-document`), and `document` is both.
//!   What a script fetches, either way there is, is `fetch`; a web socket
//!   is `websocket`; a beacon is `other`, and not `ping`; `raw` is all of
//!   those three. *Measured, each.* (What `ping` holds for was not seen:
//!   nothing the test site does was refused by it.)
//! - Whose site a request goes to is by what is registered, as the core
//!   has it. *Measured only between this device's names,* where WebKit
//!   has its own way for names under no known suffix; for names of the
//!   public web it is taken from WebKit's documentation.
//! - A pattern is of the few shapes the documentation names: `.`, a
//!   character, a mark after `\`, a set in `[` `]`, a group in `(` `)`,
//!   `*` `+` `?` after one of them, `^` first and `$` last. Anything else
//!   is a list WebKit does not compile (*measured*: an "or", a count, a
//!   class by letter, a `^` or a `$` in the middle, what is not ASCII), and
//!   fails the test here.

#![allow(
    dead_code,
    reason = "each test that reads a list uses what it needs of this"
)]

use regex::{Regex, RegexBuilder};
use serde_json::Value;
use wt_core::Address;

/// The kinds of request, in WebKit's words for a request.
pub(crate) const KINDS: [&str; 11] = [
    "top-document",
    "child-document",
    "image",
    "style-sheet",
    "script",
    "font",
    "media",
    "fetch",
    "websocket",
    "ping",
    "other",
];

/// Whether a rule's word for a kind holds for a request of a kind.
fn names(word: &str, kind: &str) -> bool {
    match word {
        "document" => matches!(kind, "top-document" | "child-document"),
        "raw" => matches!(kind, "fetch" | "websocket" | "other"),
        word => word == kind,
    }
}

/// A list, read.
pub(crate) struct List {
    rules: Vec<Rule>,
}

struct Rule {
    refuses: bool,
    pattern: Regex,
    /// The kinds of request it is for; any when it names none.
    kinds: Vec<String>,
    /// `Some(true)` for another site's alone, `Some(false)` for the page's
    /// own alone.
    third_party: Option<bool>,
    if_site: Vec<String>,
    unless_site: Vec<String>,
}

fn words(value: Option<&Value>, what: &str) -> Vec<String> {
    let Some(value) = value else {
        return Vec::new();
    };
    value
        .as_array()
        .unwrap_or_else(|| panic!("{what} is no list"))
        .iter()
        .map(|word| {
            word.as_str()
                .unwrap_or_else(|| panic!("{what} has what is no text"))
                .to_owned()
        })
        .collect()
}

/// Whether a pattern is of the shapes WebKit's rule lists take, by this
/// reading: written apart from the core's own check of the same thing.
pub(crate) fn is_a_pattern(pattern: &str) -> bool {
    if pattern.is_empty() || !pattern.chars().all(|c| (' '..='~').contains(&c)) {
        return false;
    }
    let chars: Vec<char> = pattern.chars().collect();
    let mut depth = 0_i32;
    let mut repeatable = false;
    let mut at = 0;
    while at < chars.len() {
        let c = chars[at];
        match c {
            '\\' => {
                let Some(next) = chars.get(at + 1) else {
                    return false;
                };
                if next.is_ascii_alphanumeric() {
                    return false;
                }
                at += 1;
                repeatable = true;
            }
            '[' => {
                let Some(close) = chars[at..].iter().position(|c| *c == ']') else {
                    return false;
                };
                let inside = &chars[at + 1..at + close];
                let inside = inside.strip_prefix(&['^']).unwrap_or(inside);
                if inside.is_empty() || inside.iter().any(|c| matches!(c, '[' | '\\' | '^')) {
                    return false;
                }
                at += close;
                repeatable = true;
            }
            '(' => {
                depth += 1;
                repeatable = false;
            }
            ')' => {
                depth -= 1;
                if depth < 0 {
                    return false;
                }
                repeatable = true;
            }
            '*' | '+' | '?' => {
                if !repeatable {
                    return false;
                }
                repeatable = false;
            }
            '^' => {
                if at != 0 {
                    return false;
                }
            }
            '$' => {
                if at != chars.len() - 1 {
                    return false;
                }
            }
            '|' | '{' | '}' | ']' => return false,
            _ => repeatable = true,
        }
        at += 1;
    }
    depth == 0
}

impl List {
    /// Reads a list. Fails the test at anything this reading does not know:
    /// a key, a kind, an action, a pattern of another shape.
    pub(crate) fn read(json: &str) -> List {
        let rules: Value = serde_json::from_str(json).expect("the list is JSON");
        let rules = rules.as_array().expect("the list is an array");
        assert!(!rules.is_empty(), "a list of nothing is none WebKit takes");
        List {
            rules: rules.iter().map(Rule::read).collect(),
        }
    }

    /// How many rules the list has, as WebKit counts them.
    pub(crate) fn len(&self) -> usize {
        self.rules.len()
    }

    /// Whether the list refuses a request: for `address`, of `kind` (one of
    /// [`KINDS`]), made by the page at `page`. For a page's own document,
    /// the page is the address itself.
    pub(crate) fn refuses(&self, address: &str, page: &str, kind: &str) -> bool {
        let top = kind == "top-document";
        assert!(KINDS.contains(&kind), "{kind} is no kind of WebKit's");
        // What is no address is never put to a list; and an address is put
        // as an engine writes it, not as it was typed.
        let Ok(address) = Address::parse(address) else {
            return false;
        };
        let address = address.as_str();
        let page = if top { address } else { page };
        let mut refused = false;
        for rule in &self.rules {
            if rule.holds(address, page, kind) {
                refused = rule.refuses;
            }
        }
        refused
    }

    /// The actions of the list's rules, in order: `true` for one that
    /// refuses.
    pub(crate) fn actions(&self) -> Vec<bool> {
        self.rules.iter().map(|rule| rule.refuses).collect()
    }
}

impl Rule {
    fn read(rule: &Value) -> Rule {
        let rule = rule.as_object().expect("a rule is an object");
        for key in rule.keys() {
            assert!(
                matches!(key.as_str(), "action" | "trigger"),
                "a rule has {key}"
            );
        }
        let action = rule["action"].as_object().expect("an action");
        for key in action.keys() {
            assert_eq!(key, "type", "an action has {key}");
        }
        let refuses = match action["type"].as_str() {
            Some("block") => true,
            Some("ignore-previous-rules") => false,
            other => panic!("an action this reading does not know: {other:?}"),
        };
        let trigger = rule["trigger"].as_object().expect("a trigger");
        for key in trigger.keys() {
            assert!(
                matches!(
                    key.as_str(),
                    "url-filter"
                        | "url-filter-is-case-sensitive"
                        | "resource-type"
                        | "load-type"
                        | "if-domain"
                        | "unless-domain"
                ),
                "a trigger has {key}"
            );
        }
        let pattern = trigger["url-filter"].as_str().expect("a pattern");
        assert!(
            is_a_pattern(pattern),
            "a pattern WebKit does not take: {pattern}"
        );
        let exact = trigger
            .get("url-filter-is-case-sensitive")
            .is_some_and(|exact| exact.as_bool().expect("true or false"));
        let pattern = RegexBuilder::new(pattern)
            .case_insensitive(!exact)
            .build()
            .unwrap_or_else(|error| panic!("{pattern}: {error}"));

        let kinds = words(trigger.get("resource-type"), "resource-type");
        assert!(
            trigger.get("resource-type").is_none() || !kinds.is_empty(),
            "a rule for no kind, which WebKit reads as every kind"
        );
        for kind in &kinds {
            assert!(
                matches!(
                    kind.as_str(),
                    "document"
                        | "top-document"
                        | "child-document"
                        | "image"
                        | "style-sheet"
                        | "script"
                        | "font"
                        | "raw"
                        | "fetch"
                        | "websocket"
                        | "ping"
                        | "other"
                        | "svg-document"
                        | "media"
                        | "popup"
                        | "csp-report"
                ),
                "a kind this reading does not know: {kind}"
            );
        }
        let load = words(trigger.get("load-type"), "load-type");
        let third_party = match load.iter().map(String::as_str).collect::<Vec<_>>()[..] {
            [] => None,
            ["third-party"] => Some(true),
            ["first-party"] => Some(false),
            _ => panic!("a load-type this reading does not know: {load:?}"),
        };
        let if_site = words(trigger.get("if-domain"), "if-domain");
        let unless_site = words(trigger.get("unless-domain"), "unless-domain");
        assert!(
            if_site.is_empty() || unless_site.is_empty(),
            "WebKit takes no rule with both"
        );
        for site in if_site.iter().chain(&unless_site) {
            let host = site.strip_prefix('*').unwrap_or(site);
            assert!(
                !host.is_empty()
                    && host
                        .chars()
                        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || "-._".contains(c)),
                "a site WebKit does not take: {site}"
            );
        }
        Rule {
            refuses,
            pattern,
            kinds,
            third_party,
            if_site,
            unless_site,
        }
    }

    fn holds(&self, address: &str, page: &str, kind: &str) -> bool {
        if !self.pattern.is_match(address) {
            return false;
        }
        let of_kind = self.kinds.is_empty() || self.kinds.iter().any(|word| names(word, kind));
        if !of_kind {
            return false;
        }
        let page = Address::parse(page).ok();
        if let Some(third_party) = self.third_party {
            let asked = Address::parse(address).ok();
            let same = match (
                asked.as_ref().and_then(Address::site),
                page.as_ref().and_then(Address::site),
            ) {
                (Some(asked), Some(page)) => asked == page,
                _ => false,
            };
            if third_party == same {
                return false;
            }
        }
        let host = page.as_ref().and_then(Address::host).unwrap_or("");
        let is_of = |site: &String| match site.strip_prefix('*') {
            Some(name) => host == name || host.ends_with(&format!(".{name}")),
            None => host == site,
        };
        if !self.if_site.is_empty() && !self.if_site.iter().any(is_of) {
            return false;
        }
        !self.unless_site.iter().any(is_of)
    }
}
