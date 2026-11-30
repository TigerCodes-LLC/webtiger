//! Guard (000 §5.8, 064): whether a page may fetch a thing.
//!
//! Rules go in as text, in the syntax the public lists are written in; a
//! decision comes out for one request: its address, the address of the page
//! that asks, and what it is for. Inside is Brave's `adblock-rust`; nothing
//! of it is in what this crate offers, so that the rest of the core does not
//! know what the blocker is.
//!
//! **It fails open.** A request that cannot be made sense of is allowed: a
//! blocker that fails must not break the page.
//!
//! **One blocker is shared by every thread that asks.** It is made from its
//! rules and never changed: rules that change are a new one. Its decisions
//! are made one at a time, behind a lock of the blocker's own that is held
//! for the half microsecond one takes (064 §5.1).

mod count;
mod hiding;
mod rule_list;
mod sites;

pub use count::RuleCount;
pub use rule_list::{MOST_BYTES_A_PART, MOST_RULES_A_PART, RuleList, RuleLists};

use adblock::lists::{ParseOptions, ParsedLine, RuleTypes, parse_filter};
use adblock::request::Request;
use adblock::{Engine, FilterSet};
use wt_core::Address;

/// What a request is for, as far as an engine says: the kinds the C header
/// has (`WT_RESOURCE_*`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Other,
    /// The top frame's own document.
    Document,
    /// A frame's document.
    Subdocument,
    Script,
    Stylesheet,
    Image,
    Font,
    Media,
    Xhr,
    Websocket,
    Ping,
}

impl Kind {
    /// The kind by its number in the C header. A number this core has not
    /// heard of is `Other`.
    #[must_use]
    pub fn from_code(code: u32) -> Kind {
        match code {
            1 => Kind::Document,
            2 => Kind::Subdocument,
            3 => Kind::Script,
            4 => Kind::Stylesheet,
            5 => Kind::Image,
            6 => Kind::Font,
            7 => Kind::Media,
            8 => Kind::Xhr,
            9 => Kind::Websocket,
            10 => Kind::Ping,
            _ => Kind::Other,
        }
    }

    /// The kind's name in the lists' rules.
    fn in_rules(self) -> &'static str {
        match self {
            Kind::Other => "other",
            Kind::Document => "document",
            Kind::Subdocument => "subdocument",
            Kind::Script => "script",
            Kind::Stylesheet => "stylesheet",
            Kind::Image => "image",
            Kind::Font => "font",
            Kind::Media => "media",
            Kind::Xhr => "xmlhttprequest",
            Kind::Websocket => "websocket",
            Kind::Ping => "ping",
        }
    }

    /// What a request is most likely for, by how its address's path ends:
    /// for an engine that could not say (065). The endings everybody uses
    /// for a script, a stylesheet, a picture, a font, a film or a sound,
    /// whatever their case; `Other` for anything else, and for a path with
    /// no ending. A guess: an address that ends like a picture and is
    /// fetched as a script is taken for a picture.
    fn guessed_from(path: &str) -> Kind {
        // (What follows the path's last dot: with a `/` in it, it is no ending.)
        let Some((_, ending)) = path.rsplit_once('.') else {
            return Kind::Other;
        };
        match ending.to_ascii_lowercase().as_str() {
            "js" | "mjs" => Kind::Script,
            "css" => Kind::Stylesheet,
            "png" | "jpg" | "jpeg" | "gif" | "webp" | "avif" | "svg" | "ico" | "bmp" => Kind::Image,
            "woff2" | "woff" | "ttf" | "otf" | "eot" => Kind::Font,
            "mp4" | "m4v" | "webm" | "mp3" | "m4a" | "ogg" | "wav" => Kind::Media,
            _ => Kind::Other,
        }
    }
}

/// Guard's answer for one request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    /// The request is made.
    Allow,
    /// The request is not made, and the page goes on without it.
    Block,
}

/// The blocker, made from rules. With no rules it allows everything, and
/// hides nothing.
pub struct Guard {
    /// `None` with no rules: nothing is looked up, and nothing parsed.
    blocker: Option<Engine>,
    /// What the rules hide in a page (080).
    hiding: hiding::Hiding,
}

impl Default for Guard {
    fn default() -> Guard {
        Guard::with_rules([])
    }
}

