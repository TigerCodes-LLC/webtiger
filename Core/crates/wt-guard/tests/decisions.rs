//! Guard's decisions (064), a rule at a time: what the corpus does not say.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test's helpers fail the test the way its assertions do"
)]

use wt_guard::{Guard, Kind, Verdict};

const PAGE: &str = "https://news.example.com/story";

#[test]
fn a_kind_is_the_c_headers_by_its_number_and_other_when_it_is_not_known() {
    let kinds = [
        (0, Kind::Other),
        (1, Kind::Document),
        (2, Kind::Subdocument),
        (3, Kind::Script),
        (4, Kind::Stylesheet),
        (5, Kind::Image),
        (6, Kind::Font),
        (7, Kind::Media),
        (8, Kind::Xhr),
        (9, Kind::Websocket),
        (10, Kind::Ping),
        (11, Kind::Other),
        (u32::MAX, Kind::Other),
    ];
    for (code, kind) in kinds {
        assert_eq!(Kind::from_code(code), kind, "{code}");
    }
}

#[test]
fn each_kind_is_asked_by_its_name_in_the_rules() {
    // A rule for each kind alone: only a request of that kind is blocked by it.
    let named = [
        ("script", Kind::Script),
        ("stylesheet", Kind::Stylesheet),
        ("image", Kind::Image),
        ("font", Kind::Font),
        ("media", Kind::Media),
        ("xmlhttprequest", Kind::Xhr),
        ("websocket", Kind::Websocket),
        ("ping", Kind::Ping),
        ("subdocument", Kind::Subdocument),
        ("other", Kind::Other),
    ];
    for (name, kind) in named {
        let guard = Guard::with_rules([format!("||things.example.net^${name}").as_str()]);
        for (_, asked) in named {
            let expected = if asked == kind {
                Verdict::Block
            } else {
                Verdict::Allow
            };
            assert_eq!(
                guard.decide("https://things.example.net/thing", PAGE, asked),
                expected,
                "a rule for {name}, a request for {asked:?}"
            );
        }
    }
}

#[test]
fn the_rules_of_several_lists_are_one_blocker() {
    let guard = Guard::with_rules([
        "||one.example.net^",
        "||two.example.net^\n@@||one.example.net/ok.js",
    ]);
    assert_eq!(
        guard.decide("https://one.example.net/a.js", PAGE, Kind::Script),
        Verdict::Block
    );
    assert_eq!(
        guard.decide("https://two.example.net/a.js", PAGE, Kind::Script),
        Verdict::Block
    );
    // An exception of one list undoes a rule of another.
    assert_eq!(
        guard.decide("https://one.example.net/ok.js", PAGE, Kind::Script),
        Verdict::Allow
    );
    assert_eq!(
        guard.decide("https://three.example.net/a.js", PAGE, Kind::Script),
        Verdict::Allow
    );
}

#[test]
fn the_first_party_is_the_site_and_not_the_host() {
    let guard = Guard::with_rules([
        "||cdn.example.co.uk^$third-party",
        "||own.example.co.uk^$~third-party",
    ]);
    // Two hosts of one site (what somebody registered under co.uk) are the first party.
    assert_eq!(
        guard.decide(
            "https://cdn.example.co.uk/a.js",
            "https://www.example.co.uk/",
            Kind::Script
        ),
        Verdict::Allow
    );
    // Another registration under the same public suffix is a third party.
    assert_eq!(
        guard.decide(
            "https://cdn.example.co.uk/a.js",
            "https://other.co.uk/",
            Kind::Script
        ),
        Verdict::Block
    );
    // And a rule for the first party alone.
    assert_eq!(
        guard.decide(
            "https://own.example.co.uk/a.js",
            "https://shop.example.co.uk/",
            Kind::Script
        ),
        Verdict::Block
    );
    assert_eq!(
        guard.decide(
            "https://own.example.co.uk/a.js",
            "https://other.co.uk/",
            Kind::Script
        ),
        Verdict::Allow
    );
}

