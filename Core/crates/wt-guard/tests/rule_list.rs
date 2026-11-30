//! Guard's rules as WebKit reads them (076): the list the core makes of
//! rules, put to a reading of WebKit's rule lists written for these tests
//! (`support/webkit.rs`), and compared with the blocker's own answers.
//!
//! What WebKit itself does with such a list is not known from any of this:
//! that is the adapter suite's, against the engine.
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

use std::collections::BTreeSet;

use support::{corpus, fixture, fixture_path};
use webkit::List;
use wt_guard::{Guard, Kind, RuleList, Verdict};

const PAGE: &str = "https://news.example.com/story";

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

/// The list of some rules, read; `None` when there is no list.
fn list_of(rules: &str) -> Option<List> {
    let made = RuleList::of_rules([rules]);
    (!made.is_empty()).then(|| List::read(&made.rules))
}

/// Whether the list of some rules refuses a request. No list refuses
/// nothing.
fn refuses(rules: &str, address: &str, page: &str, kind: Kind) -> bool {
    list_of(rules).is_some_and(|list| list.refuses(address, page, in_webkits_words(kind)))
}

/// The patterns of a list, in order.
fn patterns(rules: &str) -> Vec<String> {
    let made = RuleList::of_rules([rules]);
    let list: serde_json::Value = serde_json::from_str(&made.rules).unwrap();
    list.as_array()
        .unwrap()
        .iter()
        .map(|rule| rule["trigger"]["url-filter"].as_str().unwrap().to_owned())
        .collect()
}

#[test]
fn the_corpus_through_the_list_differs_from_the_blocker_only_where_it_is_known_to() {
    let rules = fixture("rules.txt");
    let made = RuleList::of_rules([rules.as_str()]);
    // Twelve rules: eleven are in the list. The one left out is for a
    // page's own document alone, which Guard acts on nowhere (064 D5).
    assert_eq!((made.kept, made.left_out), (11, 1));
    let list = List::read(&made.rules);

    let differs: BTreeSet<(String, String)> = corpus()
        .iter()
        .filter(|asked| {
            let refused = list.refuses(&asked.url, &asked.page, in_webkits_words(asked.kind));
            refused != (asked.answer == Verdict::Block)
        })
        .map(|asked| (format!("{:?}", asked.kind), asked.url.clone()))
        .collect();

    // Three, and each is Android's guess at a kind the engine could not
    // name (065), which WebKit has no need of: it names a request's kind
    // itself, and a request it calls "other" is none of a script or a
    // picture. The blocker refuses these as what their addresses end like;
    // the list allows them.
    let known: BTreeSet<(String, String)> = [
        ("Other", "https://metrics.example.org/collect.js"),
        ("Other", "https://metrics.example.org/Collect.MJS?v=2"),
        ("Other", "https://static.example.com/banners/top.png"),
    ]
    .into_iter()
    .map(|(kind, url)| (kind.to_owned(), url.to_owned()))
    .collect();
    assert_eq!(differs, known);
}

#[test]
fn with_no_rules_there_is_no_list() {
    for rules in [
        "",
        "\n\n",
        "! a comment\n! another",
        // (What hides part of a page is a rule since 080; what does more
        // to a page than that is none yet.)
        "this is not a rule ##\nexample.com##.ad:has-text(Sponsored)",
    ] {
        let made = RuleList::of_rules([rules]);
        assert!(made.is_empty(), "{rules:?}");
        assert_eq!(
            (
                made.rules.as_str(),
                made.name.as_str(),
                made.kept,
                made.left_out
            ),
            ("", "", 0, 0),
            "{rules:?}"
        );
    }
    assert!(RuleList::of_rules([]).is_empty());
    // Rules that are all left out: no list, and they are counted.
    let made = RuleList::of_rules(["||a.example.com^$other\n||b.example.com^$document"]);
    assert!(made.is_empty());
    assert_eq!((made.rules.as_str(), made.name.as_str()), ("", ""));
    assert_eq!((made.kept, made.left_out), (0, 2));
}

