//! Guard's rules as WebKit reads them (076).
//!
//! WebKit has no question an app can answer for each request. It takes a
//! list of rules in a form of its own, compiles it, and applies it itself.
//! This turns Guard's rules, in the syntax the public lists are written in,
//! into such a list: each rule's pattern and sites by the blocker library's
//! own conversion, mended and checked here; its kinds of request in
//! WebKit's own words, and the list put together, here.
//!
//! **The list never refuses what the rules do not say.** A rule WebKit's
//! form cannot say is left out whole, and counted (076 D5): half a rule
//! refuses what nobody wrote a rule against. Where the form can say a rule
//! for some of the kinds of request it names, it is kept for those: that
//! refuses less, and never more.
//!
//! **The order is the meaning.** WebKit acts on the rules of a list that
//! match a request from the last to the first, and stops at one that undoes
//! those before it. So: the rules that refuse; then the exceptions, which
//! undo them; then the rules no exception undoes; and last one rule that
//! undoes everything for a page's own document, which Guard never refuses
//! (064 D5) and WebKit's form has no other way to say. **And after that
//! rule, what hides** (080): a rule that hides is undone by it with the
//! rest where it stands before it, in the page a tab shows; after it, it
//! holds there and in the page's frames (080 §3.3).
//!
//! **What WebKit does was measured** (076 §5.2), in the adapter's suite:
//! the shapes of pattern it takes, the kinds it names and what each holds
//! for, the order, and that a list of nothing is none it takes.
//!
//! **One rule WebKit will not compile is a list it will not compile.** So
//! nothing leaves here but patterns of the few shapes this file makes, and
//! sites that are hosts: `takes` and `are_hosts` are the gate.

use std::panic::{AssertUnwindSafe, catch_unwind};

use adblock::content_blocking::{CbRule, CbRuleEquivalent, CbType};
use adblock::filters::network::{FilterPart, NetworkFilter, NetworkFilterMask};
use adblock::lists::{ParseOptions, ParsedLine, RuleTypes, parse_filter};
use serde_json::Value;
use wt_core::Address;

use crate::hiding::{Hiding, Line};

/// The lists' `^`, where more of the address follows it: any character but
/// a letter, a digit, and `_`, `-`, `.`, `%`.
const SEPARATOR: &str = "[^a-zA-Z0-9_.%-]";

/// What follows a host in an address: its port, or its path.
const AFTER_A_HOST: &str = "[:/]";

/// What follows a host's name where the name may go on: its port, its path,
/// or the dot before the labels after it.
const AFTER_A_NAME: &str = "[.:/]";

/// Guard's rules as a list WebKit compiles, and how much of them is in it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuleList {
    /// The list, in the form WebKit reads: JSON, an array of rules. Empty
    /// (no text at all) when no rule is in it: there is then no list.
    pub rules: String,
    /// A name made from the list itself: the same list has the same name
    /// wherever and whenever it is made, and another list another. Empty
    /// when there is no list.
    pub name: String,
    /// How many of the rules are in the list.
    pub kept: u32,
    /// How many rules WebKit's form cannot say, left out whole.
    pub left_out: u32,
}

