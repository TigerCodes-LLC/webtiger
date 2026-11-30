//! The lists of rules a person added to Guard (081), through the contract:
//! a list added by its address and asked for at once; what comes of the
//! fetch, in parts, put together and in force when it has arrived; what a
//! failure leaves; a list turned off, turned on and taken away; which
//! addresses are a list's; the lists asked for again a day later; and kept
//! across a start.
//!
//! The shell here fetches nothing: it writes down what it was asked for, and
//! the test says what came of it, as a shell would. The count is the fake
//! shell's stand-in for the blocker's (`rule_count_of`), and the list its
//! stand-in for the one an engine reads (`rule_list_of`).
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test's helpers fail the test the way its assertions do"
)]

use std::rc::Rc;

use wt_core::{Clock, ManualClock, Timestamp};
use wt_proto::v1::{
    AddGuardList, EngineKind, Fetch, Fetched, FetchedEnd, GuardList, QueryGuardLists,
    RefreshGuardLists, RemoveGuardList, SetGuardListOn, SetGuardRules, fetched, request, response,
};
use wt_testkit::{FakeShell, rule_list_of, rule_lists_of, run};

/// A list on the suite's own site: in fake mode a list is this device's.
const EASY: &str = "http://127.0.0.1:8080/easy.txt";
const OTHER: &str = "http://127.0.0.1:8080/other.txt";
const EASY_TEXT: &str = "! Title: Easy\n||ads.tracker.example.net^\n##.ad\n";
const OTHER_TEXT: &str = "||banners.example.net^\n";
const HOUR: i64 = 3_600_000;
const SIXTEEN_MEGABYTES: u64 = 16 * 1024 * 1024;

fn clock() -> Rc<ManualClock> {
    Rc::new(ManualClock::new(Timestamp(1_700_000_000_000)))
}

async fn add(shell: &mut FakeShell, address: &str) -> response::Kind {
    shell
        .request(request::Kind::AddGuardList(AddGuardList {
            address: address.to_owned(),
        }))
        .await
}

/// Adds a list, and gives its number.
async fn added(shell: &mut FakeShell, address: &str) -> u64 {
    match add(shell, address).await {
        response::Kind::GuardListAdded(added) => added.id,
        other => panic!("the list added, not {other:?}"),
    }
}

async fn lists(shell: &mut FakeShell) -> Vec<GuardList> {
    let answer = shell
        .request(request::Kind::QueryGuardLists(QueryGuardLists {}))
        .await;
    let response::Kind::GuardLists(lists) = answer else {
        panic!("the lists, not {answer:?}");
    };
    lists.lists
}

async fn says(shell: &mut FakeShell, fetch: u64, what: fetched::What) {
    let answer = shell
        .request(request::Kind::Fetched(Fetched {
            fetch_id: fetch,
            what: Some(what),
        }))
        .await;
    assert!(matches!(answer, response::Kind::Ack(_)), "{answer:?}");
}

/// A fetch's body arrives whole, in two parts, and ends.
async fn arrives(shell: &mut FakeShell, fetch: u64, text: &str, etag: &str) {
    let (first, second) = text.as_bytes().split_at(text.len() / 2);
    says(shell, fetch, fetched::What::Part(first.to_vec())).await;
    says(shell, fetch, fetched::What::Part(second.to_vec())).await;
    says(
        shell,
        fetch,
        fetched::What::End(FetchedEnd {
            etag: etag.to_owned(),
            last_modified: "Sun, 29 Nov 2026 10:00:00 GMT".to_owned(),
        }),
    )
    .await;
}

async fn fails(shell: &mut FakeShell, fetch: u64, code: &str) {
    says(shell, fetch, fetched::What::Failed(code.to_owned())).await;
}

async fn refresh(shell: &mut FakeShell, id: u64) -> response::Kind {
    shell
        .request(request::Kind::RefreshGuardLists(RefreshGuardLists { id }))
        .await
}

async fn turn(shell: &mut FakeShell, id: u64, on: bool) -> response::Kind {
    shell
        .request(request::Kind::SetGuardListOn(SetGuardListOn { id, on }))
        .await
}

async fn remove(shell: &mut FakeShell, id: u64) -> response::Kind {
    shell
        .request(request::Kind::RemoveGuardList(RemoveGuardList { id }))
        .await
}

fn refusal(answer: response::Kind) -> (String, String) {
    let response::Kind::Error(error) = answer else {
        panic!("a refusal, not {answer:?}");
    };
    (error.code, error.field)
}

fn acked(answer: &response::Kind) {
    assert!(matches!(answer, response::Kind::Ack(_)), "{answer:?}");
}

/// The fetch the shell was last asked for.
fn last_fetch(shell: &FakeShell) -> Fetch {
    shell
        .engine
        .fetches
        .last()
        .cloned()
        .expect("a fetch was asked for")
}

