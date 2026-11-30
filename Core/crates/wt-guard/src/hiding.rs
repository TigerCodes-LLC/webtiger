//! What Guard's rules hide (080): the rules that name part of a page by a
//! selector, and say it is not to be drawn.
//!
//! **Hiding, and nothing else.** A rule that reads a page's text or shape,
//! that changes a style, or that puts a script in a page is not taken: it
//! is read by the library, found to be one of those, and left unused.
//!
//! **A selector, and nothing more.** The library reads what follows `##`
//! with a browser engine's own reader of selectors, and what that reader
//! does not take for a selector is no rule. What leaves here for a page is
//! the selector as that reader wrote it out again. That reader takes any
//! name after a colon; an engine does not (WebKit leaves out a rule whose
//! selector has a name it does not know, 080 §3.3). So a selector is taken
//! only when every such name is one of CSS's own that the engines were seen
//! to take (`KNOWN`): the count a person is shown is of rules that hold.
//!
//! **A rule is for pages of a site** by the host of the page a tab shows:
//! that host, or any name under it (080 D2). An exception (`#@#`) takes a
//! site out of the rules that name the same thing; with none to take from,
//! it does nothing (080 D6).
//!
//! **WebKit's form** has one rule for what hides: a selector, for pages of
//! some sites or for every page but some, and never both at once. A rule it
//! cannot say is left out whole, and counted (076 D5). What WebKit does
//! with such rules was measured (080 §3.3).
//!
//! **What a question costs** grows with the length of the rules and not
//! with its square, whatever they are: Android asks what is hidden as every
//! document starts, and a list is made at every start of the app. So the
//! exceptions are kept by the selector they name, and a selector is settled
//! once in a question.

use std::collections::{HashMap, HashSet};

use adblock::filters::cosmetic::{CosmeticFilter, CosmeticFilterMask};
use serde_json::Value;

/// The most sites that the rules that hide may name between them in a list
/// for WebKit. An exception is said in every rule it takes a site from, so
/// a list can be far longer than the rules it was made of: a few thousand
/// rules for one selector and a few thousand exceptions to it, which a
/// person's rules have room for (066), would be a list of gigabytes. A rule
/// that would take the list past this is left out, and counted: less is
/// hidden than was written, and never more. Rules as people write them come
/// nowhere near it: a person's rules cannot themselves name so many.
pub(crate) const MOST_SITES_IN_A_LIST: usize = 100_000;

/// The names of some sites. (Held as little as says them: a rule is kept
/// for as long as the rules are.)
type Names = Box<[Box<str>]>;

/// A rule that hides what a selector names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Hide {
    selector: Box<str>,
    /// The sites it is for: each a host, for itself and every name under it.
    /// None: every site.
    sites: Names,
    /// The sites it is not for.
    not_sites: Names,
}

/// An exception: on these sites, what the selector names is not hidden.
/// It always names a site: an exception for every site is not a rule the
/// blocker's library reads, and is none here.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Unhide {
    selector: Box<str>,
    sites: Names,
}

/// A line about a page's content, as Guard takes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Line {
    Hide(Hide),
    Unhide(Unhide),
    /// A rule Guard does not take: one that does more than hide, one for
    /// sites named in a way that is no host's, an exception for every site
    /// but some.
    Unusable,
}

impl Line {
    /// Reads a rule the library parsed, with its own text kept (parsed in
    /// its debug way).
    pub(crate) fn read(rule: &CosmeticFilter) -> Line {
        // A script for a page, a change of style, or the removal of
        // something: more than hiding.
        if rule.mask.contains(CosmeticFilterMask::SCRIPT_INJECT)
            || rule.action.is_some()
            || rule.selector.is_empty()
        {
            return Line::Unusable;
        }
        // One selector, with nothing of the lists' own that is no CSS.
        let Some(selector) = rule.plain_css_selector() else {
            return Line::Unusable;
        };
        let Some((before, _)) = rule.raw_line.as_deref().and_then(|raw| raw.split_once('#')) else {
            return Line::Unusable;
        };
        let Some((sites, not_sites)) = sites_of(before) else {
            return Line::Unusable;
        };
        if !names_only_what_is_known(selector) {
            return Line::Unusable;
        }
        let selector: Box<str> = selector.into();
        if rule.mask.contains(CosmeticFilterMask::UNHIDE) {
            // An exception that names a site it is not for says more than
            // an exception here can: not taken. (The library reads no such
            // line as a rule today, nor one for every site, so nothing
            // comes this way; the tests hold what such lines do, should
            // that change.)
            if !not_sites.is_empty() {
                return Line::Unusable;
            }
            return Line::Unhide(Unhide { selector, sites });
        }
        Line::Hide(Hide {
            selector,
            sites,
            not_sites,
        })
    }
}

