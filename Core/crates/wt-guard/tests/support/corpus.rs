//! Guard's corpus, read: for the test of the blocker and the test of the
//! list made for WebKit, which are put the same requests.
#![allow(
    dead_code,
    reason = "each test that reads the corpus uses what it needs of this"
)]

use std::path::PathBuf;

use wt_guard::{Kind, Verdict};

/// Where a file of `Fixtures/guard` is.
pub(crate) fn fixture_path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../../Fixtures/guard")
        .join(name)
}

pub(crate) fn fixture(name: &str) -> String {
    let path = fixture_path(name);
    std::fs::read_to_string(&path).unwrap_or_else(|_| panic!("no {}", path.display()))
}

/// A line of the corpus: the answer, the kind, the page, the address, why.
pub(crate) struct Asked {
    pub(crate) answer: Verdict,
    pub(crate) kind: Kind,
    pub(crate) page: String,
    pub(crate) url: String,
    pub(crate) why: String,
}

fn kind(name: &str) -> Kind {
    match name {
        "other" => Kind::Other,
        "document" => Kind::Document,
        "subdocument" => Kind::Subdocument,
        "script" => Kind::Script,
        "stylesheet" => Kind::Stylesheet,
        "image" => Kind::Image,
        "font" => Kind::Font,
        "media" => Kind::Media,
        "xhr" => Kind::Xhr,
        "websocket" => Kind::Websocket,
        "ping" => Kind::Ping,
        other => panic!("the corpus has a kind this test does not know: {other}"),
    }
}

/// The corpus's lines that are requests. The address is what is left of a
/// line after its first three words, up to the ` #` that begins the why.
pub(crate) fn corpus() -> Vec<Asked> {
    fixture("corpus.txt")
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(|line| {
            let (request, why) = line.split_once(" #").unwrap_or((line, ""));
            let mut words = request.split_whitespace();
            let answer = match words.next() {
                Some("allow") => Verdict::Allow,
                Some("block") => Verdict::Block,
                other => panic!("the corpus has an answer that is none: {other:?}"),
            };
            let kind = kind(words.next().expect("a kind"));
            let page = words.next().expect("a page").to_owned();
            let url = words.collect::<Vec<_>>().join(" ");
            assert!(
                !url.is_empty(),
                "a line of the corpus asks for nothing: {line}"
            );
            Asked {
                answer,
                kind,
                page,
                url,
                why: why.trim().to_owned(),
            }
        })
        .collect()
}