impl RuleList {
    /// The list of these lists' rules: each a list's whole text, a rule to a
    /// line, as [`crate::Guard::with_rules`] takes them. What is no rule is
    /// ignored, as a comment is, and only the rules for requests are taken.
    #[must_use]
    pub fn of_rules<'a>(lists: impl IntoIterator<Item = &'a str>) -> RuleList {
        crate::sites::tell_the_blocker();
        let requests_only = ParseOptions {
            rule_types: RuleTypes::NetworkOnly,
            ..ParseOptions::default()
        };
        let content_only = ParseOptions {
            rule_types: RuleTypes::CosmeticOnly,
            ..ParseOptions::default()
        };
        let lines: Vec<&str> = lists.into_iter().flat_map(str::lines).collect();
        // (Parsed so that each rule keeps its own text: the conversion reads
        // a rule's sites from it.)
        let parsed: Vec<NetworkFilter<'_>> = lines
            .iter()
            .filter_map(|line| match parse_filter(line, true, requests_only) {
                Ok(ParsedLine::Network(rule)) => Some(rule),
                _ => None,
            })
            .collect();
        // What hides (080): the rules for a page's content that name a
        // thing by a selector. The rest of those are no rules here.
        let mut hiding = Hiding::default();
        for line in &lines {
            if let Ok(ParsedLine::Cosmetic(rule)) = parse_filter(line, true, content_only) {
                hiding.take(Line::read(&rule), false);
            }
        }
        // A rule that says another is no rule takes that one away, and is
        // none itself: neither is in the list, and neither was left out.
        let undone: Vec<_> = parsed
            .iter()
            .filter(|rule| rule.is_badfilter())
            .map(NetworkFilter::get_id)
            .collect();

        let mut parts = Parts::default();
        for rule in parsed {
            if rule.is_badfilter() || undone.contains(&rule.get_id()) {
                continue;
            }
            parts.take(rule);
        }
        parts.into_list(&hiding)
    }

    /// Whether there is no list: nothing for WebKit to hold anything
    /// against. (Rules may be kept all the same: a rule that hides and the
    /// exception that takes every site from it are said by saying nothing.)
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.rules.is_empty()
    }

    fn none(kept: u32, left_out: u32) -> RuleList {
        RuleList {
            rules: String::new(),
            name: String::new(),
            kept,
            left_out,
        }
    }
}

/// A list's rules as they are gathered, by where in the list they go.
#[derive(Default)]
struct Parts {
    refusing: Vec<Value>,
    exceptions: Vec<Value>,
    /// Rules that refuse whatever an exception says (`$important`).
    whatever: Vec<Value>,
    kept: u32,
    left_out: u32,
}

impl Parts {
    fn take(&mut self, rule: NetworkFilter<'_>) {
        let important = rule.mask.contains(NetworkFilterMask::IS_IMPORTANT);
        let converted = converted(rule).and_then(|(rules, kinds)| {
            rules
                .iter()
                .map(|rule| {
                    Some((
                        rule.action.typ == CbType::IgnorePreviousRules,
                        in_json(rule, &kinds)?,
                    ))
                })
                .collect::<Option<Vec<_>>>()
        });
        let Some(converted) = converted else {
            self.left_out = self.left_out.saturating_add(1);
            return;
        };
        self.kept = self.kept.saturating_add(1);
        for (undoes, rule) in converted {
            if undoes {
                self.exceptions.push(rule);
            } else if important {
                self.whatever.push(rule);
            } else {
                self.refusing.push(rule);
            }
        }
    }

    fn into_list(self, hiding: &Hiding) -> RuleList {
        let hidden = hiding.in_webkits_form();
        let kept = self.kept.saturating_add(hidden.kept);
        let left_out = self.left_out.saturating_add(hidden.left_out);
        let for_requests = self.kept > 0;
        if !for_requests && hidden.rules.is_empty() {
            return RuleList::none(kept, left_out);
        }
        let mut rules = self.refusing;
        rules.extend(self.exceptions);
        rules.extend(self.whatever);
        if for_requests {
            rules.push(for_a_pages_own_document());
        }
        // What hides, after the rule that undoes everything before it for a
        // page's own document: before it, that rule undoes this too.
        rules.extend(hidden.rules);
        // (Rules of text and lists of text: there is nothing in one that
        // JSON cannot say. Were there, there is no list.)
        let Ok(rules) = serde_json::to_string(&rules) else {
            return RuleList::none(0, left_out.saturating_add(kept));
        };
        RuleList {
            name: name_of(&rules),
            rules,
            kept,
            left_out,
        }
    }
}

/// The list's last rule: whatever the rules before it say, a page's own
/// document is not refused. (For that document alone: a frame is a
/// document too, and the rules hold for a frame.)
fn for_a_pages_own_document() -> Value {
    serde_json::json!({
        "action": { "type": "ignore-previous-rules" },
        "trigger": { "url-filter": ".*", "resource-type": ["top-document"] },
    })
}