#[test]
fn the_rules_of_several_lists_are_one_list() {
    let one = "||ads.example.net^\n||b.example.com^$other";
    let other = "@@||ads.example.net/ok.js\n! a comment\n||c.example.com^";
    let made = RuleList::of_rules([one, other]);
    assert_eq!((made.kept, made.left_out), (3, 1));
    let list = List::read(&made.rules);
    // An exception of one list undoes a rule of the other.
    assert!(list.refuses("https://ads.example.net/a.js", PAGE, "script"));
    assert!(!list.refuses("https://ads.example.net/ok.js", PAGE, "script"));
    assert!(list.refuses("https://c.example.com/a.js", PAGE, "script"));
    // The same as the rules in one text.
    let together = RuleList::of_rules([format!("{one}\n{other}").as_str()]);
    assert_eq!(made, together);
}

#[test]
fn the_rules_are_in_the_order_that_is_their_meaning() {
    // Written with the exception first and the rule nothing undoes in the
    // middle: in the list, the rules that refuse, then the exceptions, then
    // the rules nothing undoes, and last the one for a page's own document.
    let rules = "@@||ads.example.net/ok.js\n\
                 ||beacon.example.net^$important\n\
                 ||ads.example.net^\n\
                 @@||beacon.example.net^\n\
                 ||more.example.net^";
    let list = list_of(rules).unwrap();
    assert_eq!(list.actions(), [true, true, false, false, true, false]);
    let patterns = patterns(rules);
    assert!(patterns[0].contains("ads\\.example\\.net"), "{patterns:?}");
    assert!(patterns[1].contains("more\\.example\\.net"), "{patterns:?}");
    assert!(patterns[2].contains("/ok\\.js"), "{patterns:?}");
    assert!(patterns[3].contains("beacon"), "{patterns:?}");
    assert!(patterns[4].contains("beacon"), "{patterns:?}");
    assert_eq!(patterns[5], ".*");

    // An exception undoes a rule wherever it was written; and not a rule
    // that says nothing undoes it.
    for kind in [Kind::Script, Kind::Image, Kind::Ping] {
        assert!(refuses(rules, "https://ads.example.net/a.js", PAGE, kind));
        assert!(!refuses(rules, "https://ads.example.net/ok.js", PAGE, kind));
        assert!(refuses(rules, "https://beacon.example.net/b", PAGE, kind));
    }
    // A page's own document is refused by nothing: not by a rule for its
    // host, and not by one nothing undoes.
    for address in [
        "https://ads.example.net/",
        "https://beacon.example.net/landing",
        "https://more.example.net/a?b=1",
    ] {
        assert!(!refuses(rules, address, PAGE, Kind::Document), "{address}");
        assert!(
            refuses(rules, address, PAGE, Kind::Subdocument),
            "{address}"
        );
    }
}

#[test]
fn the_same_rules_are_the_same_list_under_the_same_name_every_time() {
    // (A rule for several kinds: the conversion keeps them in no order.)
    let rules =
        "||ads.example.net^$~script\n/banners/*$image,media,font,stylesheet\n||x.example.org^";
    let first = RuleList::of_rules([rules]);
    assert_eq!(first.name.len(), "guard-".len() + 32);
    let hash = first.name.strip_prefix("guard-").expect("guard- first");
    assert!(
        hash.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)),
        "{}",
        first.name
    );
    for _ in 0..50 {
        assert_eq!(RuleList::of_rules([rules]), first);
    }
    // Other rules are another list under another name; and so is the same
    // rules with one more, or with one changed by a letter.
    let mut names = BTreeSet::from([first.name.clone()]);
    for other in [
        "||ads.example.net^",
        "||ads.example.net^$~script",
        "||ads.example.net^$~script\n/banners/*$image,media,font,stylesheet\n||x.example.org^\n||y.example.org^",
        "||ads.example.net^$~script\n/banners/*$image,media,font,stylesheet\n||y.example.org^",
    ] {
        let made = RuleList::of_rules([other]);
        assert_ne!(made.rules, first.rules);
        assert!(names.insert(made.name), "a name twice, for {other}");
    }
    // What makes no difference to the list makes none to the name: a
    // comment, a blank line, a line that is no rule, a rule left out.
    let padded = format!("! mine\n\n{rules}\nthis is not a rule ##");
    let same = RuleList::of_rules([padded.as_str()]);
    assert_eq!((same.rules, same.name), (first.rules, first.name));
}

