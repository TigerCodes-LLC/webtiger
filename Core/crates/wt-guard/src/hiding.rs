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
//!
//! **A person's rules, and a list's** (081). A person's own rules are few,
//! and every one of them is asked about for a page. A list a person added
//! has tens of thousands: its rules for named sites are found by the page's
//! site, and its rules for every site by what a page has in it (082).
//!
//! **Found by what a page has** (082). A selector that cannot match unless
//! some element has a certain class, or a certain id, is found by that
//! name: an engine that is given no list says which classes and ids a
//! document has, and is answered with the rules found by one of them. A
//! selector with no such name is found by nothing, and is for every
//! document, as a person's own rules are; a list has few of those, and no
//! more of one list's than [`MOST_FOUND_BY_NOTHING`] are given.

use std::collections::{HashMap, HashSet};

use adblock::filters::cosmetic::{CosmeticFilter, CosmeticFilterMask};
use serde_json::Value;

/// The most sites that the rules for every site may say they are not for,
/// between them, in a list for WebKit. An exception is said in every rule it
/// takes a site from, so a list can be far longer than the rules it was made
/// of: a few thousand rules for one selector and a few thousand exceptions
/// to it, which a person's rules have room for (066), would be a list of
/// gigabytes. A rule that would take the list past this is left out, and
/// counted: less is hidden than was written, and never more. Rules as people
/// write them, and as the public lists have them, come nowhere near it.
///
/// (The sites that rules for named sites name are not counted: there are
/// never more of them than were written, and a public list writes about as
/// many as this by itself, 081.)
pub(crate) const MOST_SITES_IN_A_LIST: usize = 100_000;

/// The most of one list's rules for every site that are found by no name
/// (082): they are given to every document, and a list that had nothing but
/// such rules would cost every page for them all. One past this is not
/// given to a page that is asked about, and is counted so.
pub(crate) const MOST_FOUND_BY_NOTHING: usize = 2_000;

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
    /// Whether it is a rule of a list a person added (081), and not one of
    /// their own.
    of_a_list: bool,
}

impl Hide {
    /// Whether the rule is for every site (but, it may be, some).
    pub(crate) fn is_for_every_site(&self) -> bool {
        self.sites.is_empty()
    }

    /// Whether what it names is found by a class or an id (082).
    pub(crate) fn is_found_by_a_name(&self) -> bool {
        found_by(&self.selector).is_some()
    }
}

/// The names a selector is found by (082 §3.1): for each part of it between
/// commas, the first class or id that is outside every bracket; a class as
/// `.name` and an id as `#name`, in small letters, each once. Nothing where
/// a part has none: such a selector is found by nothing.
///
/// Inside round brackets a name may be one an element must not have, or one
/// of several it may have (`:not(.a)`, `:is(.a, .b)`); inside square ones it
/// is no name at all (`[href*=".ads."]`). A name is read as CSS writes one,
/// what is escaped being the letter it stands for. Capitals are not minded:
/// a page read in the old way matches names without minding them, and the
/// engine does the matching (a rule given that matches nothing does
/// nothing).
pub(crate) fn found_by(selector: &str) -> Option<Vec<String>> {
    let mut names: Vec<String> = Vec::new();
    // The name of the part being read, once it has one.
    let mut found: Option<String> = None;
    let mut round = 0_usize;
    let mut square = false;
    let mut quote: Option<char> = None;
    let mut letters = selector.chars().peekable();
    while let Some(letter) = letters.next() {
        if let Some(open) = quote {
            if letter == '\\' {
                letters.next();
            } else if letter == open {
                quote = None;
            }
            continue;
        }
        match letter {
            '\\' => {
                letters.next();
            }
            '"' | '\'' => quote = Some(letter),
            '[' if !square => square = true,
            ']' if square => square = false,
            _ if square => {}
            '(' => round = round.saturating_add(1),
            ')' => round = round.saturating_sub(1),
            ',' if round == 0 => names.push(found.take()?),
            '.' | '#' if round == 0 && found.is_none() => {
                let name = identifier(&mut letters);
                if !name.is_empty() {
                    found = Some(format!("{letter}{}", name.to_ascii_lowercase()));
                }
            }
            _ => {}
        }
    }
    names.push(found?);
    names.sort_unstable();
    names.dedup();
    Some(names)
}