/// The kinds of request a rule is for.
enum Kinds {
    /// It names none: every kind.
    Every,
    /// These, in WebKit's words.
    These(Vec<&'static str>),
}

impl Kinds {
    /// A rule's kinds, in WebKit's own words for them, as WebKit was
    /// measured to hold each (076 §5.2). `None` for a rule that is for kinds
    /// of which WebKit names none.
    ///
    /// The library's conversion has fewer words than WebKit: it writes what
    /// a script fetches as every load with no kind of its own (a web socket
    /// among them), has no word for a web socket or a ping, and writes a
    /// frame as any document. So the kinds are named here.
    fn of(mask: NetworkFilterMask) -> Option<Kinds> {
        if mask.contains(NetworkFilterMask::FROM_NETWORK_TYPES) {
            return Some(Kinds::Every);
        }
        let named = [
            (NetworkFilterMask::FROM_SUBDOCUMENT, "child-document"),
            (NetworkFilterMask::FROM_XMLHTTPREQUEST, "fetch"),
            (NetworkFilterMask::FROM_FONT, "font"),
            (NetworkFilterMask::FROM_IMAGE, "image"),
            (NetworkFilterMask::FROM_MEDIA, "media"),
            (NetworkFilterMask::FROM_PING, "ping"),
            (NetworkFilterMask::FROM_SCRIPT, "script"),
            (NetworkFilterMask::FROM_STYLESHEET, "style-sheet"),
            (NetworkFilterMask::FROM_WEBSOCKET, "websocket"),
        ];
        let mut kinds: Vec<&'static str> = named
            .into_iter()
            .filter(|(flag, _)| mask.contains(*flag))
            .map(|(_, word)| word)
            .collect();
        // What WebKit calls "other" is a beacon as well, which the lists
        // call a ping: only a rule for both is for all of it. (And what the
        // lists call an object has no word: WebKit has none to load.)
        if mask.contains(NetworkFilterMask::FROM_OTHER | NetworkFilterMask::FROM_PING) {
            kinds.push("other");
        }
        (!kinds.is_empty()).then_some(Kinds::These(kinds))
    }
}

/// A rule as JSON, for the kinds it is for.
fn in_json(rule: &CbRule, kinds: &Kinds) -> Option<Value> {
    let mut rule = serde_json::to_value(rule).ok()?;
    let trigger = rule.get_mut("trigger")?.as_object_mut()?;
    match kinds {
        Kinds::Every => trigger.remove("resource-type"),
        Kinds::These(kinds) => {
            trigger.insert("resource-type".to_owned(), Value::from(kinds.clone()))
        }
    };
    Some(rule)
}

/// A rule in WebKit's form: one rule, or two that together say it, and the
/// kinds of request it is for. `None` for a rule WebKit's form cannot say,
/// or can say only by refusing more.
fn converted(mut rule: NetworkFilter<'_>) -> Option<(Vec<CbRule>, Kinds)> {
    // What WebKit's form has no word for, and the conversion would drop,
    // leaving a rule for more than was written: a method (`$method=`); and
    // a rule that holds only when a shell says so (`$tag=`), which no shell
    // of this app's does. A host with a `*` in it, which the conversion
    // lets run on into the address's path. And a host with a port, which the
    // blocker holds for no request and a pattern would hold for some.
    let raw = rule.raw_line.as_deref()?;
    let tagged = raw
        .rsplit_once('$')
        .is_some_and(|(_, options)| options.split(',').any(|option| option.starts_with("tag=")));
    let with_a_port = rule
        .hostname
        .as_deref()
        .is_some_and(|host| host.contains(':'));
    if tagged
        || with_a_port
        || rule.mask.intersects(NetworkFilterMask::FROM_ANY_METHODS)
        || rule.mask.contains(NetworkFilterMask::IS_HOSTNAME_REGEX)
    {
        return None;
    }
    // The sites a rule is for (`$domain=`) are read by the conversion from
    // the rule's text, and it stops the thread at a name that is no host's:
    // only a rule whose sites are plainly hosts is handed to it.
    let has_sites = rule.opt_domains.is_some() || rule.opt_not_domains.is_some();
    let options = raw.split_once('$').map_or("", |(_, options)| options);
    if has_sites && !sites_are_hosts(options) {
        return None;
    }
    let shape = Shape::of(&rule);
    // The kinds are named here, and the conversion is asked for a rule of
    // every kind: it then names none, and refuses no rule for its kinds.
    let kinds = Kinds::of(rule.mask)?;
    rule.mask.insert(NetworkFilterMask::FROM_NETWORK_TYPES);

    // (The conversion is the library's, written for lists that are well
    // formed. What a person types need not be: a rule it stops at is left
    // out, as one it cannot say is.)
    let rules = catch_unwind(AssertUnwindSafe(|| CbRuleEquivalent::try_from(rule)))
        .ok()?
        .ok()?;
    let mut mended = Vec::new();
    for rule in rules {
        let sites = [&rule.trigger.if_domain, &rule.trigger.unless_domain];
        if !sites.into_iter().flatten().all(|sites| are_hosts(sites)) {
            return None;
        }
        for pattern in shape.patterns(&rule.trigger.url_filter) {
            if !takes(&pattern) {
                return None;
            }
            let mut rule = rule.clone();
            rule.trigger.url_filter = pattern;
            mended.push(rule);
        }
    }
    (!mended.is_empty()).then_some((mended, kinds))
}

/// What of a rule's pattern the conversion does not carry over: where the
/// lists' `^` stood.
struct Shape {
    /// `||host^`: a host and nothing after it. The conversion's pattern ends
    /// with the host, and would hold for every host that begins like it.
    host_alone: bool,
    /// `||host`: a host that may have more labels after it, as the blocker
    /// reads it, and no more letters. The conversion's pattern is the same.
    host_and_under: bool,
    /// A pattern that ends in `^`, which the conversion drops.
    ends_at_a_separator: bool,
    /// The pattern is for the address's end (`|`).
    to_the_end: bool,
}

impl Shape {
    fn of(rule: &NetworkFilter<'_>) -> Shape {
        let to_the_end = rule.mask.contains(NetworkFilterMask::IS_RIGHT_ANCHOR);
        let host = rule.hostname.is_some();
        match &rule.filter {
            FilterPart::Empty => Shape {
                host_alone: host && to_the_end,
                host_and_under: host && !to_the_end,
                ends_at_a_separator: false,
                to_the_end: false,
            },
            FilterPart::Simple(part) => Shape {
                host_alone: false,
                host_and_under: false,
                ends_at_a_separator: part.ends_with('^'),
                to_the_end,
            },
            FilterPart::AnyOf(_) => Shape {
                host_alone: false,
                host_and_under: false,
                ends_at_a_separator: false,
                to_the_end,
            },
        }
    }