#[test]
fn a_host_alone_is_that_host_and_those_under_it_and_no_host_that_begins_like_it() {
    let rules = "||t.co^";
    for (address, refused) in [
        ("https://t.co/", true),
        ("https://t.co/x?y=1", true),
        ("http://t.co/x", true),
        ("https://t.co:8443/x", true),
        ("https://cdn.t.co/x", true),
        ("wss://t.co/feed", true),
        // Hosts that begin like it, or end like it, and are others.
        ("https://t.com/x", false),
        ("https://t.co.example.org/x", false),
        ("https://t.company.example.org/x", false),
        ("https://not.example.org/t.co/x", false),
        ("https://xt.co/x", false),
        ("https://example.org/?to=https://t.co/", false),
    ] {
        assert_eq!(
            refuses(rules, address, PAGE, Kind::Script),
            refused,
            "{address}"
        );
        // The blocker says the same of each.
        let verdict = Guard::with_rules([rules]).decide(address, PAGE, Kind::Script);
        assert_eq!(verdict == Verdict::Block, refused, "the blocker, {address}");
    }
    assert_eq!(patterns(rules)[0], "^[^:]+:(//)?([^/]+\\.)?t\\.co[:/]");

    // A host with no `^` after it may have more labels after it, as the
    // blocker reads it, and no more letters.
    let open = "||t.co";
    for (address, refused) in [
        ("https://t.co/x", true),
        ("https://cdn.t.co/x", true),
        ("https://t.co:8443/x", true),
        ("https://t.co.example.org/x", true),
        ("https://t.com/x", false),
        ("https://t.company.example.org/x", false),
        ("https://xt.co/x", false),
    ] {
        assert_eq!(
            refuses(open, address, PAGE, Kind::Script),
            refused,
            "{address}"
        );
        let verdict = Guard::with_rules([open]).decide(address, PAGE, Kind::Script);
        assert_eq!(verdict == Verdict::Block, refused, "the blocker, {address}");
    }
    assert_eq!(patterns(open)[0], "^[^:]+:(//)?([^/]+\\.)?t\\.co[.:/]");
}

#[test]
fn a_separator_is_what_stands_between_an_addresss_parts_or_its_end() {
    // At a pattern's end: a rule for what stands between parts, and one for
    // the address's end, since WebKit's patterns have no "or".
    let ends = "/ads^";
    assert_eq!(patterns(ends).len(), 3, "two rules for it, and the last");
    for (address, refused) in [
        ("https://cdn.example.org/ads/x.js", true),
        ("https://cdn.example.org/ads?x=1", true),
        ("https://cdn.example.org/ads", true),
        ("https://cdn.example.org/adsense.js", false),
        ("https://cdn.example.org/ads.js", false),
        ("https://cdn.example.org/ads-x", false),
        ("https://cdn.example.org/ads_x", false),
        ("https://cdn.example.org/ads%20x", false),
        ("https://cdn.example.org/ad", false),
    ] {
        assert_eq!(
            refuses(ends, address, PAGE, Kind::Script),
            refused,
            "{address}"
        );
        let verdict = Guard::with_rules([ends]).decide(address, PAGE, Kind::Script);
        assert_eq!(verdict == Verdict::Block, refused, "the blocker, {address}");
    }
    // After a host's path.
    let path = "||ads.example.net/path^";
    for (address, refused) in [
        ("https://ads.example.net/path", true),
        ("https://ads.example.net/path/x", true),
        ("https://ads.example.net/path?x", true),
        ("https://ads.example.net/pathology", false),
        ("https://ads.example.net/path.js", false),
        ("https://other.example.net/path/x", false),
    ] {
        assert_eq!(
            refuses(path, address, PAGE, Kind::Script),
            refused,
            "{address}"
        );
        let verdict = Guard::with_rules([path]).decide(address, PAGE, Kind::Script);
        assert_eq!(verdict == Verdict::Block, refused, "the blocker, {address}");
    }
    // Inside a pattern, where more of the address follows.
    let inside = "||example.net^*/track";
    for (address, refused) in [
        ("https://example.net/a/track", true),
        ("https://www.example.net/a/b/track.gif", true),
        ("https://example.net:8443/a/track", true),
        ("https://example.network/a/track", false),
        ("https://example.net.example.org/a/track", false),
    ] {
        assert_eq!(
            refuses(inside, address, PAGE, Kind::Script),
            refused,
            "{address}"
        );
        let verdict = Guard::with_rules([inside]).decide(address, PAGE, Kind::Script);
        assert_eq!(verdict == Verdict::Block, refused, "the blocker, {address}");
    }
}

