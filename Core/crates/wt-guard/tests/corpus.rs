//! Guard's corpus (064): `Fixtures/guard/corpus.txt`, a file of requests with
//! the answers expected, against the rules of `Fixtures/guard/rules.txt`.
//! The same file is for every way of deciding there will be; here it is put
//! to the blocker in the core.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test's helpers fail the test the way its assertions do"
)]

#[path = "support/corpus.rs"]
mod support;

use support::{corpus, fixture};
use wt_guard::{Guard, Kind, Verdict};

#[test]
fn every_request_of_the_corpus_has_the_answer_expected() {
    let guard = Guard::with_rules([fixture("rules.txt").as_str()]);
    let corpus = corpus();
    let wrong: Vec<String> = corpus
        .iter()
        .filter(|asked| guard.decide(&asked.url, &asked.page, asked.kind) != asked.answer)
        .map(|asked| {
            format!(
                "{:?} expected for {:?} {} from {} ({})",
                asked.answer, asked.kind, asked.url, asked.page, asked.why
            )
        })
        .collect();
    assert!(
        wrong.is_empty(),
        "{} wrong:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
    // The corpus is not empty, has both answers, and every kind the header has.
    assert!(corpus.len() >= 30, "{} requests", corpus.len());
    for answer in [Verdict::Allow, Verdict::Block] {
        assert!(corpus.iter().filter(|asked| asked.answer == answer).count() >= 10);
    }
    for code in 0..=10 {
        let kind = Kind::from_code(code);
        assert!(
            corpus.iter().any(|asked| asked.kind == kind),
            "the corpus has no request for {kind:?}"
        );
    }
}

#[test]
fn with_no_rules_every_request_of_the_corpus_is_allowed() {
    for guard in [
        Guard::default(),
        Guard::with_rules([]),
        Guard::with_rules([""]),
    ] {
        for asked in corpus() {
            assert_eq!(
                guard.decide(&asked.url, &asked.page, asked.kind),
                Verdict::Allow,
                "{}",
                asked.url
            );
        }
    }
}

#[test]
fn eight_threads_asking_at_once_are_each_given_the_corpus_answers() {
    let guard = std::sync::Arc::new(Guard::with_rules([fixture("rules.txt").as_str()]));
    let threads: Vec<_> = (0..8)
        .map(|_| {
            let guard = std::sync::Arc::clone(&guard);
            std::thread::spawn(move || {
                let corpus = corpus();
                let mut wrong = 0;
                for _ in 0..200 {
                    wrong += corpus
                        .iter()
                        .filter(|asked| {
                            guard.decide(&asked.url, &asked.page, asked.kind) != asked.answer
                        })
                        .count();
                }
                wrong
            })
        })
        .collect();
    for thread in threads {
        assert_eq!(thread.join().unwrap(), 0);
    }
}