#[test]
fn an_address_is_matched_as_it_is_normalised_whatever_its_case() {
    let guard = Guard::with_rules(["||ads.example.net^"]);
    assert_eq!(
        guard.decide("HTTPS://ADS.Example.NET/Show.js", PAGE, Kind::Script),
        Verdict::Block
    );
    assert_eq!(
        guard.decide("https://ads.example.net:8443/show.js", PAGE, Kind::Script),
        Verdict::Block
    );
}

#[test]
fn rules_that_hide_or_mend_a_pages_content_block_nothing() {
    // A list of nothing but such rules: no request is refused for them.
    let guard = Guard::with_rules([
        "example.com##.ad-banner\n##.sponsored\nexample.com#@#.ok\nexample.com##+js(nowebrtc)",
    ]);
    assert_eq!(
        guard.decide("https://example.com/ad-banner.js", PAGE, Kind::Script),
        Verdict::Allow
    );
}

#[test]
fn a_rule_that_asks_for_a_stand_in_blocks_and_one_that_mends_an_address_does_not() {
    // No stand-ins are loaded yet (064 §2): a rule that asks for one is a rule that blocks.
    let guard = Guard::with_rules([
        "||stand.example.net/lib.js$script,redirect=noopjs",
        "||mend.example.net^$removeparam=utm_source",
    ]);
    assert_eq!(
        guard.decide("https://stand.example.net/lib.js", PAGE, Kind::Script),
        Verdict::Block
    );
    // A rule that takes a part out of an address refuses nothing, and nothing is taken out here.
    assert_eq!(
        guard.decide(
            "https://mend.example.net/page?utm_source=x",
            PAGE,
            Kind::Xhr
        ),
        Verdict::Allow
    );
}

#[test]
fn a_kind_the_engine_could_not_name_is_guessed_from_how_the_address_ends() {
    // A rule for each kind alone, at one host; a request of no named kind is blocked by
    // the rule for the kind its address ends as, and by no other.
    let endings = [
        ("js", "script"),
        ("mjs", "script"),
        ("css", "stylesheet"),
        ("png", "image"),
        ("jpg", "image"),
        ("jpeg", "image"),
        ("gif", "image"),
        ("webp", "image"),
        ("avif", "image"),
        ("svg", "image"),
        ("ico", "image"),
        ("bmp", "image"),
        ("woff2", "font"),
        ("woff", "font"),
        ("ttf", "font"),
        ("otf", "font"),
        ("eot", "font"),
        ("mp4", "media"),
        ("m4v", "media"),
        ("webm", "media"),
        ("mp3", "media"),
        ("m4a", "media"),
        ("ogg", "media"),
        ("wav", "media"),
    ];
    for named in ["script", "stylesheet", "image", "font", "media", "other"] {
        let guard = Guard::with_rules([format!("||things.example.net^${named}").as_str()]);
        for (ending, kind) in endings {
            let url = format!("https://things.example.net/a/thing.{ending}?x=1.txt#y.html");
            let expected = if kind == named {
                Verdict::Block
            } else {
                Verdict::Allow
            };
            assert_eq!(
                guard.decide(&url, PAGE, Kind::Other),
                expected,
                "a rule for {named}, an address that ends .{ending}"
            );
        }
        // An ending that names no kind, no ending, and a dot elsewhere in the address: a
        // kind that cannot be named, which only the rule for such matches.
        for url in [
            "https://things.example.net/a/thing.json",
            "https://things.example.net/a/thing",
            "https://things.example.net/a.js/thing",
            "https://things.example.net/",
            "https://things.example.net/thing.",
        ] {
            let expected = if named == "other" {
                Verdict::Block
            } else {
                Verdict::Allow
            };
            assert_eq!(
                guard.decide(url, PAGE, Kind::Other),
                expected,
                "a rule for {named}, {url}"
            );
        }
    }
}