impl Guard {
    /// A blocker of a person's own rules (or a suite's): each a whole text,
    /// a rule to a line. What is no rule is ignored, as a comment is. The
    /// rules for requests are the blocker's; of those for a page's own
    /// content, the ones that hide what a selector names are kept here
    /// (080), and the rest, which mend a page or put a script in it, are not
    /// Guard's yet (064 §2).
    #[must_use]
    pub fn with_rules<'a>(own: impl IntoIterator<Item = &'a str>) -> Guard {
        Guard::of([], own)
    }

    /// A blocker of the lists a person added (081) and of their own rules,
    /// as one set: an exception among a person's rules lets by what a list
    /// refuses, and shows what a list hides.
    ///
    /// The two differ in one thing. A person's own rules that hide are all
    /// asked about for a page; of a list's, those for named sites are, and
    /// those for every site are not (see [`Guard::hides`]).
    #[must_use]
    pub fn of<'a>(
        lists: impl IntoIterator<Item = &'a str>,
        own: impl IntoIterator<Item = &'a str>,
    ) -> Guard {
        sites::tell_the_blocker();
        let mut rules = FilterSet::new(false);
        let mut any = false;
        let mut hiding = hiding::Hiding::default();
        let requests_only = ParseOptions {
            rule_types: RuleTypes::NetworkOnly,
            ..ParseOptions::default()
        };
        let content_only = ParseOptions {
            rule_types: RuleTypes::CosmeticOnly,
            ..ParseOptions::default()
        };
        let texts = lists
            .into_iter()
            .map(|list| (list, true))
            .chain(own.into_iter().map(|own| (own, false)));
        for (text, of_a_list) in texts {
            hiding.begin_list();
            // (A text of nothing is none: with none, nothing is looked up.)
            any = any || !text.trim().is_empty();
            rules.add_filter_list(text.to_owned(), requests_only);
            for line in text.lines() {
                if let Ok(ParsedLine::Cosmetic(rule)) = parse_filter(line, true, content_only) {
                    hiding.take(hiding::Line::read(&rule), of_a_list);
                }
            }
        }
        hiding.settle();
        Guard {
            blocker: any.then(|| Engine::new_with_filter_set(rules)),
            hiding,
        }
    }

    /// What is hidden in the page at `page_url` (080): the selectors the
    /// rules name for pages of its site, in the order they were written,
    /// each once. The address is that of the page a tab shows; what is
    /// hidden there is hidden in its frames too.
    ///
    /// None for an address that is none, or has no host: such a page is
    /// nobody's site. Whether Guard is on for the page is not asked here.
    ///
    /// This is for an engine that is given no list of what is hidden, and
    /// puts these in each document as it starts. So of a list a person
    /// added (081), a rule for every site that is found by a class or an id
    /// is not among them: a list has tens of thousands, of which a page has
    /// a handful, and they are asked for by what the page has
    /// ([`Guard::hides_having`], 082).
    #[must_use]
    pub fn hides(&self, page_url: &str) -> Vec<&str> {
        let Ok(page) = Address::parse(page_url) else {
            return Vec::new();
        };
        page.host()
            .map(|host| self.hiding.for_host(host))
            .unwrap_or_default()
    }

    /// What the rules hide in the page at `page_url` by the classes and ids
    /// it has (082): `names`, a name to a line, a class written `.name` and
    /// an id `#name`. The selectors of a list's rules for every site that
    /// are found by one of those names, each once; with [`Guard::hides`],
    /// all that is hidden in a page that has those names. Nothing for an
    /// address that is none or is nobody's site, and for what is no name.
    ///
    /// For the same engine as [`Guard::hides`], asked as a document comes
    /// to have its elements. Nothing of what is asked is kept.
    #[must_use]
    pub fn hides_having(&self, page_url: &str, names: &str) -> Vec<&str> {
        let Ok(page) = Address::parse(page_url) else {
            return Vec::new();
        };
        // (A line that is no name is no rule's: it finds nothing.)
        page.host()
            .map(|host| self.hiding.having(host, names.lines().map(str::trim)))
            .unwrap_or_default()
    }

    /// Whether a page may fetch a thing: `url`, asked for by the page at
    /// `source_url` (the top frame's address), for `kind`.
    ///
    /// Allowed, whatever the rules: the top frame's own document (there is
    /// no page yet that says a page was blocked, 064 D5); and a request
    /// whose address is none, or has no host (`data:`, `blob:`, `about:`).
    /// A page whose own address is none, or has no host, is nobody's site:
    /// what it asks for is the third party's.
    ///
    /// A request of a kind the engine could not name (`Kind::Other`) is
    /// asked about as what its address's ending says it most likely is
    /// (065); one whose ending says nothing, as a kind that cannot be named.
    /// What the engine did name is never guessed at.
    #[must_use]
    pub fn decide(&self, url: &str, source_url: &str, kind: Kind) -> Verdict {
        let Some(blocker) = &self.blocker else {
            return Verdict::Allow;
        };
        if kind == Kind::Document {
            return Verdict::Allow;
        }
        let Ok(asked) = Address::parse(url) else {
            return Verdict::Allow;
        };
        let Some(host) = asked.host() else {
            return Verdict::Allow;
        };
        let page = Address::parse(source_url).ok();
        let page_host = page.as_ref().and_then(Address::host).unwrap_or("");
        let third_party = match page.as_ref().and_then(Address::site) {
            Some(site) => asked.site() != Some(site),
            None => true,
        };
        let kind = match kind {
            Kind::Other => Kind::guessed_from(asked.path()),
            named => named,
        };
        // (The method is not known to the fast path: a rule for one method
        // alone is read as a rule for a GET.)
        let request = Request::preparsed(
            asked.as_str(),
            host,
            page_host,
            kind.in_rules(),
            third_party,
            "GET",
        );
        if blocker.check_network_request(&request).should_block() {
            Verdict::Block
        } else {
            Verdict::Allow
        }
    }
}

/// The blocker is shared between an engine's threads.
const _: fn() = || {
    fn shared<T: Send + Sync>() {}
    shared::<Guard>();
};