#[test]
fn a_list_is_added_by_its_address_on_and_asked_for_at_once() {
    run(async {
        let mut shell = FakeShell::fake();
        assert!(lists(&mut shell).await.is_empty(), "none at first");
        assert!(shell.engine.fetches.is_empty());

        let easy = added(&mut shell, EASY).await;
        assert_ne!(easy, 0);
        // Asked for at once: with nothing to say of an answer before, and
        // the most a list may be.
        assert_eq!(
            shell.engine.fetches,
            [Fetch {
                fetch_id: 1,
                url: EASY.to_owned(),
                etag: String::new(),
                last_modified: String::new(),
                most_bytes: SIXTEEN_MEGABYTES,
            }]
        );
        // The list is there: on, on its way, named by its address's host
        // until it says what it is called, with no rules yet.
        assert_eq!(
            lists(&mut shell).await,
            [GuardList {
                id: easy,
                address: EASY.to_owned(),
                name: "127.0.0.1".to_owned(),
                on: true,
                in_force: 0,
                unused: 0,
                fetched_at: 0,
                error: String::new(),
                fetching: true,
            }]
        );
        // A second list has a number of its own, and a fetch of its own.
        let other = added(&mut shell, OTHER).await;
        assert!(other > easy);
        assert_eq!(last_fetch(&shell).fetch_id, 2);
        assert_eq!(last_fetch(&shell).url, OTHER);
        let both = lists(&mut shell).await;
        assert_eq!(
            both.iter().map(|list| list.id).collect::<Vec<_>>(),
            [easy, other],
            "in the order they were added"
        );
    });
}

#[test]
fn what_comes_of_a_fetch_is_put_together_and_in_force_when_it_has_arrived() {
    run(async {
        let clock = clock();
        let mut shell = FakeShell::fake_at(Rc::clone(&clock) as Rc<dyn Clock>);
        let told = shell.guard_lists_told();
        assert_eq!(
            *told.borrow(),
            [(vec![], String::new())],
            "told at once: no rules"
        );
        let easy = added(&mut shell, EASY).await;
        assert_eq!(
            told.borrow().len(),
            1,
            "a list with no text changes no rules"
        );
        assert!(shell.engine.rule_lists.is_empty());

        // The body comes in parts: nothing is in force until it has ended.
        let (first, second) = EASY_TEXT.as_bytes().split_at(20);
        says(&mut shell, 1, fetched::What::Part(first.to_vec())).await;
        says(&mut shell, 1, fetched::What::Part(second.to_vec())).await;
        assert_eq!(told.borrow().len(), 1);
        assert!(lists(&mut shell).await[0].fetching);
        clock.advance_millis(5_000);
        says(
            &mut shell,
            1,
            fetched::What::End(FetchedEnd {
                etag: "\"v1\"".to_owned(),
                last_modified: "Sun, 29 Nov 2026 10:00:00 GMT".to_owned(),
            }),
        )
        .await;

        // Whole: whoever holds the blocker is told the list's text, with a
        // person's rules (none); and a shell whose engine reads a list has
        // been handed one of them.
        assert_eq!(
            *told.borrow().last().unwrap(),
            (vec![EASY_TEXT.to_owned()], String::new())
        );
        assert_eq!(told.borrow().len(), 2);
        assert_eq!(
            shell.engine.rule_lists,
            [rule_list_of(&[EASY_TEXT.to_owned()], "")]
        );
        // And the list says what it is called, how many of its lines are
        // rules in force where an engine holds a list, and when it arrived.
        let list = &lists(&mut shell).await[0];
        assert_eq!(list.id, easy);
        assert_eq!(list.name, "Easy");
        assert_eq!((list.in_force, list.unused), (2, 0));
        assert_eq!(list.fetched_at, 1_700_000_005_000);
        assert_eq!(list.error, "");
        assert!(!list.fetching);

        // A person's rules are told with it, each time they are set.
        acked(
            &shell
                .request(request::Kind::SetGuardRules(SetGuardRules {
                    text: "@@||ads.tracker.example.net/consent.js\n".to_owned(),
                }))
                .await,
        );
        assert_eq!(
            *told.borrow().last().unwrap(),
            (
                vec![EASY_TEXT.to_owned()],
                "@@||ads.tracker.example.net/consent.js\n".to_owned()
            )
        );
        assert_eq!(
            shell.engine.rule_lists.last().unwrap(),
            &rule_list_of(
                &[EASY_TEXT.to_owned()],
                "@@||ads.tracker.example.net/consent.js\n"
            )
        );
        // A second list is told after the first, in the order they were added.
        added(&mut shell, OTHER).await;
        arrives(&mut shell, 2, OTHER_TEXT, "").await;
        assert_eq!(
            told.borrow().last().unwrap().0,
            [EASY_TEXT.to_owned(), OTHER_TEXT.to_owned()]
        );
    });
}