    /// The conversion's pattern, mended: one pattern, or two that together
    /// say what one cannot.
    fn patterns(&self, converted: &str) -> Vec<String> {
        // A `^` inside the pattern comes out as the character itself, which
        // no address has: it is what stands between an address's parts.
        let pattern = converted.replace("\\^", SEPARATOR);
        if self.host_alone {
            return vec![format!("{pattern}{AFTER_A_HOST}")];
        }
        if self.host_and_under {
            return vec![format!("{pattern}{AFTER_A_NAME}")];
        }
        if !self.ends_at_a_separator {
            return vec![pattern];
        }
        // A `^` at the end is what stands between parts, or the address's
        // end: WebKit's patterns have no "or", so each is a rule.
        let before = if self.to_the_end {
            pattern.strip_suffix('$').unwrap_or(&pattern)
        } else {
            &pattern
        };
        let then = if self.to_the_end { "$" } else { "" };
        vec![format!("{before}{SEPARATOR}{then}"), format!("{before}$")]
    }
}

/// Whether a rule's sites, as what follows its first `$` has them, are
/// plainly hosts: `domain=` once, of names that an address can be at. (The
/// conversion looks for the first `domain=` after the first `$`, wherever
/// that is: once is the only way it is the option.)
fn sites_are_hosts(options: &str) -> bool {
    if options.matches("domain=").count() != 1 {
        return false;
    }
    let Some(sites) = options
        .split(',')
        .find_map(|option| option.strip_prefix("domain="))
    else {
        return false;
    };
    sites.split('|').all(|site| {
        let site = site.strip_prefix('~').unwrap_or(site);
        let plain = !site.starts_with('.')
            && !site.ends_with('.')
            && !site.contains("..")
            && site
                .chars()
                .all(|c| c.is_alphanumeric() || matches!(c, '.' | '-' | '_'));
        plain && Address::parse(&format!("https://{site}/")).is_ok_and(|at| at.host().is_some())
    })
}

/// Whether the sites of a rule in WebKit's form are hosts as WebKit takes
/// them: `*` and a host in small ASCII letters, for the host and every host
/// under it.
fn are_hosts(sites: &[String]) -> bool {
    sites.iter().all(|site| {
        site.strip_prefix('*').is_some_and(|host| {
            !host.is_empty()
                && !host.starts_with('.')
                && !host.ends_with('.')
                && !host.contains("..")
                && host.bytes().all(|b| {
                    b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'.' | b'-' | b'_')
                })
        })
    })
}