/// Reads a CSS identifier from where the letters stand: letters, digits,
/// `-`, `_`, anything beyond ASCII, and what is escaped (the letter after a
/// `\`, or up to six hex digits and one space after them). Nothing, where
/// what is escaped is no letter there is.
fn identifier(letters: &mut std::iter::Peekable<std::str::Chars<'_>>) -> String {
    let mut name = String::new();
    while let Some(&letter) = letters.peek() {
        if letter == '\\' {
            letters.next();
            let mut hex = String::new();
            while hex.len() < 6 {
                match letters.peek() {
                    Some(digit) if digit.is_ascii_hexdigit() => {
                        hex.push(*digit);
                        letters.next();
                    }
                    _ => break,
                }
            }
            if hex.is_empty() {
                match letters.next() {
                    Some(escaped) => name.push(escaped),
                    None => break,
                }
            } else {
                if letters.peek().is_some_and(char::is_ascii_whitespace) {
                    letters.next();
                }
                match u32::from_str_radix(&hex, 16).ok().and_then(char::from_u32) {
                    Some(escaped) => name.push(escaped),
                    None => return String::new(),
                }
            }
        } else if letter.is_ascii_alphanumeric()
            || letter == '-'
            || letter == '_'
            || !letter.is_ascii()
        {
            name.push(letter);
            letters.next();
        } else {
            break;
        }
    }
    name
}