#[test]
fn where_each_page_is_asked_a_lists_rules_that_hide_everywhere_are_lines_guard_cannot_use() {
    run(async {
        let mut shell = FakeShell::start(&FakeShell::config(EngineKind::Chromium)).unwrap();
        added(&mut shell, EASY).await;
        arrives(&mut shell, 1, EASY_TEXT, "").await;
        let list = &lists(&mut shell).await[0];
        assert_eq!((list.in_force, list.unused), (1, 1));
        // And no list is handed to a shell with no engine that reads one.
        assert!(shell.engine.rule_lists.is_empty());
    });
}

#[test]
fn a_list_that_has_not_changed_or_could_not_be_fetched_is_as_it_was_and_says_why() {
    run(async {
        let mut shell = FakeShell::fake();
        let told = shell.guard_lists_told();
        let easy = added(&mut shell, EASY).await;
        arrives(&mut shell, 1, EASY_TEXT, "\"v1\"").await;
        let in_force = told.borrow().len();

        // Asked for again: with what the last answer said of itself.
        acked(&refresh(&mut shell, easy).await);
        assert_eq!(
            last_fetch(&shell),
            Fetch {
                fetch_id: 2,
                url: EASY.to_owned(),
                etag: "\"v1\"".to_owned(),
                last_modified: "Sun, 29 Nov 2026 10:00:00 GMT".to_owned(),
                most_bytes: SIXTEEN_MEGABYTES,
            }
        );
        assert!(lists(&mut shell).await[0].fetching);
        // Asked again while it is on its way: not asked for twice.
        acked(&refresh(&mut shell, easy).await);
        assert_eq!(shell.engine.fetches.len(), 2);
        // Not changed: nobody is told anything, and nothing is wrong.
        says(&mut shell, 2, fetched::What::NotChanged(true)).await;
        assert_eq!(told.borrow().len(), in_force);
        let list = &lists(&mut shell).await[0];
        assert_eq!((list.error.as_str(), list.fetching), ("", false));
        assert_eq!(list.name, "Easy");

        // Each way a fetch fails: said by a code of the list's, and the list
        // as it last arrived is still in force.
        for (said, code) in [
            ("fetch.unreachable", "guard.list_unreachable"),
            ("fetch.status", "guard.list_not_found"),
            ("fetch.too_long", "guard.list_too_long"),
            ("fetch.not_secure", "guard.list_not_secure"),
            ("fetch.something_new", "guard.list_failed"),
        ] {
            acked(&refresh(&mut shell, easy).await);
            let fetch = last_fetch(&shell).fetch_id;
            fails(&mut shell, fetch, said).await;
            let list = &lists(&mut shell).await[0];
            assert_eq!(
                (list.error.as_str(), list.fetching),
                (code, false),
                "{said}"
            );
            assert_eq!((list.in_force, list.unused), (2, 0), "{said}");
        }
        assert_eq!(told.borrow().len(), in_force, "nothing changed in force");
        // And a list that arrives after that has nothing wrong any more.
        acked(&refresh(&mut shell, easy).await);
        let fetch = last_fetch(&shell).fetch_id;
        arrives(&mut shell, fetch, OTHER_TEXT, "\"v2\"").await;
        let list = &lists(&mut shell).await[0];
        assert_eq!(list.error, "");
        assert_eq!(list.name, "127.0.0.1", "it calls itself nothing now");
        assert_eq!((list.in_force, list.unused), (1, 0));
        assert_eq!(told.borrow().last().unwrap().0, [OTHER_TEXT.to_owned()]);

        // A shell that cannot fetch: the list says it was not reached.
        shell.engine.cannot_fetch = true;
        acked(&refresh(&mut shell, easy).await);
        shell.settle().await;
        let list = &lists(&mut shell).await[0];
        assert_eq!(
            (list.error.as_str(), list.fetching),
            ("guard.list_unreachable", false)
        );
        // What comes of a fetch nobody knows of is nothing.
        says(&mut shell, 999, fetched::What::NotChanged(true)).await;
        arrives(&mut shell, 999, EASY_TEXT, "").await;
        assert_eq!(told.borrow().last().unwrap().0, [OTHER_TEXT.to_owned()]);
    });
}