#[test]
fn a_rule_webkits_form_cannot_say_is_left_out_whole_and_counted() {
    let left_out = [
        // Kinds of request WebKit has no word for: an object, which it has
        // none to load; and what has no kind, which to WebKit is a beacon
        // as well, so that only a rule for both is for all of it.
        "||x.example.com^$object",
        "||x.example.com^$other",
        "||x.example.com^$object,other",
        // A page's own document alone, refused or excepted: the conversion
        // makes of it a rule for every kind.
        "||x.example.com^$document",
        "@@||x.example.com^$document",
        // What the form has no word for, and the conversion would drop: a
        // method; a rule that holds only when a shell says so.
        "||x.example.com^$method=post",
        "||x.example.com^$method=get",
        "||x.example.com^$method=~get",
        "||x.example.com^$tag=mine",
        "||x.example.com^$script,tag=mine",
        // Where a request goes, and the other name for the sites a rule is
        // for.
        "||x.example.com^$to=y.example.com",
        "||x.example.com^$from=y.example.com",
        // A host with a port, which the blocker holds for no request.
        "||x.example.com:8080^",
        "||[::1]^",
        // A host with a `*` in it.
        "||x.*^",
        "||*.example.com^",
        "||x.example.*/ads",
        // A pattern that is a regular expression.
        "/ad[0-9]+x/",
        "/\\/ad[0-9]{2}\\//",
        "/ad|banner/",
        // Sites it is for and sites it is not, at once.
        "||x.example.com^$domain=a.example.com|~b.a.example.com",
        // What changes a request and refuses none.
        "||x.example.com^$redirect=noop.js",
        "||x.example.com^$csp=script-src 'none'",
        "||x.example.com^$removeparam=utm",
        "@@||x.example.com^$generichide",
        // Sites that are no hosts, and options the conversion reads amiss.
        "||x.example.com^$domain=",
        "||x.example.com^$domain=|",
        "||x.example.com^$domain=a.example.com|",
        "||x.example.com^$domain=a.example.com,domain=b.example.com",
        "/a$b?domain=evil.example.com,x$domain=good.example.com",
        // A pattern that is not ASCII, and one with what cannot be printed.
        "/bücher/*$image",
        "/ads\tbanner/*$image",
    ];
    for rule in left_out {
        let alone = RuleList::of_rules([rule]);
        assert_eq!((alone.kept, alone.left_out), (0, 1), "{rule}");
        assert!(alone.is_empty(), "{rule}");
        // Beside another rule: that one is the whole list.
        let beside = RuleList::of_rules([format!("{rule}\n||ads.example.net^").as_str()]);
        assert_eq!((beside.kept, beside.left_out), (1, 1), "{rule}");
        assert_eq!(beside, {
            let mut other = RuleList::of_rules(["||ads.example.net^"]);
            other.left_out = 1;
            other
        });
        // Nothing of it is in the list.
        assert!(!beside.rules.contains("x\\\\.example"), "{rule}");
    }
}

#[test]
fn what_is_no_rule_to_the_blocker_is_none_here_and_is_not_counted() {
    // Lines the blocker does not take as rules for requests: neither in the
    // list nor left out.
    for line in [
        "! a comment",
        "example.com##.ad:has-text(Sponsored)",
        "example.com##+js(nowebrtc)",
        "||x.example.com^$match-case",
        "||x.example.com^$denyallow=y.example.com",
        "||x.example.com^$header=x",
        "||x.example.com^$popup",
        "||x.example.com^$generichide",
        "||x.example.com^$domain=/re/",
        "*",
        "|",
    ] {
        let made = RuleList::of_rules([line]);
        assert_eq!((made.kept, made.left_out), (0, 0), "{line}");
        assert_eq!(
            Guard::with_rules([line]).decide("https://x.example.com/a.js", PAGE, Kind::Script),
            Verdict::Allow,
            "{line}"
        );
    }
}

