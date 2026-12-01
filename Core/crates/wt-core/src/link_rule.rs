//! Link rules (087): what a rule looks for in an address that comes from
//! another app, and whether an address is one it means.
//!
//! A rule's text is a person's, as a typed name is: it is never loaded,
//! searched for or mended, and it is said in no log.

use crate::Address;

/// How a rule looks at an address.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LinkRuleHow {
    /// The address has the text somewhere in it.
    Contains,
    /// The address is the text.
    Is,
}

/// The longest a rule's text may be, in characters.
pub const LONGEST_LINK_RULE: usize = 2_048;

/// The most rules there may be (087 D7): every one is tried for every link.
pub const MOST_LINK_RULES: usize = 200;

/// What a rule looks for, as it is kept: one line, with no space round it.
///
/// # Errors
/// The code it is refused with: `link_rule.pattern_empty` for nothing to
/// look for, `link_rule.pattern_long` for more than a rule's text may be.
pub fn link_rule_pattern(typed: &str) -> Result<String, &'static str> {
    let tidy = typed
        .split(|c: char| c.is_whitespace() || c.is_control())
        .filter(|word| !word.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    if tidy.is_empty() {
        return Err("link_rule.pattern_empty");
    }
    if tidy.chars().count() > LONGEST_LINK_RULE {
        return Err("link_rule.pattern_long");
    }
    Ok(tidy)
}

/// Whether a rule means an address (087 §3.3). Neither's capitals count.
///
/// "Contains": the address, as the core writes it, has the text in it.
/// "Is": the two are one address once each is written without its scheme,
/// without `www.` before its host and without a `/` at its end.
#[must_use]
pub fn link_rule_matches(how: LinkRuleHow, pattern: &str, address: &Address) -> bool {
    match how {
        LinkRuleHow::Contains => address
            .as_str()
            .to_lowercase()
            .contains(&pattern.to_lowercase()),
        LinkRuleHow::Is => {
            written(pattern).is_some_and(|rule| bare(address.as_str()) == bare(rule.as_str()))
        }
    }
}

/// A rule's text as the core writes an address: so that a host in another
/// alphabet, or a path with a space in it, is compared as the address that
/// comes is written. Text that is no address of the web is no address
/// that could come.
fn written(pattern: &str) -> Option<Address> {
    if pattern.contains("://") {
        Address::web(pattern)
    } else {
        Address::web(&format!("https://{pattern}"))
    }
}

/// An address without what "is" does not mind: its capitals, its scheme,
/// `www.` before its host, and a `/` at its end.
fn bare(text: &str) -> String {
    let lower = text.to_lowercase();
    let rest = lower
        .strip_prefix("https://")
        .or_else(|| lower.strip_prefix("http://"))
        .unwrap_or(&lower);
    let rest = rest.strip_prefix("www.").unwrap_or(rest);
    rest.strip_suffix('/').unwrap_or(rest).to_owned()
}

#[cfg(test)]
#[allow(clippy::unwrap_used, reason = "a test fails the way its assertions do")]
mod tests {
    use super::*;

    fn address(text: &str) -> Address {
        Address::web(text).unwrap()
    }

    fn contains(pattern: &str, text: &str) -> bool {
        link_rule_matches(LinkRuleHow::Contains, pattern, &address(text))
    }

    fn is(pattern: &str, text: &str) -> bool {
        link_rule_matches(LinkRuleHow::Is, pattern, &address(text))
    }

    #[test]
    fn a_rules_text_is_one_line_with_something_in_it_and_no_longer_than_it_may_be() {
        assert_eq!(
            link_rule_pattern("tracker.example.com"),
            Ok("tracker.example.com".to_owned())
        );
        assert_eq!(link_rule_pattern("  meet \n"), Ok("meet".to_owned()));
        assert_eq!(link_rule_pattern("a\tb\u{0}c  d"), Ok("a b c d".to_owned()));
        assert_eq!(link_rule_pattern(""), Err("link_rule.pattern_empty"));
        assert_eq!(link_rule_pattern(" \n\t "), Err("link_rule.pattern_empty"));
        // As long as may be, in characters and not in bytes; and one more.
        let longest = "\u{e9}".repeat(LONGEST_LINK_RULE);
        assert_eq!(link_rule_pattern(&longest), Ok(longest.clone()));
        assert_eq!(
            link_rule_pattern(&format!("{longest}a")),
            Err("link_rule.pattern_long")
        );
    }

    #[test]
    fn contains_finds_the_text_anywhere_in_the_address_whatever_its_capitals() {
        let board = "https://tracker.example.com/Board/7?view=Mine#top";
        for pattern in [
            "tracker.example.com",
            "TRACKER.example",
            "/board/7",
            "view=mine",
            "https://tracker",
            "#top",
            "e",
        ] {
            assert!(contains(pattern, board), "{pattern}");
        }
        for pattern in [
            "tracker.example.org",
            "board/8",
            "http://tracker",
            "tracker example",
        ] {
            assert!(!contains(pattern, board), "{pattern}");
        }
        // The address is looked at as the core writes it: a host has no
        // capitals there, and a bare host has its `/`.
        assert!(contains("example.com/", "https://EXAMPLE.com"));
    }

    #[test]
    fn is_means_the_same_address_whatever_its_scheme_its_www_its_last_slash_and_its_capitals() {
        for text in [
            "https://example.com/board",
            "https://example.com/board/",
            "http://www.example.com/board",
            "https://WWW.Example.com/Board",
        ] {
            for pattern in [
                "example.com/board",
                "Example.com/board/",
                "https://example.com/board",
                "http://www.example.com/board/",
                "www.example.com/BOARD",
            ] {
                assert!(is(pattern, text), "{pattern} is {text}");
            }
        }
        // A bare host, with and without its `/`.
        assert!(is("example.com", "https://example.com/"));
        assert!(is("https://example.com/", "http://www.example.com"));
        // Not a part of it, not more than it, and not another host.
        for pattern in [
            "example.com",
            "example.com/boar",
            "example.com/board/7",
            "example.com/board?x=1",
            "board",
            "example.org/board",
            "sub.example.com/board",
        ] {
            assert!(!is(pattern, "https://example.com/board"), "{pattern}");
        }
        // What follows a `?` is part of the address.
        assert!(is(
            "example.com/find?q=Tea",
            "https://example.com/find?q=tea"
        ));
        assert!(!is("example.com/find", "https://example.com/find?q=tea"));
        // Only `www.` at the host's start is not minded.
        assert!(!is("example.com/www.", "https://example.com/"));
        assert!(!is("example.com", "https://wwwexample.com/"));
    }

    #[test]
    fn is_compares_a_rules_text_as_the_core_would_write_it_were_it_an_address() {
        // A host in another alphabet, as a person types it, and as it comes;
        // with a scheme typed before it, too.
        assert!(is(
            "b\u{fc}cher.example/regal",
            "https://xn--bcher-kva.example/regal"
        ));
        assert!(is(
            "https://b\u{fc}cher.example/regal",
            "http://xn--bcher-kva.example/regal"
        ));
        // A path with a space in it.
        assert!(is("example.com/a b", "https://example.com/a%20b"));
        // Text that is no address is compared as it is, and is none.
        assert!(!is("not an address at all", "https://example.com/"));
        assert!(!is("ftp://example.com/", "https://example.com/"));
    }
}