#[test]
fn a_list_that_is_too_long_or_is_no_text_is_not_taken() {
    run(async {
        let mut shell = FakeShell::fake();
        let told = shell.guard_lists_told();
        let easy = added(&mut shell, EASY).await;
        arrives(&mut shell, 1, EASY_TEXT, "").await;
        let in_force = told.borrow().len();

        // Sixteen megabytes and a byte, in parts of a megabyte: not kept,
        // and what there was stays.
        acked(&refresh(&mut shell, easy).await);
        let megabyte = vec![b'!'; 1024 * 1024];
        for _ in 0..16 {
            says(&mut shell, 2, fetched::What::Part(megabyte.clone())).await;
        }
        says(&mut shell, 2, fetched::What::Part(vec![b'!'])).await;
        // More after that is not kept either.
        says(
            &mut shell,
            2,
            fetched::What::Part(b"||late.example.net^\n".to_vec()),
        )
        .await;
        says(&mut shell, 2, fetched::What::End(FetchedEnd::default())).await;
        let list = &lists(&mut shell).await[0];
        assert_eq!(
            (list.error.as_str(), list.fetching),
            ("guard.list_too_long", false)
        );
        assert_eq!(list.name, "Easy");
        assert_eq!(told.borrow().len(), in_force);

        // Just sixteen megabytes is a list.
        acked(&refresh(&mut shell, easy).await);
        for _ in 0..16 {
            says(&mut shell, 3, fetched::What::Part(megabyte.clone())).await;
        }
        says(&mut shell, 3, fetched::What::End(FetchedEnd::default())).await;
        let list = &lists(&mut shell).await[0];
        assert_eq!(list.error, "");
        assert_eq!(told.borrow().len(), in_force + 1);
        assert_eq!(told.borrow().last().unwrap().0[0].len(), 16 * 1024 * 1024);

        // What is no text is no list.
        acked(&refresh(&mut shell, easy).await);
        says(
            &mut shell,
            4,
            fetched::What::Part(vec![0xff, 0xfe, 0x00, 0x41]),
        )
        .await;
        says(&mut shell, 4, fetched::What::End(FetchedEnd::default())).await;
        let list = &lists(&mut shell).await[0];
        assert_eq!(list.error, "guard.list_not_text");
        assert_eq!(told.borrow().len(), in_force + 1, "what there was stays");
        // A list of nothing is a list, with no rules.
        acked(&refresh(&mut shell, easy).await);
        says(&mut shell, 5, fetched::What::End(FetchedEnd::default())).await;
        let list = &lists(&mut shell).await[0];
        assert_eq!(
            (list.error.as_str(), list.in_force, list.unused),
            ("", 0, 0)
        );
        assert!(told.borrow().last().unwrap().0.is_empty());
    });
}

#[test]
fn a_list_is_named_by_what_it_calls_itself_among_its_first_lines() {
    run(async {
        let mut shell = FakeShell::fake();
        let easy = added(&mut shell, EASY).await;
        let mut fetch = 1;
        let mut name_of = async |shell: &mut FakeShell, text: &str| {
            if fetch > 1 {
                acked(&refresh(shell, easy).await);
            }
            arrives(shell, fetch, text, "").await;
            fetch += 1;
            lists(shell).await[0].name.clone()
        };
        // Its title, however it is spaced; the first of two.
        assert_eq!(
            name_of(
                &mut shell,
                "[Adblock Plus 2.0]\n!   Title:  Easy  List \n! Title: Second\n"
            )
            .await,
            "Easy  List"
        );
        assert_eq!(name_of(&mut shell, "!Title:Tight\n").await, "Tight");
        // A title that is not ASCII, and one that is long: cut at 120 letters.
        assert_eq!(name_of(&mut shell, "! Title: Größe 🐯\n").await, "Größe 🐯");
        let long = "é".repeat(200);
        assert_eq!(
            name_of(&mut shell, &format!("! Title: {long}\n")).await,
            "é".repeat(120)
        );
        // What is no title: a rule that has the word in it, a title that is
        // no comment, and one too far down to be the list's own.
        for text in [
            "||title.example.com^\n! Homepage: https://example.org/\n".to_owned(),
            "Title: Not a comment\n".to_owned(),
            format!("{}! Title: Far down\n", "! a line\n".repeat(60)),
        ] {
            assert_eq!(name_of(&mut shell, &text).await, "127.0.0.1", "{text:?}");
        }
        // The sixtieth line is not too far.
        let text = format!("{}! Title: Just in\n", "! a line\n".repeat(59));
        assert_eq!(name_of(&mut shell, &text).await, "Just in");
    });
}

#[test]
fn a_list_that_arrives_while_it_is_off_is_kept_and_tells_nobody() {
    run(async {
        let mut shell = FakeShell::fake();
        let told = shell.guard_lists_told();
        let easy = added(&mut shell, EASY).await;
        // Turned off while it is on its way.
        acked(&turn(&mut shell, easy, false).await);
        let before = told.borrow().len();
        let handed = shell.engine.rule_lists.len();
        arrives(&mut shell, 1, EASY_TEXT, "").await;
        assert_eq!(
            told.borrow().len(),
            before,
            "nobody is told of a list that is off"
        );
        assert_eq!(shell.engine.rule_lists.len(), handed);
        // It is kept, and says what it is: and turned on, it is in force.
        let list = &lists(&mut shell).await[0];
        assert_eq!(
            (list.name.as_str(), list.on, list.in_force),
            ("Easy", false, 2)
        );
        acked(&turn(&mut shell, easy, true).await);
        assert_eq!(told.borrow().last().unwrap().0, [EASY_TEXT.to_owned()]);
        assert_eq!(shell.engine.fetches.len(), 1, "and it is not due");
    });
}