#[test]
fn a_rule_that_takes_another_away_leaves_neither_in_the_list() {
    let rules = "||ads.example.net^\n||gone.example.net^\n||gone.example.net^$badfilter";
    let made = RuleList::of_rules([rules]);
    assert_eq!((made.kept, made.left_out), (1, 0));
    assert_eq!(made, RuleList::of_rules(["||ads.example.net^"]));
    assert!(!refuses(
        rules,
        "https://gone.example.net/a.js",
        PAGE,
        Kind::Script
    ));
    assert_eq!(
        Guard::with_rules([rules]).decide("https://gone.example.net/a.js", PAGE, Kind::Script),
        Verdict::Allow
    );
    // Alone, both gone, there is no list.
    assert!(RuleList::of_rules(["||gone.example.net^\n||gone.example.net^$badfilter"]).is_empty());
}

#[test]
fn a_rules_kinds_are_said_in_webkits_own_words_for_them() {
    let address = "https://ads.example.net/thing";
    let socket = "wss://ads.example.net/thing";
    let every = [
        Kind::Subdocument,
        Kind::Script,
        Kind::Stylesheet,
        Kind::Image,
        Kind::Font,
        Kind::Media,
        Kind::Xhr,
        Kind::Websocket,
        Kind::Ping,
        Kind::Other,
    ];
    let at = |kind: Kind| {
        if kind == Kind::Websocket {
            socket
        } else {
            address
        }
    };
    // A rule for one kind alone refuses that kind and no other: the lists'
    // name for it, and the request it is.
    for (name, kind) in [
        ("subdocument", Kind::Subdocument),
        ("script", Kind::Script),
        ("stylesheet", Kind::Stylesheet),
        ("image", Kind::Image),
        ("font", Kind::Font),
        ("media", Kind::Media),
        ("xmlhttprequest", Kind::Xhr),
        ("websocket", Kind::Websocket),
        ("ping", Kind::Ping),
    ] {
        let rules = format!("||ads.example.net^${name}");
        for asked in every {
            assert_eq!(
                refuses(&rules, at(asked), PAGE, asked),
                asked == kind,
                "{name}: {asked:?}"
            );
        }
        assert!(!refuses(&rules, address, PAGE, Kind::Document), "{name}");
    }
    // A rule that names none is for every kind; and never for the page's
    // own document.
    for asked in every {
        assert!(
            refuses("||ads.example.net^", at(asked), PAGE, asked),
            "{asked:?}"
        );
    }
    assert!(!refuses(
        "||ads.example.net^",
        address,
        PAGE,
        Kind::Document
    ));
    // All but one.
    for asked in every {
        assert_eq!(
            refuses("||ads.example.net^$~script", at(asked), PAGE, asked),
            asked != Kind::Script,
            "{asked:?}"
        );
    }
    // What has no kind is said only with a ping: to WebKit a beacon has no
    // kind, and to the lists it is a ping.
    let both = "||ads.example.net^$ping,other";
    assert!(refuses(both, address, PAGE, Kind::Ping));
    assert!(refuses(both, address, PAGE, Kind::Other));
    assert!(!refuses(both, address, PAGE, Kind::Script));
    // Each word as WebKit has it.
    let words = |rules: &str| RuleList::of_rules([rules]).rules;
    assert!(words("||a.example.com^$subdocument").contains("[\"child-document\"]"));
    assert!(words("||a.example.com^$xmlhttprequest").contains("[\"fetch\"]"));
    assert!(words("||a.example.com^$stylesheet").contains("[\"style-sheet\"]"));
    assert!(words("||a.example.com^$websocket").contains("[\"websocket\"]"));
    assert!(words("||a.example.com^$ping,other").contains("[\"ping\",\"other\"]"));
    assert!(!words("||a.example.com^").contains("\"resource-type\":[\"c"));
    // And the list's last rule is for a page's own document, and no frame.
    assert!(words("||a.example.com^").ends_with(
        "{\"action\":{\"type\":\"ignore-previous-rules\"},\"trigger\":{\"resource-type\":[\"top-document\"],\"url-filter\":\".*\"}}]"
    ));
}