/// The names that may follow a colon in a selector Guard takes: the kinds
/// of state and of place CSS has, and the parts of an element it names.
/// Each was given to WebKit in a rule, which took it (the adapter's suite
/// holds that, from the same list of selectors the tests here read). A name
/// of one engine's own (`-webkit-any`), and one nobody knows, is not here.
const KNOWN: &[&str] = &[
    // What takes selectors of its own.
    "not",
    "has",
    "is",
    "where",
    // Where among its kin.
    "root",
    "empty",
    "first-child",
    "last-child",
    "only-child",
    "first-of-type",
    "last-of-type",
    "only-of-type",
    "nth-child",
    "nth-last-child",
    "nth-of-type",
    "nth-last-of-type",
    // What state it is in.
    "hover",
    "active",
    "focus",
    "focus-within",
    "focus-visible",
    "link",
    "visited",
    "any-link",
    "target",
    "checked",
    "disabled",
    "enabled",
    "required",
    "optional",
    "read-only",
    "read-write",
    "placeholder-shown",
    "lang",
    // The parts of an element.
    "before",
    "after",
    "first-line",
    "first-letter",
    "placeholder",
    "selection",
    "marker",
];

/// Whether every name after a colon in a selector is one of [`KNOWN`]. The
/// selector is one the library's reader took, written out again by it: so
/// what is in quotes or in an attribute's brackets is closed, and a mark
/// said as itself has a `\` before it.
fn names_only_what_is_known(selector: &str) -> bool {
    let mut letters = selector.chars().peekable();
    // The quote a string was opened with, while inside one: there a colon
    // is text. (An attribute's value that is not in quotes is a name, and a
    // name has no colon that is not said as itself.)
    let mut quoted: Option<char> = None;
    while let Some(letter) = letters.next() {
        if letter == '\\' {
            // A mark said as itself: whatever it is, it is no colon's.
            letters.next();
            continue;
        }
        if let Some(quote) = quoted {
            if letter == quote {
                quoted = None;
            }
            continue;
        }
        match letter {
            '"' | '\'' => quoted = Some(letter),
            ':' => {
                // (Two colons name a part of an element; one, either.)
                if letters.peek() == Some(&':') {
                    letters.next();
                }
                let mut name = String::new();
                while let Some(next) = letters.peek().copied() {
                    if next.is_ascii_alphanumeric() || next == '-' || next == '_' {
                        name.push(next.to_ascii_lowercase());
                        letters.next();
                    } else {
                        break;
                    }
                }
                if !KNOWN.contains(&name.as_str()) {
                    return false;
                }
            }
            _ => {}
        }
    }
    true
}

/// The sites a rule names before its `#`: those it is for, and those it is
/// not (`~`). `None` when one of them is no host's name: a company's every
/// country (`shop.*`), a name that is not ASCII, anything else.
fn sites_of(before: &str) -> Option<(Names, Names)> {
    let mut sites: Vec<Box<str>> = Vec::new();
    let mut not_sites: Vec<Box<str>> = Vec::new();
    for named in before.split(',').map(str::trim) {
        if named.is_empty() {
            continue;
        }
        let (not, name) = match named.strip_prefix('~') {
            Some(name) => (true, name),
            None => (false, named),
        };
        if !is_a_host(name) {
            return None;
        }
        let name: Box<str> = name.to_ascii_lowercase().into();
        if not {
            not_sites.push(name);
        } else {
            sites.push(name);
        }
    }
    Some((sites.into(), not_sites.into()))
}

/// Whether a name is a host's, as a rule may write one: labels of letters,
/// digits and hyphens, with dots between them.
fn is_a_host(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 253
        && name.split('.').all(|label| {
            !label.is_empty()
                && label.len() <= 63
                && label
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
        })
}

/// The names a host is a name under: each of its ends that begins after a
/// dot (`b.c` and `c`, of `a.b.c`).
fn above(host: &str) -> impl Iterator<Item = &str> {
    std::iter::successors(after_a_dot(host), |rest| after_a_dot(rest))
}

/// What follows a name's first dot.
fn after_a_dot(name: &str) -> Option<&str> {
    name.split_once('.').map(|(_, rest)| rest)
}