#[test]
fn a_list_is_turned_off_and_on_and_taken_away() {
    run(async {
        let mut shell = FakeShell::fake();
        let told = shell.guard_lists_told();
        let easy = added(&mut shell, EASY).await;
        let other = added(&mut shell, OTHER).await;
        arrives(&mut shell, 1, EASY_TEXT, "").await;
        arrives(&mut shell, 2, OTHER_TEXT, "").await;
        let both = vec![EASY_TEXT.to_owned(), OTHER_TEXT.to_owned()];
        assert_eq!(told.borrow().last().unwrap().0, both);

        // Off: its rules are in force no more when this is answered, on
        // whoever holds the blocker and in the list an engine reads.
        acked(&turn(&mut shell, easy, false).await);
        assert_eq!(told.borrow().last().unwrap().0, [OTHER_TEXT.to_owned()]);
        assert_eq!(
            shell.engine.rule_lists.last().unwrap(),
            &rule_list_of(&[OTHER_TEXT.to_owned()], "")
        );
        let listed = lists(&mut shell).await;
        assert!(!listed[0].on);
        assert_eq!(listed[0].name, "Easy", "it keeps what it has");
        assert!(listed[1].on);
        // Off again changes nothing, and tells nobody.
        let before = told.borrow().len();
        acked(&turn(&mut shell, easy, false).await);
        assert_eq!(told.borrow().len(), before);
        // A list that is off is not asked for by "every list".
        let asked = shell.engine.fetches.len();
        acked(&refresh(&mut shell, 0).await);
        assert_eq!(shell.engine.fetches.len(), asked + 1);
        assert_eq!(last_fetch(&shell).url, OTHER);
        let fetch = last_fetch(&shell).fetch_id;
        says(&mut shell, fetch, fetched::What::NotChanged(true)).await;

        // On: in force again, in its place.
        acked(&turn(&mut shell, easy, true).await);
        assert_eq!(told.borrow().last().unwrap().0, both);

        // Taken away: gone, with its rules; the other is as it was.
        acked(&remove(&mut shell, easy).await);
        assert_eq!(told.borrow().last().unwrap().0, [OTHER_TEXT.to_owned()]);
        let listed = lists(&mut shell).await;
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].id, other);
        // Its address can be added again, as a new list.
        let again = added(&mut shell, EASY).await;
        assert!(again > other);
        // And a list taken away while it was on its way: what comes of the
        // fetch is nobody's.
        let on_its_way = last_fetch(&shell).fetch_id;
        acked(&remove(&mut shell, again).await);
        let before = told.borrow().len();
        arrives(&mut shell, on_its_way, EASY_TEXT, "").await;
        assert_eq!(told.borrow().len(), before);
        assert_eq!(lists(&mut shell).await.len(), 1);

        // A list there is none of.
        for answer in [
            turn(&mut shell, 999, false).await,
            remove(&mut shell, 999).await,
            refresh(&mut shell, 999).await,
            remove(&mut shell, easy).await,
        ] {
            assert_eq!(
                refusal(answer),
                ("guard.list_unknown".to_owned(), "id".to_owned())
            );
        }
    });
}