#[test]
fn a_rule_webkit_can_say_for_some_of_its_kinds_is_kept_for_those() {
    // A script and an object: kept, for the script. Less is refused than
    // the rule says, and nothing it does not say.
    let rules = "||ads.example.net^$script,object";
    let made = RuleList::of_rules([rules]);
    assert_eq!((made.kept, made.left_out), (1, 0));
    assert!(refuses(
        rules,
        "https://ads.example.net/a.js",
        PAGE,
        Kind::Script
    ));
    assert!(!refuses(
        rules,
        "https://ads.example.net/a.png",
        PAGE,
        Kind::Image
    ));
    assert!(!refuses(
        rules,
        "https://ads.example.net/a",
        PAGE,
        Kind::Other
    ));
    // A script and what has no kind: for the script, and no beacon.
    let rules = "||ads.example.net^$script,other";
    assert!(refuses(
        rules,
        "https://ads.example.net/a.js",
        PAGE,
        Kind::Script
    ));
    assert!(!refuses(
        rules,
        "https://ads.example.net/a",
        PAGE,
        Kind::Other
    ));
    assert!(!refuses(
        rules,
        "https://ads.example.net/a",
        PAGE,
        Kind::Ping
    ));
    // A rule for a page's own document and for scripts: for the scripts.
    let rules = "||ads.example.net^$document,script";
    assert!(refuses(
        rules,
        "https://ads.example.net/a.js",
        PAGE,
        Kind::Script
    ));
    assert!(!refuses(
        rules,
        "https://ads.example.net/a.png",
        PAGE,
        Kind::Image
    ));
    assert!(!refuses(
        rules,
        "https://ads.example.net/",
        PAGE,
        Kind::Document
    ));
}

#[test]
fn rules_of_sites_that_are_no_hosts_stop_nothing_and_are_left_out() {
    // The conversion reads a rule's sites from its text and stops the
    // thread at a name that is no host's. Such a rule is not handed to it;
    // the rule beside it is in the list all the same.
    let odd = [
        "||x.example.com^$domain=\u{fffd}.com",
        "||x.example.com^$domain=a\u{200d}b.com",
        "||x.example.com^$domain=a\u{05d0}1.com",
        "||x.example.com^$domain=\u{80}.com",
        "||x.example.com^$domain=ok.example.com|\u{fffd}.com",
        "||x.example.com^$domain=~\u{fffd}.com",
        "||x.example.com^$domain=a..b",
        "||x.example.com^$domain=.",
        "||x.example.com^$domain=a b.com",
        "||x.example.com^$domain=a/b.com",
        "||x.example.com^$script,domain=\u{fffd}.com,third-party",
    ];
    for rule in odd {
        let made = RuleList::of_rules([format!("{rule}\n||ads.example.net^").as_str()]);
        assert_eq!(made.kept, 1, "{rule:?}");
        assert!(made.left_out <= 1, "{rule:?}");
        assert!(!made.rules.contains("x\\\\.example"), "{rule:?}");
        let list = List::read(&made.rules);
        assert!(list.refuses("https://ads.example.net/a.js", PAGE, "script"));
        assert!(!list.refuses("https://x.example.com/a.js", PAGE, "script"));
    }
    // Sites that are hosts, in other letters than ASCII and in capitals,
    // are said in the form an address has them in.
    let rules = "||x.example.com^$domain=BÜCHER.de|Shop.Example.ORG";
    let made = RuleList::of_rules([rules]);
    assert_eq!((made.kept, made.left_out), (1, 0));
    assert!(
        made.rules.contains("\"*xn--bcher-kva.de\""),
        "{}",
        made.rules
    );
    assert!(
        made.rules.contains("\"*shop.example.org\""),
        "{}",
        made.rules
    );
    for (page, refused) in [
        ("https://xn--bcher-kva.de/", true),
        ("https://www.xn--bcher-kva.de/a", true),
        ("https://shop.example.org/", true),
        ("https://example.org/", false),
        (PAGE, false),
    ] {
        assert_eq!(
            refuses(rules, "https://x.example.com/a.js", page, Kind::Script),
            refused,
            "{page}"
        );
    }
}