/// Whether a pattern is one WebKit's rule lists take, by the shapes this
/// file and the conversion make and no others: ASCII that can be printed; a
/// `^` at the beginning and a `$` at the end alone; `.`; a character, or a
/// mark with a `\` before it; a set of characters in `[` `]`; a group in `(`
/// `)`; and `*`, `+` or `?` after any of them. No "or", no counts, no
/// classes by letter.
fn takes(pattern: &str) -> bool {
    let bytes = pattern.as_bytes();
    if bytes.is_empty() || !bytes.iter().all(|b| (0x20..0x7f).contains(b)) {
        return false;
    }
    let mut at = usize::from(bytes.first() == Some(&b'^'));
    let to_the_end = bytes.ends_with(b"$") && !ends_with_escape(bytes);
    let end = bytes.len() - usize::from(to_the_end);
    let mut open = 0_u32;
    // Whether what came just before can be repeated.
    let mut atom = false;
    while at < end {
        let byte = bytes.get(at).copied().unwrap_or_default();
        at += 1;
        match byte {
            b'\\' => {
                // A mark, said as itself. Never a letter or a digit, which
                // after a `\` are classes and references.
                let Some(next) = bytes.get(at).filter(|_| at < end) else {
                    return false;
                };
                if next.is_ascii_alphanumeric() {
                    return false;
                }
                at += 1;
                atom = true;
            }
            b'[' => {
                let Some(length) = set_length(bytes.get(at..end).unwrap_or_default()) else {
                    return false;
                };
                at += length;
                atom = true;
            }
            b'(' => {
                open += 1;
                atom = false;
            }
            b')' => {
                if open == 0 {
                    return false;
                }
                open -= 1;
                atom = true;
            }
            b'*' | b'+' | b'?' => {
                if !atom {
                    return false;
                }
                atom = false;
            }
            b'^' | b'$' | b'|' | b'{' | b'}' | b']' => return false,
            _ => atom = true,
        }
    }
    open == 0
}

/// Whether a pattern's last `$` is a mark said as itself: an odd number of
/// `\` before it.
fn ends_with_escape(bytes: &[u8]) -> bool {
    let before = bytes.len().saturating_sub(1);
    let slashes = bytes
        .get(..before)
        .unwrap_or_default()
        .iter()
        .rev()
        .take_while(|b| **b == b'\\')
        .count();
    slashes % 2 == 1
}

/// How long a set of characters is, after its `[` and with its `]`: an
/// optional `^`, then characters and ranges of them, none of them a mark
/// that means something in a set but `-`.
fn set_length(rest: &[u8]) -> Option<usize> {
    let close = rest.iter().position(|b| *b == b']')?;
    let inside = rest.get(..close)?;
    let inside = inside.strip_prefix(b"^").unwrap_or(inside);
    let plain = !inside.is_empty() && !inside.iter().any(|b| matches!(b, b'[' | b'\\' | b'^'));
    plain.then_some(close + 1)
}