#[test]
fn only_a_secure_address_is_a_lists_and_in_fake_mode_only_this_devices() {
    run(async {
        // In fake mode a list comes from this device, in the clear or not,
        // and from nowhere else: a suite's lists are the suite's own site's.
        let mut shell = FakeShell::fake();
        for address in [
            "https://lists.example.org/easy.txt",
            "http://lists.example.org/easy.txt",
        ] {
            assert_eq!(
                refusal(add(&mut shell, address).await),
                (
                    "guard.list_not_this_device".to_owned(),
                    "address".to_owned()
                ),
                "{address}"
            );
        }
        for address in [
            "",
            "   ",
            "not an address",
            "ftp://127.0.0.1/list.txt",
            "file:///etc/hosts",
            "about:blank",
            "javascript:alert(1)",
        ] {
            assert_eq!(
                refusal(add(&mut shell, address).await),
                ("guard.list_address".to_owned(), "address".to_owned()),
                "{address:?}"
            );
        }
        assert!(shell.engine.fetches.is_empty(), "nothing was asked for");
        for address in [
            "http://localhost:8080/a.txt",
            "https://127.0.0.1:8443/b.txt",
            "http://[::1]:8080/c.txt",
            "  http://127.0.0.1:8080/d.txt  ",
        ] {
            added(&mut shell, address).await;
        }
        // One that is already there, however it is written.
        assert_eq!(
            refusal(add(&mut shell, "HTTP://LOCALHOST:8080/a.txt").await),
            ("guard.list_exists".to_owned(), "address".to_owned())
        );
        assert_eq!(
            lists(&mut shell).await[3].address,
            "http://127.0.0.1:8080/d.txt"
        );
        // No more than twenty.
        for n in 4..20 {
            added(&mut shell, &format!("http://127.0.0.1:8080/list-{n}.txt")).await;
        }
        assert_eq!(
            refusal(add(&mut shell, "http://127.0.0.1:8080/one-too-many.txt").await).0,
            "guard.lists_full"
        );
        assert_eq!(lists(&mut shell).await.len(), 20);
        assert_eq!(shell.engine.fetches.len(), 20);
    });
    run(async {
        // Outside fake mode: a secure address, or this device's.
        let folder = tempfile::tempdir().unwrap();
        let mut shell = FakeShell::live(folder.path());
        assert_eq!(
            refusal(add(&mut shell, "http://lists.example.org/easy.txt").await),
            ("guard.list_not_secure".to_owned(), "address".to_owned())
        );
        added(&mut shell, "https://lists.example.org/easy.txt").await;
        added(&mut shell, "http://localhost:8080/mine.txt").await;
        assert_eq!(shell.engine.fetches.len(), 2);
    });
}

#[test]
fn a_list_is_asked_for_again_a_day_after_it_was_last_asked_for() {
    run(async {
        let clock = clock();
        let mut shell = FakeShell::fake_at(Rc::clone(&clock) as Rc<dyn Clock>);
        let easy = added(&mut shell, EASY).await;
        arrives(&mut shell, 1, EASY_TEXT, "\"v1\"").await;
        assert_eq!(shell.engine.fetches.len(), 1);

        // The lists are looked at a little after the first thing asked, and
        // every ten minutes: nothing is due.
        shell.seconds_pass(11).await;
        clock.advance_millis(23 * HOUR);
        shell.seconds_pass(601).await;
        assert_eq!(shell.engine.fetches.len(), 1, "an hour short of a day");

        // A day since it was last asked for: asked for at the next look,
        // with what its last answer said of itself.
        clock.advance_millis(HOUR);
        shell.seconds_pass(601).await;
        assert_eq!(shell.engine.fetches.len(), 2);
        assert_eq!(last_fetch(&shell).etag, "\"v1\"");
        // Not asked for again while that one is on its way.
        shell.seconds_pass(601).await;
        assert_eq!(shell.engine.fetches.len(), 2);
        // It has not changed: and it is a day from now that it is due.
        says(&mut shell, 2, fetched::What::NotChanged(true)).await;
        clock.advance_millis(23 * HOUR);
        shell.seconds_pass(601).await;
        assert_eq!(shell.engine.fetches.len(), 2);
        clock.advance_millis(HOUR);
        shell.seconds_pass(601).await;
        assert_eq!(shell.engine.fetches.len(), 3);
        // A fetch that fails is a try all the same: a day from then.
        fails(&mut shell, 3, "fetch.unreachable").await;
        shell.seconds_pass(601).await;
        assert_eq!(shell.engine.fetches.len(), 3);

        // A list that is off is not asked for, however long it has been;
        // turned on, when it is due, it is asked for at once.
        acked(&turn(&mut shell, easy, false).await);
        clock.advance_millis(72 * HOUR);
        shell.seconds_pass(601).await;
        assert_eq!(shell.engine.fetches.len(), 3);
        acked(&turn(&mut shell, easy, true).await);
        assert_eq!(shell.engine.fetches.len(), 4);
        // And turned off and on again a moment later, it is not due.
        says(&mut shell, 4, fetched::What::NotChanged(true)).await;
        acked(&turn(&mut shell, easy, false).await);
        acked(&turn(&mut shell, easy, true).await);
        assert_eq!(shell.engine.fetches.len(), 4);
    });
}

#[test]
fn a_list_that_is_off_is_not_asked_for_while_another_is() {
    run(async {
        let clock = clock();
        let mut shell = FakeShell::fake_at(Rc::clone(&clock) as Rc<dyn Clock>);
        let easy = added(&mut shell, EASY).await;
        added(&mut shell, OTHER).await;
        arrives(&mut shell, 1, EASY_TEXT, "").await;
        arrives(&mut shell, 2, OTHER_TEXT, "").await;
        acked(&turn(&mut shell, easy, false).await);
        // Days on, at the next look: the one that is on is asked for, and
        // the one that is off is not.
        clock.advance_millis(72 * HOUR);
        shell.seconds_pass(601).await;
        assert_eq!(shell.engine.fetches.len(), 3);
        assert_eq!(last_fetch(&shell).url, OTHER);
        shell.seconds_pass(601).await;
        assert_eq!(shell.engine.fetches.len(), 3);
    });
}