/// Rules of every shape the list takes, a text to an entry: one rule, or a
/// few that are to be read together.
const SHAPES: [&str; 40] = [
    "||ads.example.net^",
    "||ads.example.net",
    "||ads.example.net/",
    "||ads.example.net/path^",
    "||ads.example.net/path^|",
    "||ads.example.net^$script",
    "||ads.example.net^$third-party",
    "||ads.example.net^$~third-party",
    "||ads.example.net^$image,script",
    "||ads.example.net^$~script",
    "||ads.example.net^$~image,~media,third-party",
    "||ads.example.net^$subdocument",
    "||ads.example.net^$subdocument,script",
    "||ads.example.net^$xmlhttprequest",
    "||ads.example.net^$stylesheet,font,media",
    "||ads.example.net^$domain=news.example.com",
    "||ads.example.net^$domain=~news.example.com",
    "||ads.example.net^$domain=news.example.com|www.example.net,script",
    "||ads.example.net^$important",
    "||ads.example.net^$all",
    "||ads.example.net/a.js|",
    "||ADS.Example.NET^",
    "||xn--bcher-kva.de^",
    "||bücher.de^",
    "||t.co^",
    "||example.net^*/track",
    "/banners/*$image",
    "/banners^",
    "/Path/CASE^",
    "-ad-unit-",
    ".js^",
    "/ads^|",
    "*/pixel.gif|",
    "|https://ads.example.net/|",
    "|http://",
    "|ws://",
    "ads.example.net/x?y=1&z=2",
    "/a+b(c)[d]{e}.f",
    "||ads.example.net^\n@@||ads.example.net/ok.js",
    "||ads.example.net^$important\n@@||ads.example.net^\n||cdn.example.org^$script\n@@||cdn.example.org/lib.js$script",
];

const ADDRESSES: [&str; 38] = [
    "https://ads.example.net/",
    "https://ads.example.net/path",
    "https://ads.example.net/path/x.js",
    "https://ads.example.net/path?x=1",
    "https://ads.example.net/pathology",
    "https://ads.example.net/ok.js",
    "https://sub.ads.example.net/a.js",
    "https://ads.example.net.evil.example.org/a.js",
    "https://ads.example.network/a.js",
    "https://xads.example.net/a.js",
    "http://ads.example.net:8080/a.js",
    "http://ads.example.net:80801/a.js",
    "https://ads.example.net/x?y=1&z=2",
    "https://ADS.example.net/PATH/case",
    "https://other.example.net/banners/a.png",
    "https://other.example.net/banners",
    "https://other.example.net/bannersx",
    "https://other.example.net/a-ad-unit-3.js",
    "https://other.example.net/a+b(c)[d]{e}.f",
    "https://www.example.net/a/track",
    "https://www.example.network/a/track",
    "https://t.co/x",
    "https://t.com/x",
    "https://t.co.example.org/x",
    "https://cdn.example.org/pixel.gif",
    "https://cdn.example.org/pixel.gif?x",
    "https://cdn.example.org/lib.js",
    "https://cdn.example.org/lib.json",
    "https://cdn.example.org/lib.js?v=1",
    "https://cdn.example.org/ads",
    "https://cdn.example.org/ads/",
    "https://cdn.example.org/ads?x",
    "https://cdn.example.org/path/case?",
    "http://plain.example.org/",
    "wss://ads.example.net/feed",
    "ws://plain.example.org/feed",
    "https://xn--bcher-kva.de/a.js",
    "https://example.org/?next=https://ads.example.net/",
];

/// Pages that ask: of another site, of the same site as the host the rules
/// name by another host, of that host, and nobody's.
const PAGES: [&str; 4] = [
    PAGE,
    "https://www.example.net/page",
    "https://ads.example.net/home",
    "about:blank",
];

/// The kinds the blocker is asked about by name. (Not a page's own
/// document, which Guard never refuses; and not a kind the engine could not
/// name, which is guessed at, for Android.)
const ASKED: [Kind; 9] = [
    Kind::Subdocument,
    Kind::Script,
    Kind::Stylesheet,
    Kind::Image,
    Kind::Font,
    Kind::Media,
    Kind::Xhr,
    Kind::Websocket,
    Kind::Ping,
];