/// Whether a host is a site, or a name under it.
fn is_under(host: &str, site: &str) -> bool {
    host == site || above(host).any(|name| name == site)
}

impl Hide {
    fn is_for(&self, host: &str) -> bool {
        (self.sites.is_empty() || self.sites.iter().any(|site| is_under(host, site)))
            && !self.not_sites.iter().any(|site| is_under(host, site))
    }
}

/// What a set of rules hides.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Hiding {
    hides: Vec<Hide>,
    /// The exceptions, by the selector they name: the sites they take out
    /// of the rules that name the same, as they were written.
    unhides: HashMap<Box<str>, Vec<Box<str>>>,
    /// How many lines the exceptions were.
    exceptions: u32,
}

/// What hides, in WebKit's form: the rules, and how many of the lines they
/// were made of are said by them (`kept`) and how many the form cannot say
/// (`left_out`).
pub(crate) struct InWebKitsForm {
    pub(crate) rules: Vec<Value>,
    pub(crate) kept: u32,
    pub(crate) left_out: u32,
}

impl Hiding {
    /// Takes a line that hides, or an exception. (One that is unusable is
    /// nothing here.)
    pub(crate) fn take(&mut self, line: Line) {
        match line {
            Line::Hide(hide) => self.hides.push(hide),
            Line::Unhide(unhide) => {
                self.exceptions = self.exceptions.saturating_add(1);
                self.unhides
                    .entry(unhide.selector)
                    .or_default()
                    .extend(unhide.sites.into_vec());
            }
            Line::Unusable => {}
        }
    }

    /// Lets go of the room that was kept for more rules than came: the rules
    /// are held for as long as the blocker is.
    pub(crate) fn settle(&mut self) {
        self.hides.shrink_to_fit();
        for sites in self.unhides.values_mut() {
            sites.shrink_to_fit();
        }
        self.unhides.shrink_to_fit();
    }

    /// The selectors hidden in a page of this host, as an address has it
    /// (in small letters): in the order they were written, each once.
    pub(crate) fn for_host(&self, host: &str) -> Vec<&str> {
        let mut hidden: Vec<&str> = Vec::new();
        // The selectors a rule for this host has named so far. Whether one
        // is hidden here or excepted is the same for every rule that names
        // it, and is found once.
        let mut settled: HashSet<&str> = HashSet::new();
        for hide in &self.hides {
            let selector: &str = &hide.selector;
            if !hide.is_for(host) || !settled.insert(selector) {
                continue;
            }
            let excepted = self
                .unhides
                .get(selector)
                .is_some_and(|sites| sites.iter().any(|site| is_under(host, site)));
            if !excepted {
                hidden.push(selector);
            }
        }
        hidden
    }

    /// The rules in WebKit's form, in the order they were written.
    ///
    /// An exception is said by the rule it takes a site from: that rule is
    /// for every page but that site's. A rule for some sites, with one of
    /// them taken away whole, is for the rest. What the form cannot say is
    /// a rule for some sites and not for others at once: a site excepted
    /// that is a name under one the rule is for, or a rule that says both
    /// itself. Such a rule is left out, and hides nothing: less than was
    /// written, and never more. So is a rule that would have the list name
    /// more sites than a list may (`MOST_SITES_IN_A_LIST`).
    pub(crate) fn in_webkits_form(&self) -> InWebKitsForm {
        let mut made = InWebKitsForm {
            rules: Vec::new(),
            // An exception is said, wherever a rule is: by that rule.
            kept: self.exceptions,
            left_out: 0,
        };
        let none = TakenAway::default();
        // What is taken away from each selector's rules, read once for all
        // the rules that name it.
        let mut read: HashMap<&str, TakenAway<'_>> = HashMap::new();
        let mut room = MOST_SITES_IN_A_LIST;
        for hide in &self.hides {
            let selector: &str = &hide.selector;
            let away = match self.unhides.get(selector) {
                Some(written) => &*read
                    .entry(selector)
                    .or_insert_with(|| TakenAway::of(written)),
                None => &none,
            };
            match hide.trigger(away, room) {
                Some(Trigger::Nowhere) => made.kept = made.kept.saturating_add(1),
                Some(Trigger::Where(sites)) => {
                    made.kept = made.kept.saturating_add(1);
                    room = room.saturating_sub(sites.named());
                    made.rules.push(rule(selector, &sites));
                }
                None => made.left_out = made.left_out.saturating_add(1),
            }
        }
        made
    }
}