/// A name's number, to find rules by: the same for the same name for as
/// long as the rules are held, and nothing more is asked of it.
fn number_of(name: &str) -> u64 {
    // (FNV-1a.)
    name.bytes().fold(0xcbf2_9ce4_8422_2325, |number, byte| {
        (number ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    })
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
            of_a_list: false,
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
    /// The rules asked about for every page: a person's own that are for
    /// every site. By their place among the rules.
    for_every_site: Vec<u32>,
    /// The rules for named sites, by each site one names: a rule's place,
    /// and the place of the site among those it names; in the order of the
    /// sites' names, once the rules are settled. A rule is found by a page's
    /// host, and by each name the host is under.
    by_site: Vec<(u32, u32)>,
    /// A list's rules for every site, by each name one is found by (082):
    /// the name's number and the rule's place; in the order of the numbers,
    /// once the rules are settled.
    by_name: Vec<(u64, u32)>,
    /// A list's rules for every site that are found by no name, by their
    /// place: asked about for every page, as `for_every_site` are.
    by_nothing: Vec<u32>,
    /// How many of those the list being taken has had so far.
    by_nothing_of_this_list: usize,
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
    /// Takes a line that hides, or an exception: a person's own, or
    /// (`of_a_list`) one of a list they added. (One that is unusable is
    /// nothing here.) What is hidden in a page is asked once the last line
    /// is taken and the rules are settled.
    pub(crate) fn take(&mut self, line: Line, of_a_list: bool) {
        match line {
            Line::Hide(mut hide) => {
                hide.of_a_list = of_a_list;
                // (More rules than a number of this size counts are not
                // found by a page: there are no such rules.)
                if let Ok(place) = u32::try_from(self.hides.len()) {
                    if !hide.is_for_every_site() {
                        for site in 0..hide.sites.len() {
                            if let Ok(site) = u32::try_from(site) {
                                self.by_site.push((place, site));
                            }
                        }
                    } else if !of_a_list {
                        self.for_every_site.push(place);
                    } else if let Some(names) = found_by(&hide.selector) {
                        self.by_name
                            .extend(names.iter().map(|name| (number_of(name), place)));
                    } else if self.by_nothing_of_this_list < MOST_FOUND_BY_NOTHING {
                        self.by_nothing_of_this_list =
                            self.by_nothing_of_this_list.saturating_add(1);
                        self.by_nothing.push(place);
                    }
                }
                self.hides.push(hide);
            }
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

    /// Another list's lines follow (081): what is counted of one list is
    /// counted from nothing again.
    pub(crate) fn begin_list(&mut self) {
        self.by_nothing_of_this_list = 0;
    }

    /// The last line is taken: the rules for named sites are put in the
    /// order of the sites' names, and those found by a name in the order of
    /// the names' numbers, to be found by them; and the room that was kept
    /// for more rules than came is let go, the rules being held for as long
    /// as the blocker is.
    pub(crate) fn settle(&mut self) {
        let mut by_site = std::mem::take(&mut self.by_site);
        by_site.sort_by(|one, other| self.site(*one).cmp(self.site(*other)));
        by_site.shrink_to_fit();
        self.by_site = by_site;
        self.by_name.sort_unstable();
        self.by_name.dedup();
        self.by_name.shrink_to_fit();
        self.by_nothing.shrink_to_fit();
        self.for_every_site.shrink_to_fit();
        self.hides.shrink_to_fit();
        for sites in self.unhides.values_mut() {
            sites.shrink_to_fit();
        }
        self.unhides.shrink_to_fit();
    }

    /// The site a rule names, by the rule's place and the site's among
    /// those it names. (Nothing, for places there are none of.)
    fn site(&self, (rule, site): (u32, u32)) -> &str {
        let found = usize::try_from(rule)
            .ok()
            .and_then(|rule| self.hides.get(rule))
            .zip(usize::try_from(site).ok())
            .and_then(|(hide, site)| hide.sites.get(site));
        found.map_or("", |site| site)
    }

    /// The places of the rules that name this site, itself: those of
    /// `by_site` that are at its name.
    fn naming(&self, name: &str) -> impl Iterator<Item = u32> + '_ {
        let from = self.by_site.partition_point(|at| self.site(*at) < name);
        let name = name.to_owned();
        self.by_site
            .get(from..)
            .unwrap_or_default()
            .iter()
            .take_while(move |at| self.site(**at) == name)
            .map(|(rule, _)| *rule)
    }

    /// The selectors hidden in a page of this host, as an address has it
    /// (in small letters), whatever the page has in it: in the order they
    /// were written, each once. Of a person's own rules; and of a list's,
    /// those for named sites (081) and those for every site that are found
    /// by no name (082).
    pub(crate) fn for_host(&self, host: &str) -> Vec<&str> {
        // The rules that may be for this page: those for every page, and
        // those that name the host or a name it is under.
        let mut places = self.for_every_site.clone();
        places.extend(&self.by_nothing);
        for name in std::iter::once(host).chain(above(host)) {
            places.extend(self.naming(name));
        }
        self.hidden_by(places, host)
    }

    /// The selectors hidden in a page of this host by the classes and ids
    /// it has (082): of a list's rules for every site, those found by one of
    /// `names` (a class as `.name`, an id as `#name`; capitals not minded),
    /// in the order they were written, each once. A rule is given where the
    /// page has any of the names it is found by; whether it matches is the
    /// engine's to find.
    pub(crate) fn having<'a>(
        &self,
        host: &str,
        names: impl IntoIterator<Item = &'a str>,
    ) -> Vec<&str> {
        let mut places: Vec<u32> = Vec::new();
        for name in names {
            let name = name.to_ascii_lowercase();
            let number = number_of(&name);
            let from = self.by_name.partition_point(|(at, _)| *at < number);
            let found = self
                .by_name
                .get(from..)
                .unwrap_or_default()
                .iter()
                .take_while(|(at, _)| *at == number)
                .map(|(_, place)| *place);
            // (Were two names ever to have one number, a rule would be given
            // to a page that has neither of its names, where it matches
            // nothing.)
            places.extend(found);
        }
        self.hidden_by(places, host)
    }

    /// Of the rules at these places, the selectors hidden in a page of this
    /// host: in the order the rules were written, each once, with what is
    /// not for this site and what is excepted there taken out.
    fn hidden_by(&self, mut places: Vec<u32>, host: &str) -> Vec<&str> {
        // (A rule that is there more than once, by several sites or names,
        // is settled once, below.)
        places.sort_unstable();
        let mut hidden: Vec<&str> = Vec::new();
        // The selectors a rule for this host has named so far. Whether one
        // is hidden here or excepted is the same for every rule that names
        // it, and is found once.
        let mut settled: HashSet<&str> = HashSet::new();
        let rules = places
            .into_iter()
            .filter_map(|place| self.hides.get(usize::try_from(place).ok()?));
        for hide in rules {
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
    /// written, and never more. So is a rule for every site that would have
    /// such rules say they are not for more sites than a list may
    /// (`MOST_SITES_IN_A_LIST`).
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
                    room = room.saturating_sub(sites.not_for());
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
    /// How many sites the rule says it is not for.
    fn not_for(&self) -> usize {
        match self {
            Sites::Every | Sites::Only(_) => 0,
            Sites::AllBut(sites) => sites.len(),
        }
    }
}

impl Hide {
    /// Where the rule hides, given what exceptions take away from the rules
    /// that name the same thing; `None` when WebKit's form cannot say it,
    /// and when it is for every site but more than the list has `room` for.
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

#[cfg(test)]
mod tests {
    use super::found_by;

    /// The names a selector is found by, as they are read: what a rule of a
    /// list can be, and what is no selector at all (which the blocker's
    /// library does not let through, and which is read all the same).
    #[test]
    fn the_names_a_selector_is_found_by_are_read_whatever_it_is() {
        let table: &[(&str, Option<&[&str]>)] = &[
            (".ad-banner", Some(&[".ad-banner"])),
            ("#sponsored", Some(&["#sponsored"])),
            ("div#sponsored.wide", Some(&["#sponsored"])),
            (".Ad", Some(&[".ad"])),
            // Each once, in the order of the names.
            (".b, .a", Some(&[".a", ".b"])),
            (".a, .a > b", Some(&[".a"])),
            (".a, [data-ad]", None),
            ("[data-ad], .a", None),
            (":is(.a, .b) .c", Some(&[".c"])),
            (":is(.a, .b)", None),
            ("a[href*='#promo']", None),
            // What is between quotes of either kind is read to the quote
            // that ends it; and what is in square brackets is no name,
            // quoted or not.
            ("a[title='x].y'] .z", Some(&[".z"])),
            ("a[title=\"x].y\"] .z", Some(&[".z"])),
            ("a[href*=.ads].tracked", Some(&[".tracked"])),
            ("a[href*=#ads]", None),
            // What is escaped: a letter, a number of up to six digits with
            // one space after it, and a number that is no letter's.
            (".ad\\:top", Some(&[".ad:top"])),
            (".ad\\3a top", Some(&[".ad:top"])),
            (".\\31 23", Some(&[".123"])),
            (".x\\000061bc", Some(&[".xabc"])),
            (".x\\61  y", Some(&[".xa"])),
            ("#a\\.b", Some(&["#a.b"])),
            (".x\\110000 y", None),
            (".a\\", Some(&[".a"])),
            // What is no selector.
            ("", None),
            (".", None),
            ("#", None),
            (". a", None),
            (".a,", None),
            (",.a", None),
            ("div", None),
            (".a)) .b, .c", Some(&[".a", ".c"])),
        ];
        for (selector, expected) in table {
            let expected: Option<Vec<String>> =
                expected.map(|names| names.iter().map(|name| (*name).to_owned()).collect());
            assert_eq!(found_by(selector), expected, "{selector:?}");
        }
    }
}