/// A list's name, made from its text: `guard-` and the text's FNV-1a hash of
/// 128 bits, in hexadecimal. Not a secret and not a proof: a name under
/// which the same list is found again, and another list is not.
fn name_of(rules: &str) -> String {
    const BASIS: u128 = 0x6c62_272e_07bb_0142_62b8_2175_6295_c58d;
    const PRIME: u128 = 0x0000_0000_0100_0000_0000_0000_0000_013b;
    let hash = rules.bytes().fold(BASIS, |hash, byte| {
        (hash ^ u128::from(byte)).wrapping_mul(PRIME)
    });
    format!("guard-{hash:032x}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_is_the_hash_everybody_computes() {
        // FNV-1a of 128 bits, by its published values.
        assert_eq!(name_of(""), "guard-6c62272e07bb014262b821756295c58d");
        assert_eq!(name_of("a"), "guard-d228cb696f1a8caf78912b704e4a8964");
        assert_eq!(name_of("foobar"), "guard-343e1662793c64bf6f0d3597ba446f18");
        // As long whatever the hash: one that begins with a nought.
        assert_eq!(name_of("aa"), "guard-08809544baab1be95aa0733055b69927");
    }

    #[test]
    fn only_patterns_of_the_shapes_made_here_pass_the_gate() {
        for pattern in [
            ".*",
            "a",
            "^https?://",
            "^wss?://.*x",
            "^[^:]+:(//)?([^/]+\\.)?t\\.co[:/]",
            "^[^:]+:(//)?([^/]+\\.)?t\\.co[.:/]",
            "/ads[^a-zA-Z0-9_.%-]",
            "/ads$",
            "^https://exact\\.example\\.com/$",
            "example\\.com/ad\\?x=1&y=2",
            "/a\\+b\\(c\\)\\[d\\]\\{e\\}\\.f",
            "a\\$",
            "a\\\\$",
            "127\\.0\\.0\\.1 ads\\.example\\.com",
            "(a(b)+)?c",
        ] {
            assert!(takes(pattern), "{pattern}");
        }
        for pattern in [
            "", // "Or", counts, and marks that are not said as themselves.
            "a|b", "a{2}", "a}", "a]", "a[",
            // Sets of nothing, and sets with what means something in one.
            "[]", "[^]", "[a\\]]", "[[a]", "[a^b]",
            // A beginning or an end that is not at the beginning or the end.
            "a^b", "a$b", "^^a", "a$$", // Something repeated that is nothing.
            "*a", "a**", "+", "?", "(*)", "^*", // Groups that do not close.
            "(a", "a)",
            // Classes by letter, references, and a `\` with nothing after it.
            "\\d", "\\w+", "\\1", "a\\", "a\\\\\\",
            // What is not ASCII that can be printed.
            "bücher", "a\u{7f}", "a\tb", "a\nb",
        ] {
            assert!(!takes(pattern), "{pattern:?}");
        }
    }

    #[test]
    fn sites_in_webkits_form_are_hosts_in_small_ascii_letters() {
        let hosts =
            |sites: &[&str]| are_hosts(&sites.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>());
        assert!(hosts(&[]));
        assert!(hosts(&[
            "*example.com",
            "*xn--bcher-kva.de",
            "*a-b.example.co.uk"
        ]));
        assert!(hosts(&["*localhost", "*127.0.0.1", "*a_b.example.com"]));
        for site in [
            "*",
            "",
            "example.com",
            "*Example.com",
            "*bücher.de",
            "*.example.com",
            "*example.com.",
            "*a..b",
            "*a b.com",
            "*a/b",
            "*a:8080",
            "**example.com",
        ] {
            assert!(!hosts(&[site]), "{site:?}");
            assert!(!hosts(&["*example.com", site]), "{site:?}");
        }
    }

    #[test]
    fn a_rules_sites_are_read_only_from_options_that_are_plain() {
        for options in [
            "domain=example.com",
            "domain=a.example.com|b.example.org",
            "domain=~a.example.com|~b.example.org",
            "script,domain=example.com,third-party",
            "domain=bücher.de",
            "domain=BÜCHER.de|Shop.Example.ORG",
            "domain=localhost|127.0.0.1",
        ] {
            assert!(sites_are_hosts(options), "{options}");
        }
        for options in [
            "",
            "script",
            "domain=",
            "domain=|",
            "domain=example.com|",
            "domain=~",
            "domain=example.com,domain=example.org",
            "b?domain=evil.example.com,x$domain=good.example.com",
            "domain=example.com$x",
            "domain=a b.com",
            "domain=a/b.com",
            "domain=a:8080",
            "domain=/re/",
            "domain=\u{fffd}.com",
            "domain=a\u{200d}b.com",
            "domain=ok.example.com|\u{fffd}.com",
            "domain=a..b",
            "domain=.",
            // Letters that are a name's and make no host: two directions in one label.
            "domain=a\u{5d0}1.com",
            "xdomain=example.com",
            "from=example.com",
        ] {
            assert!(!sites_are_hosts(options), "{options:?}");
        }
    }
}