#[test]
fn the_list_refuses_nothing_the_blocker_allows() {
    let mut put = 0_u32;
    let mut refused_by_both = 0_u32;
    // What the list refuses and the blocker allows, and the other way.
    let mut more = BTreeSet::new();
    let mut less = BTreeSet::new();
    for rules in SHAPES {
        let Some(list) = list_of(rules) else {
            panic!("no list of {rules}");
        };
        let guard = Guard::with_rules([rules]);
        for address in ADDRESSES {
            for page in PAGES {
                for kind in ASKED {
                    // A web socket's address is asked for by a web socket,
                    // and no other address is.
                    if address.starts_with("ws") != (kind == Kind::Websocket) {
                        continue;
                    }
                    let listed = list.refuses(address, page, in_webkits_words(kind));
                    let blocked = guard.decide(address, page, kind) == Verdict::Block;
                    put += 1;
                    refused_by_both += u32::from(listed && blocked);
                    if listed && !blocked {
                        more.insert((rules, kind_name(kind)));
                    }
                    if blocked && !listed {
                        less.insert((rules, kind_name(kind), page == PAGES[0] || page == PAGES[3]));
                    }
                }
            }
        }
        // A page's own document, at every address: never refused.
        for address in ADDRESSES {
            assert!(
                !list.refuses(address, PAGE, "top-document"),
                "{rules}: {address}"
            );
        }
    }
    assert!(put > 40_000, "{put}");
    assert!(refused_by_both > 2_000, "{refused_by_both}");

    // More than the blocker: nothing.
    assert_eq!(more, BTreeSet::new());

    // Less than the blocker, each for a reason that is known:
    for (rules, kind, of_another_site) in less {
        let reason = match kind {
            // A web socket in the clear under a rule for addresses in the
            // clear: the blocker reads `ws:` as `http:`, and the list reads
            // an address as it is written.
            "Websocket" => rules == "|http://",
            _ => false,
        };
        assert!(
            reason,
            "the list allows {kind} under {rules} (another site's: {of_another_site})"
        );
    }
}

fn kind_name(kind: Kind) -> &'static str {
    match kind {
        Kind::Other => "Other",
        Kind::Document => "Document",
        Kind::Subdocument => "Subdocument",
        Kind::Script => "Script",
        Kind::Stylesheet => "Stylesheet",
        Kind::Image => "Image",
        Kind::Font => "Font",
        Kind::Media => "Media",
        Kind::Xhr => "Xhr",
        Kind::Websocket => "Websocket",
        Kind::Ping => "Ping",
    }
}

#[test]
fn every_rule_of_every_shape_is_kept_and_its_list_is_one_webkit_takes() {
    for rules in SHAPES {
        let made = RuleList::of_rules([rules]);
        let written = rules.lines().count();
        assert_eq!((made.kept as usize, made.left_out), (written, 0), "{rules}");
        // Read without complaint: every key, kind, site and pattern is one
        // the reading knows (it fails the test at anything else).
        let list = List::read(&made.rules);
        // As many rules as WebKit will count: one or two for each written,
        // or four where a rule is for frames and other things and ends at
        // a separator; and the last.
        assert!(
            list.len() > written && list.len() <= written * 4 + 1,
            "{rules}: {}",
            list.len()
        );
        // The last is the one for a page's own document, and undoes.
        assert_eq!(list.actions().last(), Some(&false), "{rules}");
        assert_eq!(patterns(rules).last().map(String::as_str), Some(".*"));
    }
}

/// The lists the adapter's suite hands to WebKit itself (076 §5.2), which
/// cannot ask the core for one yet: made here, kept in `Fixtures/guard`, and
/// held to be what the core makes now. `WEBTIGER_RECORD_FIXTURES=1` writes
/// them.
#[test]
fn the_lists_kept_for_webkit_to_compile_are_the_lists_the_core_makes() {
    let kept = [
        // The corpus's rules.
        ("rules.list.json", fixture("rules.txt")),
        // Rules of every shape.
        ("shapes.list.json", SHAPES.join("\n")),
    ];
    for (name, rules) in kept {
        let made = RuleList::of_rules([rules.as_str()]);
        assert!(!made.is_empty(), "{name}");
        let path = fixture_path(name);
        if std::env::var_os("WEBTIGER_RECORD_FIXTURES").is_some() {
            std::fs::write(&path, format!("{}\n", made.rules)).unwrap();
        }
        let kept = std::fs::read_to_string(&path).unwrap_or_default();
        assert!(
            kept.trim_end() == made.rules,
            "{name} is not what the core makes now: \
             WEBTIGER_RECORD_FIXTURES=1 cargo test -p wt-guard --test rule_list"
        );
    }
}