/// The sites that exceptions take away from the rules that name one
/// selector: read once, to be asked about by each of those rules without
/// going through them all again.
#[derive(Default)]
struct TakenAway<'a> {
    /// In the order written, each once.
    sites: Vec<&'a str>,
    /// The same, to be asked whether a name is one of them.
    named: HashSet<&'a str>,
    /// Every name that one of them is a name under.
    above: HashSet<&'a str>,
}

impl<'a> TakenAway<'a> {
    fn of(written: &'a [Box<str>]) -> Self {
        let mut taken = TakenAway::default();
        for site in written {
            let site: &str = site;
            if taken.named.insert(site) {
                taken.sites.push(site);
                taken.above.extend(above(site));
            }
        }
        taken
    }

    /// Whether a site is taken away whole: it, or a site it is a name
    /// under, is one of these.
    fn takes(&self, site: &str) -> bool {
        self.named.contains(site) || above(site).any(|name| self.named.contains(name))
    }
}

/// Where a rule hides, as WebKit's form says it.
enum Trigger {
    /// On no page: every site it was for is taken away by an exception.
    Nowhere,
    Where(Sites),
}

/// The pages a rule of WebKit's is for.
enum Sites {
    Every,
    /// Pages of these sites, and of any name under them.
    Only(Vec<String>),
    /// Every page but these sites', and any name under them.
    AllBut(Vec<String>),
}

impl Sites {
    /// How many sites the rule names.
    fn named(&self) -> usize {
        match self {
            Sites::Every => 0,
            Sites::Only(sites) | Sites::AllBut(sites) => sites.len(),
        }
    }
}

impl Hide {
    /// Where the rule hides, given what exceptions take away from the rules
    /// that name the same thing; `None` when WebKit's form cannot say it,
    /// and when it would name more sites than the list has `room` for.
    fn trigger(&self, away: &TakenAway<'_>, room: usize) -> Option<Trigger> {
        if self.sites.is_empty() {
            // For every site: but those it says, and those taken away.
            // (Asked before the rule is made: one that is too long is not
            // written out to be thrown away.)
            if self.not_sites.len().saturating_add(away.sites.len()) > room {
                return None;
            }
            let mut said: HashSet<&str> = HashSet::new();
            let but: Vec<String> = self
                .not_sites
                .iter()
                .map(|site| &**site)
                .chain(away.sites.iter().copied())
                .filter(|site| said.insert(site))
                .map(str::to_owned)
                .collect();
            return Some(Trigger::Where(if but.is_empty() {
                Sites::Every
            } else {
                Sites::AllBut(but)
            }));
        }
        // For some sites. One it also says it is not for, under one it is
        // for, is "these and not those" at once.
        if !self.not_sites.is_empty() {
            let own: HashSet<&str> = self.sites.iter().map(|site| &**site).collect();
            if self
                .not_sites
                .iter()
                .any(|not| own.contains(&**not) || above(not).any(|name| own.contains(name)))
            {
                return None;
            }
        }
        // A site taken away that is a name under one the rule is for: the
        // same.
        if self.sites.iter().any(|site| away.above.contains(&**site)) {
            return None;
        }
        // What is left once the sites taken away whole are gone.
        let left: Vec<String> = self
            .sites
            .iter()
            .filter(|site| !away.takes(site))
            .map(|site| site.to_string())
            .collect();
        if left.len() > room {
            return None;
        }
        Some(if left.is_empty() {
            Trigger::Nowhere
        } else {
            Trigger::Where(Sites::Only(left))
        })
    }
}

/// A rule of WebKit's that hides what a selector names. A site is written
/// with a `*` before it: itself, and every name under it.
fn rule(selector: &str, sites: &Sites) -> Value {
    let with_stars =
        |sites: &[String]| -> Vec<String> { sites.iter().map(|site| format!("*{site}")).collect() };
    let mut trigger = serde_json::Map::new();
    trigger.insert("url-filter".to_owned(), Value::from(".*"));
    match sites {
        Sites::Every => {}
        Sites::Only(sites) => {
            trigger.insert("if-domain".to_owned(), Value::from(with_stars(sites)));
        }
        Sites::AllBut(sites) => {
            trigger.insert("unless-domain".to_owned(), Value::from(with_stars(sites)));
        }
    }
    serde_json::json!({
        "action": { "type": "css-display-none", "selector": selector },
        "trigger": Value::Object(trigger),
    })
}