#[test]
fn a_change_of_the_lists_in_force_is_answered_when_the_shell_has_its_list_in_place() {
    run(async {
        let mut shell = FakeShell::fake();
        let told = shell.guard_lists_told();
        let easy = added(&mut shell, EASY).await;
        arrives(&mut shell, 1, EASY_TEXT, "").await;
        let handed = shell.engine.rule_lists.len();
        // The shell is slow with the list: it is compiling it.
        shell.hold_host = true;
        let turning = shell.send(request::Kind::SetGuardListOn(SetGuardListOn {
            id: easy,
            on: false,
        }));
        shell.settle().await;
        // Whoever holds the blocker was told before anything waited; the
        // request is not answered until the shell has answered about its list.
        assert!(told.borrow().last().unwrap().0.is_empty());
        assert!(shell.take_response(turning).is_none(), "not answered yet");
        shell.release_host();
        shell.settle().await;
        assert!(matches!(
            shell.take_response(turning),
            Some(response::Kind::Ack(_))
        ));
        assert_eq!(shell.engine.rule_lists.len(), handed + 1);

        // The same when a list's text arrives, and when one is taken away.
        acked(&turn(&mut shell, easy, true).await);
        acked(&refresh(&mut shell, easy).await);
        let fetch = last_fetch(&shell).fetch_id;
        says(
            &mut shell,
            fetch,
            fetched::What::Part(OTHER_TEXT.as_bytes().to_vec()),
        )
        .await;
        shell.hold_host = true;
        let ending = shell.send(request::Kind::Fetched(Fetched {
            fetch_id: fetch,
            what: Some(fetched::What::End(FetchedEnd::default())),
        }));
        shell.settle().await;
        assert_eq!(told.borrow().last().unwrap().0, [OTHER_TEXT.to_owned()]);
        assert!(shell.take_response(ending).is_none(), "not answered yet");
        let removing = shell.send(request::Kind::RemoveGuardList(RemoveGuardList { id: easy }));
        shell.settle().await;
        assert!(told.borrow().last().unwrap().0.is_empty());
        assert!(shell.take_response(removing).is_none(), "not answered yet");
        shell.release_host();
        shell.settle().await;
        assert!(matches!(
            shell.take_response(ending),
            Some(response::Kind::Ack(_))
        ));
        assert!(matches!(
            shell.take_response(removing),
            Some(response::Kind::Ack(_))
        ));
        assert_eq!(shell.pending_host_requests(), 0);
    });
}

#[test]
fn the_list_an_engine_reads_is_handed_over_in_parts_one_after_another_and_the_answer_waits_for_all()
{
    run(async {
        let mut shell = FakeShell::fake();
        added(&mut shell, EASY).await;
        arrives(&mut shell, 1, EASY_TEXT, "").await;
        // One list, and no rules of a person's: one part, the first of one.
        assert_eq!(
            shell.engine.rule_lists,
            rule_lists_of(&[EASY_TEXT.to_owned()], "")
        );
        assert_eq!(
            (
                shell.engine.rule_lists[0].part,
                shell.engine.rule_lists[0].parts
            ),
            (1, 1)
        );

        // A person's rules beside it: two parts, the list's and then theirs.
        // Both are sent before either is answered, and the request that set
        // the rules is answered when the shell has answered about both.
        let own = "||mine.example.net^\n@@||ads.tracker.example.net/consent.js\n";
        let handed = shell.engine.rule_lists.len();
        shell.hold_host = true;
        let setting = shell.send(request::Kind::SetGuardRules(SetGuardRules {
            text: own.to_owned(),
        }));
        shell.settle().await;
        assert_eq!(
            shell.pending_host_requests(),
            2,
            "both parts are on their way"
        );
        assert!(shell.take_response(setting).is_none(), "not answered yet");
        shell.release_host();
        shell.settle().await;
        assert!(matches!(
            shell.take_response(setting),
            Some(response::Kind::Ack(_))
        ));
        let parts = &shell.engine.rule_lists[handed..];
        assert_eq!(parts, rule_lists_of(&[EASY_TEXT.to_owned()], own));
        assert_eq!(
            parts
                .iter()
                .map(|part| (part.part, part.parts))
                .collect::<Vec<_>>(),
            [(1, 2), (2, 2)],
            "in order, each saying which it is of how many"
        );
        // Each has the exception, whoever wrote it: a rule of one list
        // undoes no rule of another.
        assert!(parts.iter().all(|part| {
            part.rules
                .contains("@@||ads.tracker.example.net/consent.js")
        }));
        assert!(parts[0].rules.contains("||ads.tracker.example.net^"));
        assert!(parts[1].rules.contains("||mine.example.net^"));
        assert_ne!(parts[0].name, parts[1].name);

        // A shell that will not take a part: the rules are set all the same,
        // and the request is answered.
        shell.engine.takes_no_rule_list = true;
        acked(
            &shell
                .request(request::Kind::SetGuardRules(SetGuardRules {
                    text: "||other.example.net^\n".to_owned(),
                }))
                .await,
        );
        assert_eq!(shell.engine.rule_lists.len(), handed + 4);
    });
}