#[test]
fn a_kind_the_engine_named_is_never_guessed_at() {
    let guard = Guard::with_rules(["||things.example.net^$script"]);
    // The engine says a picture: an address that ends as a script's does not make it one.
    for named in [
        Kind::Image,
        Kind::Xhr,
        Kind::Font,
        Kind::Media,
        Kind::Stylesheet,
        Kind::Subdocument,
        Kind::Ping,
        Kind::Websocket,
    ] {
        assert_eq!(
            guard.decide("https://things.example.net/lib.js", PAGE, named),
            Verdict::Allow,
            "{named:?}"
        );
    }
    assert_eq!(
        guard.decide("https://things.example.net/lib.js", PAGE, Kind::Script),
        Verdict::Block
    );
    // And a script whose address ends as a picture's is a script.
    assert_eq!(
        guard.decide("https://things.example.net/lib.png", PAGE, Kind::Script),
        Verdict::Block
    );
}

#[test]
fn a_rule_that_names_where_a_request_goes_holds_for_those_sites() {
    // Such a rule is weighed, as it is read, by whether what it names is
    // somebody's site: the blocker is told whose answer that is (wt-core's)
    // before it reads anything. Untold, it stopped the thread that read.
    let asked = |rules: &str, url: &str| Guard::with_rules([rules]).decide(url, PAGE, Kind::Script);
    let to_two = "*$script,to=tracker.example.net|other.example.org";
    for (url, expected) in [
        ("https://tracker.example.net/a.js", Verdict::Block),
        ("https://cdn.tracker.example.net/a.js", Verdict::Block),
        ("https://cdn.other.example.org/a.js", Verdict::Block),
        ("https://elsewhere.example.net/a.js", Verdict::Allow),
        (
            "https://tracker.example.net.example.com/a.js",
            Verdict::Allow,
        ),
    ] {
        assert_eq!(asked(to_two, url), expected, "{url}");
    }
    // Everywhere but one site.
    let not_to = "/ads/*$to=~tracker.example.net";
    assert_eq!(
        asked(not_to, "https://tracker.example.net/ads/a.js"),
        Verdict::Allow
    );
    assert_eq!(
        asked(not_to, "https://other.example.net/ads/a.js"),
        Verdict::Block
    );
    // A suffix everybody's site is under, one of two labels, a name of one
    // label and an IP address: each is read, and holds where it says.
    for (rules, url, elsewhere) in [
        (
            "/ads/*$to=com",
            "https://x.example.com/ads/a.js",
            "https://x.example.org/ads/a.js",
        ),
        (
            "/ads/*$to=co.uk",
            "https://x.example.co.uk/ads/a.js",
            "https://x.example.com/ads/a.js",
        ),
        (
            "/ads/*$to=localhost",
            "http://localhost/ads/a.js",
            "http://127.0.0.1/ads/a.js",
        ),
        (
            "/ads/*$to=127.0.0.1",
            "http://127.0.0.1/ads/a.js",
            "http://localhost/ads/a.js",
        ),
    ] {
        assert_eq!(asked(rules, url), Verdict::Block, "{rules} {url}");
        assert_eq!(
            asked(rules, elsewhere),
            Verdict::Allow,
            "{rules} {elsewhere}"
        );
    }
}

#[test]
fn rules_that_name_odd_sites_are_read_and_the_rules_beside_them_hold() {
    // What a person may type where a site's name goes: none of it stops the
    // thread, and a rule beside it holds all the same.
    let odd = [
        "*$to=com",
        "*$to=",
        "*$to=|",
        "*$to=~",
        "*$to=.",
        "/ads/*$to=bücher.de",
        "/ads/*$to=\u{fffd}.com",
        "/ads/*$to=[::1]",
        "/ads/*$to=a..b",
        "/ads/*$to=EXAMPLE.COM.",
        "/ads/*$to=x.com|~y.x.com",
        "||p.example.com^$to=x.com",
        "||p.example.com^$domain=\u{fffd}.com",
        "||p.example.com^$domain=a\u{200d}b.com",
        "||p.example.com^$denyallow=x.com",
    ];
    for rule in odd {
        let guard = Guard::with_rules([format!("{rule}\n||things.example.net^").as_str()]);
        assert_eq!(
            guard.decide("https://things.example.net/thing.js", PAGE, Kind::Script),
            Verdict::Block,
            "beside {rule:?}"
        );
        assert_eq!(
            guard.decide("https://quiet.example.org/lib.js", PAGE, Kind::Script),
            Verdict::Allow,
            "beside {rule:?}"
        );
    }
}