#[test]
fn a_fetch_that_never_ends_is_given_up() {
    run(async {
        let clock = clock();
        let mut shell = FakeShell::fake_at(Rc::clone(&clock) as Rc<dyn Clock>);
        added(&mut shell, EASY).await;
        says(
            &mut shell,
            1,
            fetched::What::Part(b"||half.example.net^\n".to_vec()),
        )
        .await;
        // Four minutes on: still on its way.
        clock.advance_millis(4 * 60_000);
        shell.seconds_pass(11).await;
        assert!(lists(&mut shell).await[0].fetching);
        // Five: given up at the next look, and said. What comes of it after
        // is nobody's.
        clock.advance_millis(60_000);
        shell.seconds_pass(601).await;
        let list = &lists(&mut shell).await[0];
        assert_eq!(
            (list.error.as_str(), list.fetching),
            ("guard.list_unreachable", false)
        );
        says(&mut shell, 1, fetched::What::End(FetchedEnd::default())).await;
        let list = &lists(&mut shell).await[0];
        assert_eq!((list.fetched_at, list.in_force), (0, 0));
        assert_eq!(
            shell.engine.fetches.len(),
            1,
            "and it is a day until the next try"
        );
    });
}

#[test]
fn with_no_list_on_nothing_is_looked_for() {
    run(async {
        let mut shell = FakeShell::fake();
        // Something is asked of the core, as a shell's first thing.
        assert!(lists(&mut shell).await.is_empty());
        let before = shell.wakeups();
        shell.seconds_pass(1_300).await;
        assert_eq!(
            shell.wakeups(),
            before,
            "the core was not woken for lists it has none of"
        );

        // A list is added: the look is going, a little after and every ten minutes.
        let easy = added(&mut shell, EASY).await;
        says(&mut shell, 1, fetched::What::NotChanged(true)).await;
        let before = shell.wakeups();
        shell.seconds_pass(11).await;
        assert_eq!(shell.wakeups(), before + 1);
        shell.seconds_pass(600).await;
        assert_eq!(shell.wakeups(), before + 2);
        // Turned off: the look stops at its next turn, and is not going after.
        acked(&turn(&mut shell, easy, false).await);
        shell.seconds_pass(600).await;
        let stopped = shell.wakeups();
        shell.seconds_pass(1_300).await;
        assert_eq!(shell.wakeups(), stopped);
    });
}

#[test]
fn the_lists_are_kept_across_a_start_and_in_force_at_the_next() {
    run(async {
        let folder = tempfile::tempdir().unwrap();
        let mut shell = FakeShell::live(folder.path());
        let easy = added(&mut shell, "https://lists.example.org/easy.txt").await;
        let other = added(&mut shell, "https://lists.example.net/other.txt").await;
        arrives(&mut shell, 1, EASY_TEXT, "\"v1\"").await;
        arrives(&mut shell, 2, OTHER_TEXT, "").await;
        acked(&turn(&mut shell, other, false).await);
        acked(&refresh(&mut shell, easy).await);
        let fetch = last_fetch(&shell).fetch_id;
        fails(&mut shell, fetch, "fetch.unreachable").await;
        let before = lists(&mut shell).await;
        drop(shell);

        // Started again on the same store: the lists are as they were, the
        // one that is on is in force from the start, and nothing is asked
        // for that is not due.
        let mut shell = FakeShell::live(folder.path());
        let told = shell.guard_lists_told();
        assert_eq!(
            *told.borrow(),
            [(vec![EASY_TEXT.to_owned()], String::new())]
        );
        assert_eq!(lists(&mut shell).await, before);
        assert_eq!(before[0].name, "Easy");
        assert_eq!(before[0].error, "guard.list_unreachable");
        assert!(!before[1].on);
        // The list an engine reads is handed over at the shell's first thing.
        assert_eq!(
            shell.engine.rule_lists,
            [rule_list_of(&[EASY_TEXT.to_owned()], "")]
        );
        shell.seconds_pass(11).await;
        assert!(shell.engine.fetches.is_empty());
        // Asked for again, it says what its last answer said of itself.
        acked(&refresh(&mut shell, easy).await);
        assert_eq!(last_fetch(&shell).etag, "\"v1\"");
    });
}
