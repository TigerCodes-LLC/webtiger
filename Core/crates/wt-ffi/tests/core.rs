//! The core through its C ABI, as a shell drives it.
#![allow(
    unsafe_code,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "the tests call the C ABI, and their helpers fail the test the way assertions do"
)]

mod support;

use std::time::Duration;

use prost::Message as _;
use support::{TestShell, fake_config};
use webtiger_core::{
    MAX_MESSAGE_LEN, Status, WT_GUARD_OFF, WT_GUARD_ON, WT_NAV_ALLOW, WT_NAV_CANCEL,
    WT_NAV_EXTERNAL, WT_NAV_MAIN_FRAME, WT_NAV_USER_GESTURE, WT_SECURE_FIRST_NO,
    WT_SECURE_FIRST_YES, WT_STORAGE_APART, WT_STORAGE_OWN, WT_VERDICT_ALLOW, WT_VERDICT_BLOCK,
    WtFrame, WtNavVerdict, WtNavigation, WtRequest, WtStorageVerdict, WtVerdict, wt_core_send,
    wt_core_start, wt_core_stop, wt_guard_check, wt_guard_hides, wt_guard_hides_having,
    wt_guard_on, wt_nav_check, wt_nav_clean, wt_nav_secure_first, wt_storage_check,
};
use wt_proto::v1::{
    EngineEvent, LoadState, NavigationCommitted, NavigationFinished, OpenWindow, Ping,
    SubmitAddress, Subscribe, TitleChanged, WindowTopic, core_status, engine_event, event,
    host_request, request, response, snapshot, subscribe,
};

fn ping(payload: &[u8], via_host: bool) -> request::Kind {
    request::Kind::Ping(Ping {
        payload: payload.to_vec(),
        via_host,
        panic: false,
    })
}

fn fatal_code(shell: &mut TestShell) -> String {
    match shell.next_event() {
        event::Kind::Status(status) => {
            assert_eq!(status.state(), core_status::State::Fatal);
            status.code
        }
        other => panic!("expected a status, got {other:?}"),
    }
}

fn nav(handle: u64, url: &[u8], flags: u32) -> (i32, u32) {
    let navigation = WtNavigation {
        url: url.as_ptr(),
        url_len: url.len(),
        web_view_id: 1,
        flags,
    };
    let mut verdict = WtNavVerdict { action: 99 };
    // SAFETY: both structures are live for the call, and `url` covers its length.
    let status = unsafe { wt_nav_check(handle, &raw const navigation, &raw mut verdict) };
    (status, verdict.action)
}

#[test]
fn a_core_starts_says_ready_answers_a_ping_and_stops() {
    let mut shell = TestShell::start(&fake_config());
    assert_ne!(shell.handle, 0);
    let event::Kind::Status(status) = shell.next_event() else {
        panic!("the first envelope is a status");
    };
    assert_eq!(status.state(), core_status::State::Ready);

    let response::Kind::Pong(pong) = shell.request(ping(b"hello", false)) else {
        panic!("Ping answers Pong");
    };
    assert_eq!(pong.payload, b"hello");

    assert_eq!(shell.stop(), Status::Ok as i32);
    assert_eq!(
        wt_core_stop(shell.handle),
        Status::UnknownCore as i32,
        "stopped once"
    );
    assert_eq!(shell.send_bytes(&[]), Status::UnknownCore as i32);
    assert!(
        shell.try_next(Duration::from_millis(50)).is_none(),
        "the sink is silent after stop"
    );
}

#[test]
fn a_ping_goes_round_through_the_shell() {
    let mut shell = TestShell::fake();
    let response::Kind::Pong(pong) = shell.request(ping(b"round", true)) else {
        panic!("Ping answers Pong");
    };
    assert!(pong.via_host);
    assert_eq!(pong.payload, b"round");
    assert!(matches!(
        shell.host_requests.as_slice(),
        [host_request::Kind::Ping(_)]
    ));
}

#[test]
fn a_page_loads_through_the_contract() {
    let mut shell = TestShell::fake();
    let response::Kind::WindowOpened(opened) =
        shell.request(request::Kind::OpenWindow(OpenWindow::default()))
    else {
        panic!("OpenWindow answers WindowOpened");
    };
    let response::Kind::Subscribed(subscribed) =
        shell.request(request::Kind::Subscribe(Subscribe {
            topic: Some(subscribe::Topic::Window(WindowTopic {
                window_id: opened.window_id,
            })),
        }))
    else {
        panic!("Subscribe answers Subscribed");
    };
    let answer = shell.request(request::Kind::SubmitAddress(SubmitAddress {
        tab_id: opened.tab_id,
        text: "example.com".to_owned(),
    }));
    assert!(matches!(answer, response::Kind::Ack(_)), "{answer:?}");

    let [
        host_request::Kind::WebViewCreate(create),
        host_request::Kind::WebViewLoad(load),
    ] = shell.host_requests.as_slice()
    else {
        panic!(
            "expected a create then a load, got {:?}",
            shell.host_requests
        );
    };
    assert_eq!(load.url, "https://example.com/");
    let web_view = create.web_view_id;

    // The shell's engine reports the page arriving.
    for kind in [
        engine_event::Kind::NavigationCommitted(NavigationCommitted {
            url: "https://example.com/".to_owned(),
        }),
        engine_event::Kind::TitleChanged(TitleChanged {
            title: "Example Domain".to_owned(),
        }),
        engine_event::Kind::NavigationFinished(NavigationFinished {}),
    ] {
        shell.report(EngineEvent {
            web_view_id: web_view,
            kind: Some(kind),
        });
    }
    // The last snapshot shows the finished page.
    let finished = loop {
        let event::Kind::Snapshot(snapshot) = shell.next_event() else {
            continue;
        };
        assert_eq!(snapshot.subscription_id, subscribed.subscription_id);
        let Some(snapshot::Model::Window(window)) = snapshot.model else {
            panic!("a window subscription publishes windows");
        };
        let tab = window.tab.unwrap();
        if tab.load_state() == LoadState::Idle && !tab.title.is_empty() {
            break tab;
        }
    };
    assert_eq!(finished.web_view_id, web_view);
    assert_eq!(finished.title, "Example Domain");
    assert_eq!(finished.address.unwrap().display, "example.com");
}

#[test]
fn a_refused_start_returns_no_handle_and_says_why() {
    let mut shell = TestShell::start_bytes(&[0xFF, 0xFF, 0xFF]);
    assert_eq!(shell.handle, 0);
    assert_eq!(fatal_code(&mut shell), "start.bad_config");

    let mut config = fake_config();
    config.contract_major += 1;
    let mut shell = TestShell::start(&config);
    assert_eq!(shell.handle, 0);
    assert_eq!(fatal_code(&mut shell), "start.contract_major");

    let mut config = fake_config();
    config.engines.clear();
    let mut shell = TestShell::start(&config);
    assert_eq!(shell.handle, 0);
    assert_eq!(fatal_code(&mut shell), "start.no_engine");
}

#[test]
fn a_start_without_a_sink_or_with_a_null_config_is_refused() {
    let config = fake_config().encode_to_vec();
    // SAFETY: the slice is live; there is no sink to call.
    let handle =
        unsafe { wt_core_start(config.as_ptr(), config.len(), None, std::ptr::null_mut()) };
    assert_eq!(handle, 0);

    // NULL with a length: refused without being read. NULL with no length is
    // an empty configuration, which has no contract version.
    extern "C" fn quiet(_: *mut std::ffi::c_void, _: *const u8, _: usize) {}
    // SAFETY: the pointer is NULL and is not read.
    let handle = unsafe { wt_core_start(std::ptr::null(), 12, Some(quiet), std::ptr::null_mut()) };
    assert_eq!(handle, 0);
    // SAFETY: as above.
    let handle = unsafe { wt_core_start(std::ptr::null(), 0, Some(quiet), std::ptr::null_mut()) };
    assert_eq!(handle, 0);
}

#[test]
fn bad_sends_are_refused_with_a_status() {
    let shell = TestShell::fake();
    assert_eq!(
        shell.send_bytes(&[0xFF, 0xFF, 0xFF]),
        Status::Malformed as i32
    );
    // SAFETY: NULL with a length is refused without being read.
    let status = unsafe { wt_core_send(shell.handle, std::ptr::null(), 8) };
    assert_eq!(status, Status::NullArgument as i32);
    let huge = vec![0u8; MAX_MESSAGE_LEN + 1];
    assert_eq!(shell.send_bytes(&huge), Status::TooLarge as i32);
    // SAFETY: an empty slice.
    let status = unsafe { wt_core_send(9_999_999, [].as_ptr(), 0) };
    assert_eq!(status, Status::UnknownCore as i32);
    // An empty envelope is well-formed, and ignored.
    assert_eq!(shell.send_bytes(&[]), Status::Ok as i32);
}

#[test]
fn a_panic_inside_the_core_is_an_answer_not_a_crash() {
    let mut shell = TestShell::fake();
    let answer = shell.request(request::Kind::Ping(Ping {
        payload: Vec::new(),
        via_host: false,
        panic: true,
    }));
    let response::Kind::Error(error) = answer else {
        panic!("expected an error, got {answer:?}");
    };
    assert_eq!(error.code, "core.panic");
    assert!(matches!(
        shell.request(ping(b"alive", false)),
        response::Kind::Pong(_)
    ));
}

#[test]
fn stopping_drops_requests_that_wait_on_the_shell() {
    let mut shell = TestShell::fake();
    shell.answer_host = false;
    shell.send(ping(b"never answered", true));
    // The host request arrives; the shell never answers it.
    let waiting = shell.try_next(support::PATIENCE).expect("the host request");
    assert_ne!(waiting.id, 0);
    assert_eq!(shell.stop(), Status::Ok as i32);
    assert!(shell.try_next(Duration::from_millis(50)).is_none());
}

#[test]
fn stop_from_inside_the_sink_is_refused() {
    use std::sync::atomic::{AtomicI32, AtomicU64, Ordering};
    static HANDLE: AtomicU64 = AtomicU64::new(0);
    static SEEN: AtomicI32 = AtomicI32::new(-1);
    extern "C" fn stopping_sink(_: *mut std::ffi::c_void, _: *const u8, _: usize) {
        let handle = HANDLE.load(Ordering::SeqCst);
        if handle != 0 && SEEN.load(Ordering::SeqCst) == -1 {
            SEEN.store(wt_core_stop(handle), Ordering::SeqCst);
        }
    }
    let config = fake_config().encode_to_vec();
    // SAFETY: the slice is live; the sink is a static function with no context.
    let handle = unsafe {
        wt_core_start(
            config.as_ptr(),
            config.len(),
            Some(stopping_sink),
            std::ptr::null_mut(),
        )
    };
    assert_ne!(handle, 0);
    HANDLE.store(handle, Ordering::SeqCst);
    let request = wt_proto::v1::Envelope {
        id: 1,
        body: Some(wt_proto::v1::envelope::Body::Request(
            wt_proto::v1::Request {
                kind: Some(ping(b"x", false)),
            },
        )),
    }
    .encode_to_vec();
    // SAFETY: the slice is live.
    assert_eq!(
        unsafe { wt_core_send(handle, request.as_ptr(), request.len()) },
        0
    );
    for _ in 0..200 {
        if SEEN.load(Ordering::SeqCst) != -1 {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    assert_eq!(SEEN.load(Ordering::SeqCst), Status::WrongThread as i32);
    assert_eq!(
        wt_core_stop(handle),
        Status::Ok as i32,
        "and it still stops from outside"
    );
}

#[test]
fn many_requests_from_many_threads_are_all_answered() {
    let shell = TestShell::fake();
    let handle = shell.handle;
    let senders: Vec<_> = (0..8u64)
        .map(|thread| {
            std::thread::spawn(move || {
                for index in 0..250u64 {
                    let envelope = wt_proto::v1::Envelope {
                        id: 1_000 + thread * 1_000 + index,
                        body: Some(wt_proto::v1::envelope::Body::Request(
                            wt_proto::v1::Request {
                                kind: Some(ping(&index.to_le_bytes(), false)),
                            },
                        )),
                    }
                    .encode_to_vec();
                    // SAFETY: the slice is live.
                    let status = unsafe { wt_core_send(handle, envelope.as_ptr(), envelope.len()) };
                    assert_eq!(status, 0);
                }
            })
        })
        .collect();
    for sender in senders {
        sender.join().unwrap();
    }
    let mut answered = std::collections::BTreeSet::new();
    while answered.len() < 2_000 {
        let envelope = shell
            .try_next(support::PATIENCE)
            .expect("every ping is answered");
        if let Some(wt_proto::v1::envelope::Body::Response(_)) = envelope.body {
            assert!(
                answered.insert(envelope.id),
                "answered twice: {}",
                envelope.id
            );
        }
    }
}

#[test]
fn the_navigation_policy_answers_on_the_callers_thread() {
    let shell = TestShell::fake();
    let main = WT_NAV_MAIN_FRAME;
    assert_eq!(
        nav(shell.handle, b"https://example.com/", main),
        (0, WT_NAV_ALLOW)
    );
    assert_eq!(
        nav(shell.handle, b"http://example.com/", 0),
        (0, WT_NAV_ALLOW)
    );
    assert_eq!(nav(shell.handle, b"about:blank", main), (0, WT_NAV_ALLOW));
    assert_eq!(
        nav(shell.handle, b"javascript:alert(1)", main),
        (0, WT_NAV_CANCEL)
    );
    assert_eq!(
        nav(shell.handle, b"file:///etc/passwd", main),
        (0, WT_NAV_CANCEL)
    );
    assert_eq!(
        nav(shell.handle, b"data:text/html,x", main),
        (0, WT_NAV_CANCEL)
    );
    assert_eq!(nav(shell.handle, b"data:text/html,x", 0), (0, WT_NAV_ALLOW));
    assert_eq!(
        nav(shell.handle, b"mailto:ada@example.com", main),
        (0, WT_NAV_EXTERNAL)
    );
    assert_eq!(nav(shell.handle, b"", main), (0, WT_NAV_CANCEL));
}

#[test]
fn the_navigation_policy_fails_closed() {
    let shell = TestShell::fake();
    // Not UTF-8.
    assert_eq!(
        nav(shell.handle, &[b'h', b't', 0xFF, 0xFE], WT_NAV_MAIN_FRAME),
        (Status::BadArgument as i32, WT_NAV_CANCEL)
    );
    // No such core.
    assert_eq!(
        nav(9_999_999, b"https://example.com/", WT_NAV_MAIN_FRAME),
        (Status::UnknownCore as i32, WT_NAV_CANCEL)
    );
    assert_eq!(
        nav(0, b"https://example.com/", WT_NAV_MAIN_FRAME),
        (Status::UnknownCore as i32, WT_NAV_CANCEL)
    );
    // NULL arguments.
    let mut verdict = WtNavVerdict { action: 99 };
    // SAFETY: NULL is refused without being read; the verdict is live.
    let status = unsafe { wt_nav_check(shell.handle, std::ptr::null(), &raw mut verdict) };
    assert_eq!(
        (status, verdict.action),
        (Status::NullArgument as i32, WT_NAV_CANCEL)
    );
    let navigation = WtNavigation {
        url: std::ptr::null(),
        url_len: 5,
        web_view_id: 1,
        flags: 0,
    };
    // SAFETY: the structure is live; its NULL address is refused unread.
    let status = unsafe { wt_nav_check(shell.handle, &raw const navigation, &raw mut verdict) };
    assert_eq!(
        (status, verdict.action),
        (Status::BadArgument as i32, WT_NAV_CANCEL)
    );
    // SAFETY: a NULL verdict is refused before anything is written.
    let status = unsafe { wt_nav_check(shell.handle, &raw const navigation, std::ptr::null_mut()) };
    assert_eq!(status, Status::NullArgument as i32);
}

#[test]
fn a_stopped_core_answers_no_fast_path_call() {
    let mut shell = TestShell::fake();
    let handle = shell.handle;
    assert_eq!(nav(handle, b"https://example.com/", 0).0, 0);
    assert_eq!(pressed(handle, 1, TAILED, PAGE), (0, CLEAN.to_owned()));
    shell.stop();
    assert_eq!(
        nav(handle, b"https://example.com/", 0),
        (Status::UnknownCore as i32, WT_NAV_CANCEL)
    );
    // A pressed link is then as it is written.
    assert_eq!(
        pressed(handle, 1, TAILED, PAGE),
        (Status::UnknownCore as i32, String::new())
    );
}

#[test]
fn guard_with_no_rules_allows_everything_and_fails_open() {
    let shell = TestShell::fake();
    let url = b"https://tracker.example/pixel.gif";
    let source = b"https://example.com/";
    let request = WtRequest {
        url: url.as_ptr(),
        url_len: url.len(),
        source_url: source.as_ptr(),
        source_url_len: source.len(),
        web_view_id: 1,
        resource_type: 5,
    };
    let mut verdict = WtVerdict {
        action: WT_VERDICT_BLOCK,
    };
    // SAFETY: both structures are live, and each address covers its length.
    let status = unsafe { wt_guard_check(shell.handle, &raw const request, &raw mut verdict) };
    assert_eq!((status, verdict.action), (0, WT_VERDICT_ALLOW));

    let mut verdict = WtVerdict {
        action: WT_VERDICT_BLOCK,
    };
    // SAFETY: as above; there is no such core.
    let status = unsafe { wt_guard_check(9_999_999, &raw const request, &raw mut verdict) };
    assert_eq!(
        (status, verdict.action),
        (Status::UnknownCore as i32, WT_VERDICT_ALLOW),
        "a blocker that fails must not break the page"
    );
    let mut verdict = WtVerdict {
        action: WT_VERDICT_BLOCK,
    };
    // SAFETY: NULL is refused without being read.
    let status = unsafe { wt_guard_check(shell.handle, std::ptr::null(), &raw mut verdict) };
    assert_eq!(
        (status, verdict.action),
        (Status::NullArgument as i32, WT_VERDICT_ALLOW)
    );
}

/// Guard's answer for a request, through the C function: the status, and
/// the verdict written.
fn guard(handle: u64, url: &[u8], source: &[u8], resource_type: u32) -> (i32, u32) {
    let request = WtRequest {
        url: url.as_ptr(),
        url_len: url.len(),
        source_url: source.as_ptr(),
        source_url_len: source.len(),
        web_view_id: 1,
        resource_type,
    };
    let mut verdict = WtVerdict {
        action: WT_VERDICT_BLOCK,
    };
    // SAFETY: both structures are live, and each address covers its length.
    let status = unsafe { wt_guard_check(handle, &raw const request, &raw mut verdict) };
    (status, verdict.action)
}

/// A core in fake mode whose suite gave Guard these rules (064).
fn with_rules(rules: &str) -> TestShell {
    let mut config = fake_config();
    config.fake = Some(wt_proto::v1::FakeOptions {
        guard_rules: rules.to_owned(),
        ..wt_proto::v1::FakeOptions::default()
    });
    TestShell::start(&config)
}

const PAGE: &[u8] = b"https://news.example.com/story";
const RULES: &str = "||ads.tracker.example.net^\n@@||ads.tracker.example.net/consent.js$script\n||metrics.example.org^$script,third-party\n";
const SCRIPT: u32 = 3;
const IMAGE: u32 = 5;
const DOCUMENT: u32 = 1;

#[test]
fn guard_answers_by_a_suites_rules_and_each_core_by_its_own() {
    let mut ruled = with_rules(RULES);
    let plain = TestShell::fake();
    let blocked = (0, WT_VERDICT_BLOCK);
    let allowed = (0, WT_VERDICT_ALLOW);

    // By the rules: a blocked host, whatever it is for; an exception; a rule for scripts
    // of another site alone; and what no rule names.
    let show = b"https://ads.tracker.example.net/show.js";
    assert_eq!(guard(ruled.handle, show, PAGE, SCRIPT), blocked);
    assert_eq!(
        guard(
            ruled.handle,
            b"https://ads.tracker.example.net/pixel.gif",
            PAGE,
            IMAGE
        ),
        blocked
    );
    assert_eq!(
        guard(
            ruled.handle,
            b"https://ads.tracker.example.net/consent.js",
            PAGE,
            SCRIPT
        ),
        allowed
    );
    assert_eq!(
        guard(
            ruled.handle,
            b"https://metrics.example.org/collect.js",
            PAGE,
            SCRIPT
        ),
        blocked
    );
    assert_eq!(
        guard(
            ruled.handle,
            b"https://metrics.example.org/collect.js",
            PAGE,
            IMAGE
        ),
        allowed
    );
    assert_eq!(
        guard(
            ruled.handle,
            b"https://metrics.example.org/collect.js",
            b"https://www.example.org/",
            SCRIPT
        ),
        allowed,
        "its own site's script"
    );
    assert_eq!(
        guard(
            ruled.handle,
            b"https://cdn.example.org/app.js",
            PAGE,
            SCRIPT
        ),
        allowed
    );
    // The top frame's own document is allowed whatever the rules; a kind this core has
    // not heard of is asked about as one it cannot name.
    assert_eq!(
        guard(
            ruled.handle,
            b"https://ads.tracker.example.net/landing",
            PAGE,
            DOCUMENT
        ),
        allowed
    );
    assert_eq!(guard(ruled.handle, show, PAGE, 99), blocked);
    // What is no address is allowed, and so is what is not text: a blocker that cannot
    // make sense of a request must not break the page.
    assert_eq!(
        guard(ruled.handle, b"not an address", PAGE, SCRIPT),
        allowed
    );
    assert_eq!(
        guard(ruled.handle, &[0xff, 0xfe, 0xfd], PAGE, SCRIPT),
        (Status::BadArgument as i32, WT_VERDICT_ALLOW)
    );
    // A page that is no address is nobody's site: what it asks for is the third party's.
    assert_eq!(
        guard(
            ruled.handle,
            b"https://metrics.example.org/collect.js",
            b"",
            SCRIPT
        ),
        blocked
    );

    // Another core, with no rules, allows the same: each core has its own blocker.
    assert_eq!(guard(plain.handle, show, PAGE, SCRIPT), allowed);

    // A core that has stopped answers nothing, and the request is allowed.
    let handle = ruled.handle;
    ruled.stop();
    assert_eq!(
        guard(handle, show, PAGE, SCRIPT),
        (Status::UnknownCore as i32, WT_VERDICT_ALLOW)
    );
}

#[test]
fn guard_has_a_suites_rules_in_fake_mode_alone() {
    // Outside fake mode a suite's rules are nothing: a person's own app is not given
    // rules by what started it.
    let folder = tempfile::tempdir().unwrap();
    let mut config = fake_config();
    config.test_mode = wt_proto::v1::TestMode::Live as i32;
    config.data_dir = folder.path().to_str().unwrap().to_owned();
    config.fake = Some(wt_proto::v1::FakeOptions {
        guard_rules: RULES.to_owned(),
        ..wt_proto::v1::FakeOptions::default()
    });
    let shell = TestShell::start(&config);
    assert_eq!(
        guard(
            shell.handle,
            b"https://ads.tracker.example.net/show.js",
            PAGE,
            SCRIPT
        ),
        (0, WT_VERDICT_ALLOW)
    );
}

#[test]
fn guard_is_asked_from_many_threads_at_once() {
    let shell = with_rules(RULES);
    let handle = shell.handle;
    let threads: Vec<_> = (0..8)
        .map(|thread| {
            std::thread::spawn(move || {
                let mut wrong = 0;
                for round in 0..2_000 {
                    let (url, expected): (String, u32) = if (round + thread) % 2 == 0 {
                        (
                            format!("https://ads.tracker.example.net/show.js?n={round}"),
                            WT_VERDICT_BLOCK,
                        )
                    } else {
                        (
                            format!("https://cdn{round}.example.org/app.js"),
                            WT_VERDICT_ALLOW,
                        )
                    };
                    if guard(handle, url.as_bytes(), PAGE, SCRIPT) != (0, expected) {
                        wrong += 1;
                    }
                }
                wrong
            })
        })
        .collect();
    for thread in threads {
        assert_eq!(thread.join().unwrap(), 0);
    }
}

/// Sets a person's own rules for Guard (066), through the contract.
fn set_rules(shell: &mut TestShell, text: &str) {
    let answer = shell.request(request::Kind::SetGuardRules(wt_proto::v1::SetGuardRules {
        text: text.to_owned(),
    }));
    assert!(matches!(answer, response::Kind::Ack(_)), "{answer:?}");
}

#[test]
fn a_persons_rules_are_in_force_the_moment_they_are_set_and_after_a_start() {
    let folder = tempfile::tempdir().unwrap();
    let mut config = fake_config();
    config.test_mode = wt_proto::v1::TestMode::Live as i32;
    config.data_dir = folder.path().to_str().unwrap().to_owned();
    let show = b"https://ads.tracker.example.net/show.js";
    let blocked = (0, WT_VERDICT_BLOCK);
    let allowed = (0, WT_VERDICT_ALLOW);

    let mut shell = TestShell::start(&config);
    assert_eq!(
        guard(shell.handle, show, PAGE, SCRIPT),
        allowed,
        "no rules yet"
    );
    // Set: the very next thing asked is decided by them. Nothing was started again.
    set_rules(&mut shell, RULES);
    assert_eq!(guard(shell.handle, show, PAGE, SCRIPT), blocked);
    assert_eq!(
        guard(
            shell.handle,
            b"https://ads.tracker.example.net/consent.js",
            PAGE,
            SCRIPT
        ),
        allowed,
        "the exception among them"
    );
    // Other rules in their place: what the first blocked is allowed, and the new holds.
    set_rules(&mut shell, "||other.example.net^");
    assert_eq!(guard(shell.handle, show, PAGE, SCRIPT), allowed);
    assert_eq!(
        guard(
            shell.handle,
            b"https://other.example.net/a.js",
            PAGE,
            SCRIPT
        ),
        blocked
    );
    // Taken away: everything is allowed again.
    set_rules(&mut shell, "");
    assert_eq!(
        guard(
            shell.handle,
            b"https://other.example.net/a.js",
            PAGE,
            SCRIPT
        ),
        allowed
    );

    // Set, and the core stopped and started: they are in force with nothing asked.
    set_rules(&mut shell, RULES);
    shell.stop();
    let shell = TestShell::start(&config);
    assert_eq!(guard(shell.handle, show, PAGE, SCRIPT), blocked);
}

#[test]
fn a_rule_that_names_where_a_request_goes_stops_no_core_as_it_is_set_or_at_a_start() {
    // Such a rule is weighed, as it is read, by whose site a name is. The
    // blocker that was not told whose answer to ask for stopped the core's
    // thread there: as the rules were set, and then at every start after,
    // since the rules are kept.
    let folder = tempfile::tempdir().unwrap();
    let mut config = fake_config();
    config.test_mode = wt_proto::v1::TestMode::Live as i32;
    config.data_dir = folder.path().to_str().unwrap().to_owned();
    let to = b"https://tracker.example.net/a.js";
    let elsewhere = b"https://elsewhere.example.net/a.js";
    let blocked = (0, WT_VERDICT_BLOCK);
    let allowed = (0, WT_VERDICT_ALLOW);

    let mut shell = TestShell::start(&config);
    set_rules(
        &mut shell,
        "*$script,to=tracker.example.net\n/ads/*$to=com\n||other.example.net^",
    );
    assert_eq!(guard(shell.handle, to, PAGE, SCRIPT), blocked);
    assert_eq!(guard(shell.handle, elsewhere, PAGE, SCRIPT), allowed);
    // The core goes on: it answers, and other rules take their place.
    set_rules(&mut shell, "||other.example.net^$to=other.example.net");
    assert_eq!(guard(shell.handle, to, PAGE, SCRIPT), allowed);
    assert_eq!(
        guard(
            shell.handle,
            b"https://other.example.net/a.js",
            PAGE,
            SCRIPT
        ),
        blocked
    );

    set_rules(&mut shell, "*$script,to=tracker.example.net");
    shell.stop();
    let shell = TestShell::start(&config);
    assert_eq!(guard(shell.handle, to, PAGE, SCRIPT), blocked);
    assert_eq!(guard(shell.handle, elsewhere, PAGE, SCRIPT), allowed);
}

/// How many threads ask the fast path at once, in its tests while what the
/// core holds changes.
const ASKERS: usize = 8;

/// Threads that ask the fast path one question again and again while a test
/// changes what the core holds, each answer counted by its kind. `ask` gives
/// each thread its own way of asking, which numbers an answer's kind, below
/// `kinds`, or says `None` for an answer that is wrong (an error, or part of
/// one answer and part of another). Every thread has asked once by the time
/// `start` returns, and `see` holds the test until a thread has had an
/// answer of a kind: nothing counts on a busy machine giving the threads
/// time. They stop when the test is done with them, or fails.
struct Askers {
    stop: std::sync::Arc<std::sync::atomic::AtomicBool>,
    /// One count for each kind, and the last for the answers that are wrong.
    counts: std::sync::Arc<Vec<std::sync::atomic::AtomicUsize>>,
    threads: Vec<std::thread::JoinHandle<()>>,
}

impl Askers {
    fn start<A, F>(kinds: usize, ask: F) -> Askers
    where
        F: Fn() -> A + Send + Sync + 'static,
        A: FnMut() -> Option<usize>,
    {
        use std::sync::Arc;
        use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
        let ask = Arc::new(ask);
        let stop = Arc::new(AtomicBool::new(false));
        let counts: Arc<Vec<AtomicUsize>> =
            Arc::new((0..=kinds).map(|_| AtomicUsize::new(0)).collect());
        let ready = Arc::new(AtomicUsize::new(0));
        let threads = (0..ASKERS)
            .map(|_| {
                let (ask, stop, counts, ready) = (
                    Arc::clone(&ask),
                    Arc::clone(&stop),
                    Arc::clone(&counts),
                    Arc::clone(&ready),
                );
                std::thread::spawn(move || {
                    let mut ask = ask();
                    let mut count = || {
                        let kind = ask().unwrap_or(kinds);
                        counts[kind].fetch_add(1, Ordering::Relaxed);
                    };
                    count();
                    ready.fetch_add(1, Ordering::Relaxed);
                    while !stop.load(Ordering::Relaxed) {
                        count();
                    }
                })
            })
            .collect();
        let askers = Askers {
            stop,
            counts,
            threads,
        };
        let deadline = std::time::Instant::now() + support::PATIENCE;
        while ready.load(Ordering::Relaxed) < ASKERS {
            assert!(
                std::time::Instant::now() < deadline,
                "the threads did not all ask"
            );
            std::thread::yield_now();
        }
        askers
    }

    /// How many answers of a kind there have been.
    fn count(&self, kind: usize) -> usize {
        self.counts[kind].load(std::sync::atomic::Ordering::Relaxed)
    }

    /// Holds the test until a thread has had an answer of this kind since
    /// it was called.
    fn see(&self, kind: usize) {
        let before = self.count(kind);
        let deadline = std::time::Instant::now() + support::PATIENCE;
        while self.count(kind) == before {
            assert!(
                std::time::Instant::now() < deadline,
                "no thread had an answer of kind {kind}"
            );
            std::thread::yield_now();
        }
    }

    /// Stops the threads: how many answers of each kind there were, and
    /// how many were wrong.
    fn stop(mut self) -> (Vec<usize>, usize) {
        self.stop.store(true, std::sync::atomic::Ordering::Relaxed);
        for thread in std::mem::take(&mut self.threads) {
            thread.join().unwrap();
        }
        let mut counts: Vec<usize> = self
            .counts
            .iter()
            .map(|count| count.load(std::sync::atomic::Ordering::Relaxed))
            .collect();
        let wrong = counts.pop().unwrap_or_default();
        (counts, wrong)
    }
}

impl Drop for Askers {
    fn drop(&mut self) {
        self.stop.store(true, std::sync::atomic::Ordering::Relaxed);
    }
}

#[test]
fn guard_is_asked_from_many_threads_while_its_rules_change() {
    const BLOCKED: usize = 0;
    const ALLOWED: usize = 1;
    let mut shell = with_rules(RULES);
    let handle = shell.handle;
    // Each answer is the old rules' or the new: never an error, and never
    // anything else. And what no rule ever names is allowed under both.
    let askers = Askers::start(2, move || {
        move || {
            if guard(handle, b"https://cdn.example.org/app.js", PAGE, SCRIPT)
                != (0, WT_VERDICT_ALLOW)
            {
                return None;
            }
            match guard(
                handle,
                b"https://ads.tracker.example.net/show.js",
                PAGE,
                SCRIPT,
            ) {
                (0, WT_VERDICT_BLOCK) => Some(BLOCKED),
                (0, WT_VERDICT_ALLOW) => Some(ALLOWED),
                _ => None,
            }
        }
    });
    for turn in 0..150 {
        set_rules(&mut shell, "");
        // The first turn each way is held until a thread has seen it.
        if turn == 0 {
            askers.see(ALLOWED);
        }
        set_rules(&mut shell, RULES);
        if turn == 0 {
            askers.see(BLOCKED);
        }
    }
    let (counts, wrong) = askers.stop();
    assert_eq!(wrong, 0);
    assert!(
        counts[BLOCKED] > 0 && counts[ALLOWED] > 0,
        "both rules were seen: {counts:?}"
    );
    // The last rules set are the ones in force.
    assert_eq!(
        guard(
            handle,
            b"https://ads.tracker.example.net/show.js",
            PAGE,
            SCRIPT
        ),
        (0, WT_VERDICT_BLOCK)
    );
}

/// Guard's answer for a request a page makes in a web view, through the C
/// function: the status, and the verdict written.
fn guard_in(handle: u64, web_view: u64, url: &[u8], source: &[u8]) -> (i32, u32) {
    let request = WtRequest {
        url: url.as_ptr(),
        url_len: url.len(),
        source_url: source.as_ptr(),
        source_url_len: source.len(),
        web_view_id: web_view,
        resource_type: SCRIPT,
    };
    let mut verdict = WtVerdict {
        action: WT_VERDICT_ALLOW,
    };
    // SAFETY: both structures are live, and each address covers its length.
    let status = unsafe { wt_guard_check(handle, &raw const request, &raw mut verdict) };
    (status, verdict.action)
}

/// Sets one of Guard's switches (067), through the contract.
fn set_guard(
    shell: &mut TestShell,
    of: wt_proto::v1::set_guard::Of,
    switch: wt_proto::v1::GuardSwitch,
) {
    let answer = shell.request(request::Kind::SetGuard(wt_proto::v1::SetGuard {
        of: Some(of),
        switch: switch.into(),
    }));
    assert!(matches!(answer, response::Kind::Ack(_)), "{answer:?}");
}

/// A core, a window, and a tab whose page of the news site has arrived in a
/// web view: the tab, its web view, and the Space the window shows.
fn a_page_in_a_web_view(shell: &mut TestShell) -> (u64, u64, u64) {
    let response::Kind::WindowOpened(opened) =
        shell.request(request::Kind::OpenWindow(OpenWindow::default()))
    else {
        panic!("OpenWindow answers WindowOpened");
    };
    let response::Kind::Subscribed(_) = shell.request(request::Kind::Subscribe(Subscribe {
        topic: Some(subscribe::Topic::Window(WindowTopic {
            window_id: opened.window_id,
        })),
    })) else {
        panic!("Subscribe answers Subscribed");
    };
    let answer = shell.request(request::Kind::SubmitAddress(SubmitAddress {
        tab_id: opened.tab_id,
        text: "https://news.example.com/story".to_owned(),
    }));
    assert!(matches!(answer, response::Kind::Ack(_)), "{answer:?}");
    let web_view = shell
        .host_requests
        .iter()
        .find_map(|request| match request {
            host_request::Kind::WebViewCreate(create) => Some(create.web_view_id),
            _ => None,
        })
        .expect("a web view was asked for");
    for kind in [
        engine_event::Kind::NavigationCommitted(NavigationCommitted {
            url: "https://news.example.com/story".to_owned(),
        }),
        engine_event::Kind::NavigationFinished(NavigationFinished {}),
    ] {
        shell.report(EngineEvent {
            web_view_id: web_view,
            kind: Some(kind),
        });
    }
    // The window is told its page has arrived, and which Space it shows.
    let space = loop {
        let event::Kind::Snapshot(snapshot) = shell.next_event() else {
            continue;
        };
        let Some(snapshot::Model::Window(window)) = snapshot.model else {
            continue;
        };
        if window
            .tab
            .is_some_and(|tab| tab.load_state() == LoadState::Idle && tab.address.is_some())
        {
            break window.space_id;
        }
    };
    (opened.tab_id, web_view, space)
}

/// Guard's decision for a request of the page a web view shows, for a thing
/// of a kind, as the fast path answers it: its status and the verdict.
fn guard_of_kind(
    handle: u64,
    web_view: u64,
    url: &[u8],
    source: &[u8],
    resource_type: u32,
) -> (i32, u32) {
    let request = WtRequest {
        url: url.as_ptr(),
        url_len: url.len(),
        source_url: source.as_ptr(),
        source_url_len: source.len(),
        web_view_id: web_view,
        resource_type,
    };
    let mut verdict = WtVerdict {
        action: WT_VERDICT_BLOCK,
    };
    // SAFETY: both structures are live, and each address covers its length.
    let status = unsafe { wt_guard_check(handle, &raw const request, &raw mut verdict) };
    (status, verdict.action)
}

/// What Guard refused for the page a tab shows (083), as the core answers a
/// shell that asks: whether it is known, and how many.
fn refused_said(shell: &mut TestShell, tab: u64) -> (bool, u32) {
    match shell.request(request::Kind::QueryGuardRefused(
        wt_proto::v1::QueryGuardRefused { tab_id: tab },
    )) {
        response::Kind::GuardRefused(said) => (said.known, said.count),
        other => panic!("QueryGuardRefused answers GuardRefused: {other:?}"),
    }
}

/// A core whose engine asks about each request a page makes, as the System
/// WebView's adapter does.
fn asking_about_each_request() -> TestShell {
    let mut config = fake_config();
    config.engines[0].kind = wt_proto::v1::EngineKind::Chromium as i32;
    TestShell::start(&config)
}

#[test]
fn what_guard_refuses_is_counted_for_a_page_from_its_own_document_to_the_next() {
    use wt_proto::v1::GuardSwitch::{Off, On, Unspecified};
    use wt_proto::v1::set_guard::Of;
    let mut shell = asking_about_each_request();
    let (tab, web_view, space) = a_page_in_a_web_view(&mut shell);
    let handle = shell.handle;
    let show = b"https://ads.tracker.example.net/show.js";
    let frame = b"https://ads.tracker.example.net/frame.html";
    let other = b"https://www.example.org/x.js";
    let blocked = (0, WT_VERDICT_BLOCK);
    let allowed = (0, WT_VERDICT_ALLOW);

    // With no rules nothing is refused: known, and nought.
    assert_eq!(guard_of_kind(handle, web_view, show, PAGE, SCRIPT), allowed);
    assert_eq!(refused_said(&mut shell, tab), (true, 0));

    // Rules: what is refused is counted, each time, whatever it is for; what
    // is allowed is not.
    set_rules(&mut shell, "||ads.tracker.example.net^\n");
    for _ in 0..3 {
        assert_eq!(guard_of_kind(handle, web_view, show, PAGE, SCRIPT), blocked);
    }
    assert_eq!(guard_of_kind(handle, web_view, frame, PAGE, 2), blocked);
    assert_eq!(
        guard_of_kind(handle, web_view, other, PAGE, SCRIPT),
        allowed
    );
    assert_eq!(refused_said(&mut shell, tab), (true, 4));
    // What is refused in another web view is not this page's.
    assert_eq!(
        guard_of_kind(handle, web_view + 500, show, PAGE, SCRIPT),
        blocked
    );
    assert_eq!(refused_said(&mut shell, tab), (true, 4));

    // The page's own document is asked for again (it is loaded again, or come
    // back to): never refused, and the count begins again with it. A frame's
    // document begins nothing.
    assert_eq!(
        guard_of_kind(handle, web_view, PAGE, PAGE, DOCUMENT),
        allowed
    );
    assert_eq!(refused_said(&mut shell, tab), (true, 0));
    assert_eq!(guard_of_kind(handle, web_view, show, PAGE, SCRIPT), blocked);
    assert_eq!(guard_of_kind(handle, web_view, other, PAGE, 2), allowed);
    assert_eq!(refused_said(&mut shell, tab), (true, 1));
    // The document of a page in another web view begins nothing here.
    assert_eq!(
        guard_of_kind(handle, web_view + 500, PAGE, PAGE, DOCUMENT),
        allowed
    );
    assert_eq!(refused_said(&mut shell, tab), (true, 1));

    // Guard off for the site: nothing is refused, nothing is counted, and
    // nothing is said to be known. On again by the site saying nothing: what
    // was counted is as it was (the page that is loaded again for the switch
    // asks for its document, and begins again).
    set_guard(&mut shell, Of::TabId(tab), Off);
    assert_eq!(guard_of_kind(handle, web_view, show, PAGE, SCRIPT), allowed);
    assert_eq!(refused_said(&mut shell, tab), (false, 0));
    set_guard(&mut shell, Of::TabId(tab), Unspecified);
    assert_eq!(refused_said(&mut shell, tab), (true, 1));
    // Off for the Space, and off everywhere: the same.
    set_guard(&mut shell, Of::SpaceId(space), Off);
    assert_eq!(refused_said(&mut shell, tab), (false, 0));
    set_guard(&mut shell, Of::SpaceId(space), Unspecified);
    set_guard(&mut shell, Of::Everywhere(true), Off);
    assert_eq!(refused_said(&mut shell, tab), (false, 0));
    set_guard(&mut shell, Of::Everywhere(true), On);
    assert_eq!(guard_of_kind(handle, web_view, show, PAGE, SCRIPT), blocked);
    assert_eq!(refused_said(&mut shell, tab), (true, 2));

    // A tab there is none of has nothing known of it.
    assert_eq!(refused_said(&mut shell, tab + 999), (false, 0));
}

#[test]
fn what_a_shell_with_a_list_asks_about_is_counted_and_nothing_is_known_of_a_tab_with_no_page() {
    // An engine that reads the rules as a list (WebKit) asks about no request
    // by itself, and tells nobody what it refused. Its shell asks about what
    // it heard was not fetched, and about a page's own document as it
    // commits: those are counted, as on any engine (the owner's choice of
    // 2026-11-30), and what it does not ask about is not.
    let mut shell = TestShell::fake();
    let (tab, web_view, _) = a_page_in_a_web_view(&mut shell);
    set_rules(&mut shell, "||ads.tracker.example.net^\n");
    let show = b"https://ads.tracker.example.net/show.js";
    assert_eq!(refused_said(&mut shell, tab), (true, 0));
    assert_eq!(
        guard_of_kind(shell.handle, web_view, show, PAGE, SCRIPT),
        (0, WT_VERDICT_BLOCK)
    );
    assert_eq!(refused_said(&mut shell, tab), (true, 1));
    assert_eq!(
        guard_of_kind(shell.handle, web_view, PAGE, PAGE, DOCUMENT),
        (0, WT_VERDICT_ALLOW)
    );
    assert_eq!(refused_said(&mut shell, tab), (true, 0));

    // An engine that asks: a tab that shows no page yet has nothing known of
    // it; once its page has arrived, it has.
    let mut shell = asking_about_each_request();
    let response::Kind::WindowOpened(opened) =
        shell.request(request::Kind::OpenWindow(OpenWindow::default()))
    else {
        panic!("OpenWindow answers WindowOpened");
    };
    assert_eq!(refused_said(&mut shell, opened.tab_id), (false, 0));
    // Nor has one whose first page is on its way: it has a web view, and
    // shows no page yet.
    let answer = shell.request(request::Kind::SubmitAddress(SubmitAddress {
        tab_id: opened.tab_id,
        text: "https://news.example.com/story".to_owned(),
    }));
    assert!(matches!(answer, response::Kind::Ack(_)), "{answer:?}");
    let web_view = shell
        .host_requests
        .iter()
        .find_map(|request| match request {
            host_request::Kind::WebViewCreate(create) => Some(create.web_view_id),
            _ => None,
        })
        .expect("a web view was asked for");
    assert_eq!(refused_said(&mut shell, opened.tab_id), (false, 0));
    shell.report(EngineEvent {
        web_view_id: web_view,
        kind: Some(engine_event::Kind::NavigationCommitted(
            NavigationCommitted {
                url: "https://news.example.com/story".to_owned(),
            },
        )),
    });
    assert_eq!(refused_said(&mut shell, opened.tab_id), (true, 0));
}

#[test]
fn a_web_view_that_has_gone_gives_its_count_up_for_another() {
    let mut shell = asking_about_each_request();
    let (first, _, _) = a_page_in_a_web_view(&mut shell);
    set_rules(&mut shell, "||ads.tracker.example.net^\n");
    let handle = shell.handle;
    let show = b"https://ads.tracker.example.net/show.js";
    let window = {
        let response::Kind::WindowOpened(opened) =
            shell.request(request::Kind::OpenWindow(OpenWindow::default()))
        else {
            panic!("OpenWindow answers WindowOpened");
        };
        opened.window_id
    };
    // The newest web view the shell was asked to make.
    let newest = |shell: &TestShell| {
        shell
            .host_requests
            .iter()
            .rev()
            .find_map(|request| match request {
                host_request::Kind::WebViewCreate(create) => Some(create.web_view_id),
                _ => None,
            })
            .expect("a web view was asked for")
    };
    // More tabs, one after another, than there are places to count in: each
    // has something refused in its web view, and is closed.
    let mut last = (0, 0);
    for round in 0..300 {
        let response::Kind::TabOpened(opened) =
            shell.request(request::Kind::OpenTab(wt_proto::v1::OpenTab {
                window_id: window,
                text: format!("https://news.example.com/page-{round}"),
                ..wt_proto::v1::OpenTab::default()
            }))
        else {
            panic!("OpenTab answers TabOpened");
        };
        let web_view = newest(&shell);
        assert_ne!(web_view, last.1, "a web view of its own");
        assert_eq!(
            guard_of_kind(handle, web_view, show, PAGE, SCRIPT),
            (0, WT_VERDICT_BLOCK)
        );
        if round < 299 {
            let answer = shell.request(request::Kind::CloseTab(wt_proto::v1::CloseTab {
                tab_id: opened.tab_id,
            }));
            assert!(matches!(answer, response::Kind::Ack(_)), "{answer:?}");
        }
        last = (opened.tab_id, web_view);
    }
    // The last of them, whose page has arrived: counted, for the places of
    // those that went were given up.
    shell.report(EngineEvent {
        web_view_id: last.1,
        kind: Some(engine_event::Kind::NavigationCommitted(
            NavigationCommitted {
                url: "https://news.example.com/page-299".to_owned(),
            },
        )),
    });
    assert_eq!(refused_said(&mut shell, last.0), (true, 1));
    // And the first tab's count is its own, as it was.
    assert_eq!(refused_said(&mut shell, first), (true, 0));
}

#[test]
fn guards_switches_are_heeded_from_the_next_request_and_the_nearest_wins() {
    use wt_proto::v1::GuardSwitch::{Off, On, Unspecified};
    use wt_proto::v1::set_guard::Of;
    let mut shell = with_rules(RULES);
    let (tab, web_view, space) = a_page_in_a_web_view(&mut shell);
    let handle = shell.handle;
    let show = b"https://ads.tracker.example.net/show.js";
    let other_page = b"https://www.example.org/";
    let blocked = (0, WT_VERDICT_BLOCK);
    let allowed = (0, WT_VERDICT_ALLOW);
    let reloads = |shell: &TestShell| {
        shell
            .host_requests
            .iter()
            .filter(|request| matches!(request, host_request::Kind::WebViewCommand(_)))
            .count()
    };

    // Guard is on: by the rules.
    assert_eq!(guard_in(handle, web_view, show, PAGE), blocked);
    // Off everywhere: the very next request is allowed, in this web view and in one
    // that is not known. On again: refused again.
    set_guard(&mut shell, Of::Everywhere(true), Off);
    assert_eq!(guard_in(handle, web_view, show, PAGE), allowed);
    assert_eq!(guard_in(handle, web_view + 500, show, PAGE), allowed);
    set_guard(&mut shell, Of::Everywhere(true), On);
    assert_eq!(guard_in(handle, web_view, show, PAGE), blocked);
    // Off for the Space: this web view's requests are allowed, whatever page asks; a
    // web view that is not known is under everywhere's switch, which is on.
    set_guard(&mut shell, Of::SpaceId(space), Off);
    assert_eq!(guard_in(handle, web_view, show, PAGE), allowed);
    assert_eq!(guard_in(handle, web_view, show, other_page), allowed);
    assert_eq!(guard_in(handle, web_view + 500, show, PAGE), blocked);
    assert_eq!(reloads(&shell), 0, "a Space's switch reloads nothing");
    // On for the site, in a Space that is off: the site's pages are under Guard, and
    // another site's in the same web view are not. The tab was reloaded.
    set_guard(&mut shell, Of::TabId(tab), On);
    assert_eq!(guard_in(handle, web_view, show, PAGE), blocked);
    assert_eq!(
        guard_in(handle, web_view, show, b"https://shop.example.com/basket"),
        blocked
    );
    assert_eq!(guard_in(handle, web_view, show, other_page), allowed);
    assert_eq!(reloads(&shell), 1);
    // The Space says nothing again: everywhere's, which is on, for the other site too.
    set_guard(&mut shell, Of::SpaceId(space), Unspecified);
    assert_eq!(guard_in(handle, web_view, show, other_page), blocked);
    // Off for the site alone.
    set_guard(&mut shell, Of::TabId(tab), Off);
    assert_eq!(guard_in(handle, web_view, show, PAGE), allowed);
    assert_eq!(guard_in(handle, web_view, show, other_page), blocked);
    assert_eq!(reloads(&shell), 2);
    // What no rule names is allowed under any switch.
    assert_eq!(
        guard_in(
            handle,
            web_view,
            b"https://cdn.example.org/app.js",
            other_page
        ),
        allowed
    );
}

#[test]
fn guards_switches_are_in_force_after_a_start_with_nothing_asked() {
    use wt_proto::v1::GuardSwitch::Off;
    use wt_proto::v1::set_guard::Of;
    let folder = tempfile::tempdir().unwrap();
    let mut config = fake_config();
    config.test_mode = wt_proto::v1::TestMode::Live as i32;
    config.data_dir = folder.path().to_str().unwrap().to_owned();
    let show = b"https://ads.tracker.example.net/show.js";

    let mut shell = TestShell::start(&config);
    set_rules(&mut shell, RULES);
    assert_eq!(guard_in(shell.handle, 1, show, PAGE), (0, WT_VERDICT_BLOCK));
    set_guard(&mut shell, Of::Everywhere(true), Off);
    assert_eq!(guard_in(shell.handle, 1, show, PAGE), (0, WT_VERDICT_ALLOW));
    shell.stop();
    // Started again: off, before anything is asked of the core.
    let shell = TestShell::start(&config);
    assert_eq!(guard_in(shell.handle, 1, show, PAGE), (0, WT_VERDICT_ALLOW));
}

#[test]
fn guard_is_asked_from_many_threads_while_a_switch_is_turned() {
    use wt_proto::v1::GuardSwitch::{Off, On};
    use wt_proto::v1::set_guard::Of;
    const BLOCKED: usize = 0;
    const ALLOWED: usize = 1;
    let mut shell = with_rules(RULES);
    let (_, web_view, _) = a_page_in_a_web_view(&mut shell);
    let handle = shell.handle;
    let askers = Askers::start(2, move || {
        move || match guard_in(
            handle,
            web_view,
            b"https://ads.tracker.example.net/show.js",
            PAGE,
        ) {
            (0, WT_VERDICT_BLOCK) => Some(BLOCKED),
            (0, WT_VERDICT_ALLOW) => Some(ALLOWED),
            _ => None,
        }
    });
    for turn in 0..150 {
        set_guard(&mut shell, Of::Everywhere(true), Off);
        // The first turn each way is held until a thread has seen it.
        if turn == 0 {
            askers.see(ALLOWED);
        }
        set_guard(&mut shell, Of::Everywhere(true), On);
        if turn == 0 {
            askers.see(BLOCKED);
        }
    }
    let (counts, wrong) = askers.stop();
    assert_eq!(wrong, 0);
    assert!(
        counts[BLOCKED] > 0 && counts[ALLOWED] > 0,
        "both were seen: {counts:?}"
    );
    assert_eq!(
        guard_in(
            handle,
            web_view,
            b"https://ads.tracker.example.net/show.js",
            PAGE
        ),
        (0, WT_VERDICT_BLOCK),
        "the last switch set is the one in force"
    );
}

/// Whether a frame has its site's storage, through the C function: the
/// status, and the verdict written. The verdict starts as OWN, so that what
/// a failure leaves there is seen to have been written.
fn storage(
    handle: u64,
    web_view: u64,
    origin: &[u8],
    top_origin: &[u8],
    page: &[u8],
) -> (i32, u32) {
    let frame = WtFrame {
        origin: origin.as_ptr(),
        origin_len: origin.len(),
        top_origin: top_origin.as_ptr(),
        top_origin_len: top_origin.len(),
        page_url: page.as_ptr(),
        page_url_len: page.len(),
        web_view_id: web_view,
    };
    let mut verdict = WtStorageVerdict {
        action: WT_STORAGE_OWN,
    };
    // SAFETY: both structures are live, and each text covers its length.
    let status = unsafe { wt_storage_check(handle, &raw const frame, &raw mut verdict) };
    (status, verdict.action)
}

const TOP: &[u8] = b"https://news.example.com";
const TRACKER: &[u8] = b"https://ads.tracker.example.net";

#[test]
fn a_frame_of_another_site_is_kept_from_its_storage() {
    let mut shell = TestShell::fake();
    let (_, web_view, _) = a_page_in_a_web_view(&mut shell);
    let handle = shell.handle;
    let apart = (0, WT_STORAGE_APART);
    let own = (0, WT_STORAGE_OWN);
    // Of another site than the page's: apart. Of the page's own, by any host: not.
    assert_eq!(storage(handle, web_view, TRACKER, TOP, PAGE), apart);
    assert_eq!(storage(handle, web_view, b"null", TOP, PAGE), apart);
    assert_eq!(storage(handle, web_view, TOP, TOP, PAGE), own);
    assert_eq!(
        storage(handle, web_view, b"https://comments.example.com", TOP, PAGE),
        own
    );
    // A frame whose top frame is not of the page the shell knows: apart, though the
    // frame is of that page's site.
    assert_eq!(
        storage(handle, web_view, TOP, b"https://www.example.org", PAGE),
        apart
    );
    assert_eq!(storage(handle, web_view, TOP, TOP, b"about:blank"), apart);
    // A web view that is not known is under everywhere's switch, which is on.
    assert_eq!(storage(handle, web_view + 500, TRACKER, TOP, PAGE), apart);
    assert_eq!(storage(handle, web_view + 500, TOP, TOP, PAGE), own);
}

#[test]
fn the_storage_question_fails_apart() {
    let mut shell = TestShell::fake();
    let handle = shell.handle;
    // Of the page's own site: only the failure can have written APART.
    let frame = |origin: *const u8, origin_len: usize| WtFrame {
        origin,
        origin_len,
        top_origin: TOP.as_ptr(),
        top_origin_len: TOP.len(),
        page_url: PAGE.as_ptr(),
        page_url_len: PAGE.len(),
        web_view_id: 1,
    };
    let ask = |handle: u64, frame: *const WtFrame| {
        let mut verdict = WtStorageVerdict {
            action: WT_STORAGE_OWN,
        };
        // SAFETY: the verdict is live; the frame is NULL or live, and its texts cover
        // their lengths or are NULL, which is refused before anything is read.
        let status = unsafe { wt_storage_check(handle, frame, &raw mut verdict) };
        (status, verdict.action)
    };
    assert_eq!(storage(handle, 1, TOP, TOP, PAGE), (0, WT_STORAGE_OWN));
    // No frame.
    assert_eq!(
        ask(handle, std::ptr::null()),
        (Status::NullArgument as i32, WT_STORAGE_APART)
    );
    // An origin that is not text, and one that is nowhere but has a length.
    let not_text = [0xff_u8, 0xfe, 0xfd];
    let of_no_text = frame(not_text.as_ptr(), not_text.len());
    assert_eq!(
        ask(handle, &raw const of_no_text),
        (Status::BadArgument as i32, WT_STORAGE_APART)
    );
    let of_nowhere = frame(std::ptr::null(), 4);
    assert_eq!(
        ask(handle, &raw const of_nowhere),
        (Status::BadArgument as i32, WT_STORAGE_APART)
    );
    // No core of that handle, and none at all.
    assert_eq!(
        storage(handle + 1000, 1, TOP, TOP, PAGE),
        (Status::UnknownCore as i32, WT_STORAGE_APART)
    );
    assert_eq!(
        storage(0, 1, TOP, TOP, PAGE),
        (Status::UnknownCore as i32, WT_STORAGE_APART)
    );
    // Nowhere to write the verdict.
    let whole = frame(TOP.as_ptr(), TOP.len());
    // SAFETY: the frame is live and its texts cover their lengths; a NULL verdict is
    // refused before anything is written.
    let status = unsafe { wt_storage_check(handle, &raw const whole, std::ptr::null_mut()) };
    assert_eq!(status, Status::NullArgument as i32);
    // A core that has stopped.
    shell.stop();
    assert_eq!(
        storage(handle, 1, TOP, TOP, PAGE),
        (Status::UnknownCore as i32, WT_STORAGE_APART)
    );
}

#[test]
fn where_guard_is_off_for_the_page_a_frame_has_its_storage_from_the_next_question() {
    use wt_proto::v1::GuardSwitch::{Off, On, Unspecified};
    use wt_proto::v1::set_guard::Of;
    let mut shell = TestShell::fake();
    let (tab, web_view, space) = a_page_in_a_web_view(&mut shell);
    let handle = shell.handle;
    let apart = (0, WT_STORAGE_APART);
    let own = (0, WT_STORAGE_OWN);
    let other_top: &[u8] = b"https://www.example.org";
    let other_page: &[u8] = b"https://www.example.org/";
    let tracker = |web_view: u64| storage(handle, web_view, TRACKER, TOP, PAGE);
    let elsewhere = || storage(handle, web_view, TRACKER, other_top, other_page);

    assert_eq!(tracker(web_view), apart);
    // Off everywhere: the very next frame has its storage, in this web view and in
    // one that is not known. On again: apart again.
    set_guard(&mut shell, Of::Everywhere(true), Off);
    assert_eq!(tracker(web_view), own);
    assert_eq!(tracker(web_view + 500), own);
    // A frame in a page the shell does not know is apart whatever the switches.
    assert_eq!(storage(handle, web_view, TRACKER, other_top, PAGE), apart);
    set_guard(&mut shell, Of::Everywhere(true), On);
    assert_eq!(tracker(web_view), apart);
    // Off for the Space: whatever page the web view shows; a web view that is not
    // known is under everywhere's switch, which is on.
    set_guard(&mut shell, Of::SpaceId(space), Off);
    assert_eq!(tracker(web_view), own);
    assert_eq!(elsewhere(), own);
    assert_eq!(tracker(web_view + 500), apart);
    // On for the site, in a Space that is off: in that site's pages a frame of
    // another site is apart, and in another site's pages it is not.
    set_guard(&mut shell, Of::TabId(tab), On);
    assert_eq!(tracker(web_view), apart);
    assert_eq!(elsewhere(), own);
    // The Space says nothing again: everywhere's, which is on.
    set_guard(&mut shell, Of::SpaceId(space), Unspecified);
    assert_eq!(elsewhere(), apart);
    // Off for the site alone. And a frame of the page's own site has its storage
    // under any switch.
    set_guard(&mut shell, Of::TabId(tab), Off);
    assert_eq!(tracker(web_view), own);
    assert_eq!(elsewhere(), apart);
    assert_eq!(
        storage(handle, web_view, other_top, other_top, other_page),
        own
    );
}

#[test]
fn the_storage_question_is_asked_from_many_threads_while_a_switch_is_turned() {
    use wt_proto::v1::GuardSwitch::{Off, On};
    use wt_proto::v1::set_guard::Of;
    const APART: usize = 0;
    const OWN: usize = 1;
    let mut shell = TestShell::fake();
    let (_, web_view, _) = a_page_in_a_web_view(&mut shell);
    let handle = shell.handle;
    let askers = Askers::start(2, move || {
        move || match storage(handle, web_view, TRACKER, TOP, PAGE) {
            (0, WT_STORAGE_APART) => Some(APART),
            (0, WT_STORAGE_OWN) => Some(OWN),
            _ => None,
        }
    });
    for turn in 0..150 {
        set_guard(&mut shell, Of::Everywhere(true), Off);
        // The first turn each way is held until a thread has seen it.
        if turn == 0 {
            askers.see(OWN);
        }
        set_guard(&mut shell, Of::Everywhere(true), On);
        if turn == 0 {
            askers.see(APART);
        }
    }
    let (counts, wrong) = askers.stop();
    assert_eq!(wrong, 0);
    assert!(
        counts[APART] > 0 && counts[OWN] > 0,
        "both were seen: {counts:?}"
    );
    assert_eq!(
        storage(handle, web_view, TRACKER, TOP, PAGE),
        (0, WT_STORAGE_APART),
        "the last switch set is the one in force"
    );
}

/// Asks where a link is to lead instead (074), as an adapter does: with
/// what the navigation is said to be, and room for `room` bytes. The status,
/// and what was written.
/// Whether Guard is on for a page in a web view (076): the fast path's
/// answer, and its status.
fn guard_on(handle: u64, web_view: u64, page: &[u8]) -> (i32, u32) {
    let mut on = 99;
    // SAFETY: `page` covers its length, and `on` is live.
    let status = unsafe { wt_guard_on(handle, web_view, page.as_ptr(), page.len(), &raw mut on) };
    (status, on)
}

#[test]
fn whether_guard_is_on_for_a_page_is_answered_by_the_nearest_switch_from_the_next_question() {
    use wt_proto::v1::GuardSwitch::{Off, On, Unspecified};
    use wt_proto::v1::set_guard::Of;
    let mut shell = TestShell::fake();
    let (tab, web_view, space) = a_page_in_a_web_view(&mut shell);
    let handle = shell.handle;
    let on = (0, WT_GUARD_ON);
    let off = (0, WT_GUARD_OFF);
    let elsewhere: &[u8] = b"https://www.example.org/";
    // The page a web view is going to need not be the one it shows: the question
    // is about the address it is asked with.
    let here = |web_view: u64| guard_on(handle, web_view, PAGE);
    let there = || guard_on(handle, web_view, elsewhere);

    // On, until a switch says otherwise: in this web view, and in one the core does
    // not know.
    assert_eq!(here(web_view), on);
    assert_eq!(there(), on);
    assert_eq!(here(web_view + 500), on);
    // Off everywhere, from the very next question. And on again.
    set_guard(&mut shell, Of::Everywhere(true), Off);
    assert_eq!(here(web_view), off);
    assert_eq!(here(web_view + 500), off);
    set_guard(&mut shell, Of::Everywhere(true), On);
    assert_eq!(here(web_view), on);
    // Off for the Space: whatever page its web view goes to. A web view that is not
    // known is under everywhere's switch, which is on.
    set_guard(&mut shell, Of::SpaceId(space), Off);
    assert_eq!(here(web_view), off);
    assert_eq!(there(), off);
    assert_eq!(here(web_view + 500), on);
    // On for the site, in a Space that is off: for that site's pages, by any host
    // of it, and no other's.
    set_guard(&mut shell, Of::TabId(tab), On);
    assert_eq!(here(web_view), on);
    assert_eq!(
        guard_on(handle, web_view, b"https://comments.example.com/thread"),
        on
    );
    assert_eq!(there(), off);
    // The Space says nothing again: everywhere's, which is on. Off for the site
    // alone.
    set_guard(&mut shell, Of::SpaceId(space), Unspecified);
    set_guard(&mut shell, Of::TabId(tab), Off);
    assert_eq!(here(web_view), off);
    assert_eq!(there(), on);
    // What is no address is of no site: the Space's switch, or everywhere's.
    assert_eq!(guard_on(handle, web_view, b"about:blank"), on);
    assert_eq!(guard_on(handle, web_view, b""), on);
}

#[test]
fn the_question_whether_guard_is_on_fails_off() {
    let mut shell = TestShell::fake();
    let handle = shell.handle;
    let ask = |handle: u64, page: *const u8, len: usize| {
        let mut on = WT_GUARD_ON;
        // SAFETY: `on` is live; the address is NULL or covers its length, and one
        // that is NULL with a length is refused before anything is read.
        let status = unsafe { wt_guard_on(handle, 1, page, len, &raw mut on) };
        (status, on)
    };
    // On, where nothing fails: only a failure can have written OFF.
    assert_eq!(guard_on(handle, 1, PAGE), (0, WT_GUARD_ON));
    // An address that is not text, and one that is nowhere but has a length.
    let not_text = [0xff_u8, 0xfe, 0xfd];
    assert_eq!(
        ask(handle, not_text.as_ptr(), not_text.len()),
        (Status::BadArgument as i32, WT_GUARD_OFF)
    );
    assert_eq!(
        ask(handle, std::ptr::null(), 4),
        (Status::BadArgument as i32, WT_GUARD_OFF)
    );
    // No address at all is an empty one: of no site, and answered.
    assert_eq!(ask(handle, std::ptr::null(), 0), (0, WT_GUARD_ON));
    // No core of that handle, and none at all.
    assert_eq!(
        guard_on(handle + 1000, 1, PAGE),
        (Status::UnknownCore as i32, WT_GUARD_OFF)
    );
    assert_eq!(
        guard_on(0, 1, PAGE),
        (Status::UnknownCore as i32, WT_GUARD_OFF)
    );
    // Nowhere to write the answer.
    // SAFETY: the address covers its length; a NULL answer is refused before
    // anything is written.
    let status = unsafe { wt_guard_on(handle, 1, PAGE.as_ptr(), PAGE.len(), std::ptr::null_mut()) };
    assert_eq!(status, Status::NullArgument as i32);
    // A core that has stopped.
    shell.stop();
    assert_eq!(
        guard_on(handle, 1, PAGE),
        (Status::UnknownCore as i32, WT_GUARD_OFF)
    );
}

#[test]
fn whether_guard_is_on_is_asked_from_many_threads_while_a_switch_is_turned() {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
    use wt_proto::v1::GuardSwitch::{Off, On};
    use wt_proto::v1::set_guard::Of;
    let mut shell = TestShell::fake();
    let (_, web_view, _) = a_page_in_a_web_view(&mut shell);
    let handle = shell.handle;
    let stop = Arc::new(AtomicBool::new(false));
    let asked = Arc::new(AtomicU32::new(0));
    let threads: Vec<_> = (0..8)
        .map(|_| {
            let stop = Arc::clone(&stop);
            let asked = Arc::clone(&asked);
            std::thread::spawn(move || {
                // Each answer is on or off: never an error, and never anything else.
                let (mut on, mut off, mut wrong) = (0_u32, 0_u32, 0_u32);
                while !stop.load(Ordering::Relaxed) {
                    match guard_on(handle, web_view, PAGE) {
                        (0, WT_GUARD_ON) => on += 1,
                        (0, WT_GUARD_OFF) => off += 1,
                        _ => wrong += 1,
                    }
                    asked.fetch_add(1, Ordering::Relaxed);
                }
                (on, off, wrong)
            })
        })
        .collect();
    // Fifty turns at least, and on until the threads have asked a hundred
    // times while it turns, however late a busy machine starts them; the
    // last turn is to on.
    let from = asked.load(Ordering::Relaxed);
    let mut round = 0_u32;
    while round < 50
        || asked.load(Ordering::Relaxed).saturating_sub(from) < 100
        || !round.is_multiple_of(2)
    {
        assert!(
            round < 100_000,
            "the threads did not ask while the switch turned"
        );
        let switch = if round.is_multiple_of(2) { Off } else { On };
        set_guard(&mut shell, Of::Everywhere(true), switch);
        round += 1;
    }
    stop.store(true, Ordering::Relaxed);
    for thread in threads {
        let (_, _, wrong) = thread.join().unwrap();
        assert_eq!(wrong, 0);
    }
    // The last switch was on: and so is the answer, to whoever asks now.
    assert_eq!(guard_on(handle, web_view, PAGE), (0, WT_GUARD_ON));
}

/// What is hidden in a page of a web view (080), as the fast path says it:
/// its status, and the selectors, with room for four thousand bytes of them.
fn hides(handle: u64, web_view: u64, page: &[u8]) -> (i32, Vec<String>) {
    let mut out = vec![0_u8; 4096];
    let mut len = usize::MAX;
    // SAFETY: `page` and `out` cover their lengths, and `len` is live.
    let status = unsafe {
        wt_guard_hides(
            handle,
            web_view,
            page.as_ptr(),
            page.len(),
            out.as_mut_ptr(),
            out.len(),
            &raw mut len,
        )
    };
    assert!(len <= out.len(), "{len} bytes are said to be written");
    let text = String::from_utf8(out[..len].to_vec()).expect("selectors are text");
    let selectors = if text.is_empty() {
        Vec::new()
    } else {
        text.split('\n').map(str::to_owned).collect()
    };
    (status, selectors)
}

/// What is hidden in a page of a web view by the names it has (082), as the
/// fast path says it: its status, and the selectors, with room for four
/// thousand bytes of them.
fn hides_having(handle: u64, web_view: u64, page: &[u8], names: &str) -> (i32, Vec<String>) {
    let mut out = vec![0_u8; 4096];
    let mut len = usize::MAX;
    // SAFETY: `page`, `names` and `out` cover their lengths, and `len` is live.
    let status = unsafe {
        wt_guard_hides_having(
            handle,
            web_view,
            page.as_ptr(),
            page.len(),
            names.as_ptr(),
            names.len(),
            out.as_mut_ptr(),
            out.len(),
            &raw mut len,
        )
    };
    assert!(len <= out.len(), "{len} bytes are said to be written");
    let text = String::from_utf8(out[..len].to_vec()).expect("selectors are text");
    let selectors = if text.is_empty() {
        Vec::new()
    } else {
        text.split('\n').map(str::to_owned).collect()
    };
    (status, selectors)
}

/// Rules that hide: one for every site, one for the news site, one for
/// another; and a rule for requests among them.
const HIDES: &str =
    "##.box\nnews.example.com##.offer\nwww.example.org##.rail\n||ads.tracker.example.net^\n";

#[test]
fn what_is_hidden_in_a_page_is_answered_by_the_rules_and_the_nearest_switch_from_the_next_question()
{
    use wt_proto::v1::GuardSwitch::{Off, On, Unspecified};
    use wt_proto::v1::set_guard::Of;
    let mut shell = TestShell::fake();
    let (tab, web_view, space) = a_page_in_a_web_view(&mut shell);
    let handle = shell.handle;
    let elsewhere: &[u8] = b"https://www.example.org/";
    let here = |web_view: u64| hides(handle, web_view, PAGE);
    let there = || hides(handle, web_view, elsewhere);
    let said = |selectors: &[&str]| (0, selectors.iter().map(|s| (*s).to_owned()).collect());

    // With no rules, nothing is hidden anywhere.
    assert_eq!(here(web_view), said(&[]));

    // Rules are set: from the very next question, what they name for the page's
    // site, in the order written; by any host of the site; and in a web view the
    // core does not know, which is under everywhere's switch.
    set_rules(&mut shell, HIDES);
    assert_eq!(here(web_view), said(&[".box", ".offer"]));
    assert_eq!(
        hides(handle, web_view, b"https://live.news.example.com/now"),
        said(&[".box", ".offer"])
    );
    assert_eq!(there(), said(&[".box", ".rail"]));
    assert_eq!(here(web_view + 500), said(&[".box", ".offer"]));
    // And the rule for requests among them holds as it did.
    assert_eq!(
        guard(
            handle,
            b"https://ads.tracker.example.net/show.js",
            PAGE,
            SCRIPT
        ),
        (0, WT_VERDICT_BLOCK)
    );

    // Guard off for the site: nothing is hidden in its pages, and other sites'
    // are as they were. On again by the site saying nothing.
    set_guard(&mut shell, Of::TabId(tab), Off);
    assert_eq!(here(web_view), said(&[]));
    assert_eq!(there(), said(&[".box", ".rail"]));
    set_guard(&mut shell, Of::TabId(tab), Unspecified);
    assert_eq!(here(web_view), said(&[".box", ".offer"]));
    // Off for the Space: nothing in any page of its web views; a web view that is
    // not known is under everywhere's switch, which is on.
    set_guard(&mut shell, Of::SpaceId(space), Off);
    assert_eq!(here(web_view), said(&[]));
    assert_eq!(there(), said(&[]));
    assert_eq!(here(web_view + 500), said(&[".box", ".offer"]));
    set_guard(&mut shell, Of::SpaceId(space), Unspecified);
    // Off everywhere, and on again.
    set_guard(&mut shell, Of::Everywhere(true), Off);
    assert_eq!(here(web_view), said(&[]));
    assert_eq!(here(web_view + 500), said(&[]));
    set_guard(&mut shell, Of::Everywhere(true), On);
    assert_eq!(here(web_view), said(&[".box", ".offer"]));

    // Other rules in their place: the next question has those. An exception takes
    // the site out of a rule for every site.
    set_rules(
        &mut shell,
        "##.banner\nnews.example.com#@#.banner\n##.side\n",
    );
    assert_eq!(here(web_view), said(&[".side"]));
    assert_eq!(there(), said(&[".banner", ".side"]));
    // A page that is nobody's site has nothing hidden; and with the rules taken
    // away, no page has.
    assert_eq!(hides(handle, web_view, b"about:blank"), said(&[]));
    assert_eq!(hides(handle, web_view, b""), said(&[]));
    set_rules(&mut shell, "");
    assert_eq!(there(), said(&[]));
}

#[test]
fn what_is_hidden_is_in_force_after_a_start_with_nothing_asked() {
    let folder = tempfile::tempdir().unwrap();
    let mut config = fake_config();
    config.test_mode = wt_proto::v1::TestMode::Live as i32;
    config.data_dir = folder.path().to_str().unwrap().to_owned();
    let mut shell = TestShell::start(&config);
    set_rules(&mut shell, HIDES);
    assert_eq!(hides(shell.handle, 1, PAGE).1, [".box", ".offer"]);
    shell.stop();

    // Started again on the same store: the rules a person saved hide from the
    // first question, before anything is asked of the core.
    let shell = TestShell::start(&config);
    assert_eq!(
        hides(shell.handle, 1, PAGE),
        (0, vec![".box".to_owned(), ".offer".to_owned()])
    );
}

#[test]
fn the_question_about_what_is_hidden_fails_with_nothing_hidden() {
    let mut shell = TestShell::fake();
    set_rules(&mut shell, HIDES);
    let handle = shell.handle;
    let ask = |handle: u64, page: *const u8, len: usize| {
        let mut out = [7_u8; 64];
        let mut written = usize::MAX;
        // SAFETY: `out` covers its length and `written` is live; the address is
        // NULL or covers its length, and one that is NULL with a length is
        // refused before anything is read.
        let status = unsafe {
            wt_guard_hides(
                handle,
                1,
                page,
                len,
                out.as_mut_ptr(),
                out.len(),
                &raw mut written,
            )
        };
        (status, written)
    };
    // Something is hidden, where nothing fails: only a failure can have written 0.
    assert_eq!(
        ask(handle, PAGE.as_ptr(), PAGE.len()),
        (0, ".box\n.offer".len())
    );
    // An address that is not text, and one that is nowhere but has a length.
    let not_text = [0xff_u8, 0xfe, 0xfd];
    assert_eq!(
        ask(handle, not_text.as_ptr(), not_text.len()),
        (Status::BadArgument as i32, 0)
    );
    assert_eq!(
        ask(handle, std::ptr::null(), 4),
        (Status::BadArgument as i32, 0)
    );
    // No address at all is an empty one: nobody's site, and answered.
    assert_eq!(ask(handle, std::ptr::null(), 0), (0, 0));
    // No core of that handle, and none at all.
    assert_eq!(
        ask(handle + 1000, PAGE.as_ptr(), PAGE.len()),
        (Status::UnknownCore as i32, 0)
    );
    assert_eq!(
        ask(0, PAGE.as_ptr(), PAGE.len()),
        (Status::UnknownCore as i32, 0)
    );
    // Nowhere to write the selectors: refused, and nothing is said to be written.
    let mut written = usize::MAX;
    // SAFETY: the address covers its length and `written` is live; a NULL place
    // for the selectors is refused before anything is written there.
    let status = unsafe {
        wt_guard_hides(
            handle,
            1,
            PAGE.as_ptr(),
            PAGE.len(),
            std::ptr::null_mut(),
            64,
            &raw mut written,
        )
    };
    assert_eq!((status, written), (Status::NullArgument as i32, 0));
    // Nowhere to write their length.
    let mut out = [7_u8; 64];
    // SAFETY: the address and `out` cover their lengths; a NULL length is refused
    // before anything is written.
    let status = unsafe {
        wt_guard_hides(
            handle,
            1,
            PAGE.as_ptr(),
            PAGE.len(),
            out.as_mut_ptr(),
            out.len(),
            std::ptr::null_mut(),
        )
    };
    assert_eq!(status, Status::NullArgument as i32);
    assert_eq!(out, [7_u8; 64], "nothing was written");
    // A core that has stopped.
    shell.stop();
    assert_eq!(
        ask(handle, PAGE.as_ptr(), PAGE.len()),
        (Status::UnknownCore as i32, 0)
    );
}

#[test]
fn with_too_little_room_nothing_is_written_and_the_length_says_how_much_to_ask_with() {
    let mut shell = TestShell::fake();
    set_rules(&mut shell, HIDES);
    let handle = shell.handle;
    let needed = ".box\n.offer".len();
    let ask = |room: usize| {
        let mut out = [7_u8; 32];
        let mut written = usize::MAX;
        // SAFETY: the address covers its length, `out` covers `room` bytes or
        // more, and `written` is live.
        let status = unsafe {
            wt_guard_hides(
                handle,
                1,
                PAGE.as_ptr(),
                PAGE.len(),
                out.as_mut_ptr(),
                room,
                &raw mut written,
            )
        };
        (status, written, out)
    };
    // One byte short, and no room at all: answered, with the length, and nothing
    // written anywhere.
    for room in [needed - 1, 0] {
        let (status, written, out) = ask(room);
        assert_eq!((status, written), (0, needed), "room for {room}");
        assert_eq!(out, [7_u8; 32], "room for {room}");
    }
    // Asked again with that much: written, and nothing past it.
    let (status, written, out) = ask(needed);
    assert_eq!((status, written), (0, needed));
    assert_eq!(&out[..needed], b".box\n.offer");
    assert!(out[needed..].iter().all(|byte| *byte == 7));
}

#[test]
fn what_is_hidden_is_asked_from_many_threads_while_the_rules_change() {
    const FIRST: usize = 0;
    const SECOND: usize = 1;
    const NONE: usize = 2;
    let mut shell = TestShell::fake();
    let (_, web_view, _) = a_page_in_a_web_view(&mut shell);
    let handle = shell.handle;
    // Each answer is what one set of rules hides, whole: never an error, and
    // never part of one and part of another.
    let askers = Askers::start(3, move || {
        move || {
            let (status, selectors) = hides(handle, web_view, PAGE);
            let selectors: Vec<&str> = selectors.iter().map(String::as_str).collect();
            match (status, selectors.as_slice()) {
                (0, [".box", ".offer"]) => Some(FIRST),
                (0, [".banner"]) => Some(SECOND),
                (0, []) => Some(NONE),
                _ => None,
            }
        }
    });
    for round in 0..60 {
        let (rules, hidden) = match round % 3 {
            0 => (HIDES, FIRST),
            1 => ("##.banner\n", SECOND),
            _ => ("", NONE),
        };
        set_rules(&mut shell, rules);
        // The first round of each is held until a thread has seen it.
        if round < 3 {
            askers.see(hidden);
        }
    }
    set_rules(&mut shell, HIDES);
    let (counts, wrong) = askers.stop();
    assert_eq!(wrong, 0);
    assert!(
        counts.iter().all(|count| *count > 0),
        "what each set of rules hides was seen: {counts:?}"
    );
    // The last rules set are the ones in force, to whoever asks now.
    assert_eq!(hides(handle, web_view, PAGE).1, [".box", ".offer"]);
}

/// Whether a navigation a web view is about to make is to be tried securely
/// first (077): the fast path's answer, and its status.
fn secure_first(handle: u64, web_view: u64, url: &[u8]) -> (i32, u32) {
    let mut first = 99;
    // SAFETY: `url` covers its length, and `first` is live.
    let status =
        unsafe { wt_nav_secure_first(handle, web_view, url.as_ptr(), url.len(), &raw mut first) };
    (status, first)
}

/// A tab that offers its address in the clear: its page was asked for in the
/// clear, the secure address was tried and could not be reached. The tab and
/// its web view.
fn a_tab_that_offers(shell: &mut TestShell, typed: &str, securely: &str) -> (u64, u64) {
    let (tab, web_view, _) = a_page_in_a_web_view(shell);
    let answer = shell.request(request::Kind::SubmitAddress(SubmitAddress {
        tab_id: tab,
        text: typed.to_owned(),
    }));
    assert!(matches!(answer, response::Kind::Ack(_)), "{answer:?}");
    for kind in [
        engine_event::Kind::NavigationStarted(wt_proto::v1::NavigationStarted {
            url: securely.to_owned(),
        }),
        engine_event::Kind::NavigationFailed(wt_proto::v1::NavigationFailed {
            code: "net.connect".to_owned(),
            url: securely.to_owned(),
            refused: false,
            certificate_held: false,
        }),
    ] {
        shell.report(EngineEvent {
            web_view_id: web_view,
            kind: Some(kind),
        });
    }
    // The window is told the tab offers.
    loop {
        let event::Kind::Snapshot(snapshot) = shell.next_event() else {
            continue;
        };
        let Some(snapshot::Model::Window(window)) = snapshot.model else {
            continue;
        };
        if window
            .tab
            .is_some_and(|tab| !tab.plain_fallback_host.is_empty())
        {
            break;
        }
    }
    (tab, web_view)
}

#[test]
fn a_navigation_in_the_clear_is_to_be_tried_securely_until_its_host_is_gone_on_to() {
    let mut shell = TestShell::fake();
    let (tab, web_view) = a_tab_that_offers(
        &mut shell,
        "http://old.example.net/",
        "https://old.example.net/",
    );
    let handle = shell.handle;
    let yes = (0, WT_SECURE_FIRST_YES);
    let no = (0, WT_SECURE_FIRST_NO);
    let old: &[u8] = b"http://old.example.net/page";
    let shop: &[u8] = b"http://shop.example.org/";

    // In the clear, at a name of the public web: yes, in this web view and in one the
    // core does not know. Secure already, at a port, of this device: no.
    assert_eq!(secure_first(handle, web_view, old), yes);
    assert_eq!(secure_first(handle, web_view + 500, old), yes);
    assert_eq!(secure_first(handle, web_view, shop), yes);
    for url in [
        &b"https://old.example.net/page"[..],
        b"http://old.example.net:8080/",
        b"http://127.0.0.1:8080/",
        b"http://localhost/",
        b"about:blank",
        b"",
    ] {
        assert_eq!(secure_first(handle, web_view, url), no);
    }
    // Fake mode's host of this device, port and all.
    assert_eq!(
        secure_first(
            handle,
            web_view,
            b"http://https-first.localhost:8080/landed"
        ),
        yes
    );

    // The person goes on in the clear: from the very next question, that host is as it
    // is written, in this web view's logins; another host is not, nor that host in a
    // web view the core does not know.
    let answer = shell.request(request::Kind::LoadInTheClear(
        wt_proto::v1::LoadInTheClear { tab_id: tab },
    ));
    assert!(matches!(answer, response::Kind::Ack(_)), "{answer:?}");
    assert_eq!(secure_first(handle, web_view, old), no);
    assert_eq!(
        secure_first(handle, web_view, b"http://old.example.net/"),
        no
    );
    assert_eq!(secure_first(handle, web_view, shop), yes);
    assert_eq!(secure_first(handle, web_view + 500, old), yes);
}

#[test]
fn outside_fake_mode_no_host_of_this_device_is_tried_securely() {
    let folder = tempfile::tempdir().unwrap();
    let mut config = fake_config();
    config.test_mode = wt_proto::v1::TestMode::Live as i32;
    config.data_dir = folder.path().to_str().unwrap().to_owned();
    let shell = TestShell::start(&config);
    assert_eq!(
        secure_first(shell.handle, 1, b"http://https-first.localhost:8080/landed"),
        (0, WT_SECURE_FIRST_NO)
    );
    assert_eq!(
        secure_first(shell.handle, 1, b"http://old.example.net/"),
        (0, WT_SECURE_FIRST_YES)
    );
}

#[test]
fn the_question_about_a_navigation_in_the_clear_fails_as_written() {
    let mut shell = TestShell::fake();
    let handle = shell.handle;
    let old: &[u8] = b"http://old.example.net/";
    let ask = |handle: u64, url: *const u8, len: usize| {
        let mut first = WT_SECURE_FIRST_YES;
        // SAFETY: `first` is live; the address is NULL or covers its length, and one
        // that is NULL with a length is refused before anything is read.
        let status = unsafe { wt_nav_secure_first(handle, 1, url, len, &raw mut first) };
        (status, first)
    };
    // Yes, where nothing fails: only a failure can have written NO.
    assert_eq!(secure_first(handle, 1, old), (0, WT_SECURE_FIRST_YES));
    // An address that is not text, and one that is nowhere but has a length.
    let not_text = [0xff_u8, 0xfe, 0xfd];
    assert_eq!(
        ask(handle, not_text.as_ptr(), not_text.len()),
        (Status::BadArgument as i32, WT_SECURE_FIRST_NO)
    );
    assert_eq!(
        ask(handle, std::ptr::null(), 4),
        (Status::BadArgument as i32, WT_SECURE_FIRST_NO)
    );
    // No address at all is no address in the clear: answered, and no.
    assert_eq!(ask(handle, std::ptr::null(), 0), (0, WT_SECURE_FIRST_NO));
    // No core of that handle, and none at all.
    assert_eq!(
        secure_first(handle + 1000, 1, old),
        (Status::UnknownCore as i32, WT_SECURE_FIRST_NO)
    );
    assert_eq!(
        secure_first(0, 1, old),
        (Status::UnknownCore as i32, WT_SECURE_FIRST_NO)
    );
    // Nowhere to write the answer.
    // SAFETY: the address covers its length; a NULL answer is refused before
    // anything is written.
    let status =
        unsafe { wt_nav_secure_first(handle, 1, old.as_ptr(), old.len(), std::ptr::null_mut()) };
    assert_eq!(status, Status::NullArgument as i32);
    // A core that has stopped.
    shell.stop();
    assert_eq!(
        secure_first(handle, 1, old),
        (Status::UnknownCore as i32, WT_SECURE_FIRST_NO)
    );
}

#[test]
fn the_question_about_a_navigation_is_asked_from_many_threads_while_a_host_is_gone_on_to() {
    const YES: usize = 0;
    const NO: usize = 1;
    let mut shell = TestShell::fake();
    let (tab, web_view) = a_tab_that_offers(
        &mut shell,
        "http://old.example.net/",
        "https://old.example.net/",
    );
    let handle = shell.handle;
    // Each answer is yes or no: never an error, and never anything else. And
    // once it has been no, it is no: a host gone on to stays so.
    let askers = Askers::start(2, move || {
        let mut said_no = false;
        move || match secure_first(handle, web_view, b"http://old.example.net/page") {
            (0, WT_SECURE_FIRST_YES) if !said_no => Some(YES),
            (0, WT_SECURE_FIRST_NO) => {
                said_no = true;
                Some(NO)
            }
            _ => None,
        }
    });
    let answer = shell.request(request::Kind::LoadInTheClear(
        wt_proto::v1::LoadInTheClear { tab_id: tab },
    ));
    assert!(matches!(answer, response::Kind::Ack(_)), "{answer:?}");
    askers.see(NO);
    let (counts, wrong) = askers.stop();
    assert_eq!(wrong, 0, "an answer is whole, and no once it has been no");
    assert!(
        counts[YES] >= ASKERS,
        "each thread asked before the host was gone on to: {counts:?}"
    );
    assert_eq!(
        secure_first(handle, web_view, b"http://old.example.net/page"),
        (0, WT_SECURE_FIRST_NO)
    );
}

/// The lists of Guard's rules the core has handed this shell (076), in
/// order.
fn lists_handed(shell: &TestShell) -> Vec<wt_proto::v1::GuardRuleList> {
    shell
        .host_requests
        .iter()
        .filter_map(|request| match request {
            host_request::Kind::GuardRuleList(list) => Some(list.clone()),
            _ => None,
        })
        .collect()
}

/// A list for the tests of lists a person added (081): what it calls itself,
/// a rule for requests, a rule that hides on every site, and two for named
/// sites.
const A_LIST: &str = "! Title: A list\n||ads.tracker.example.net^\n##.ad\nnews.example.com##.promo\nexample.com##.wide\n";

/// Adds a list by its address and says its text has arrived, in two parts,
/// as a shell that fetched it would. The list's number.
fn a_list_arrives(shell: &mut TestShell, address: &str, text: &str) -> u64 {
    let answer = shell.request(request::Kind::AddGuardList(wt_proto::v1::AddGuardList {
        address: address.to_owned(),
    }));
    let response::Kind::GuardListAdded(added) = answer else {
        panic!("the list added, not {answer:?}");
    };
    // The shell was asked to fetch it, at its address.
    let fetch = shell
        .host_requests
        .iter()
        .rev()
        .find_map(|request| match request {
            host_request::Kind::Fetch(fetch) => Some(fetch.clone()),
            _ => None,
        })
        .expect("a fetch was asked for");
    assert_eq!(fetch.url, address);
    let (first, second) = text.as_bytes().split_at(text.len() / 2);
    for what in [
        wt_proto::v1::fetched::What::Part(first.to_vec()),
        wt_proto::v1::fetched::What::Part(second.to_vec()),
        wt_proto::v1::fetched::What::End(wt_proto::v1::FetchedEnd::default()),
    ] {
        let answer = shell.request(request::Kind::Fetched(wt_proto::v1::Fetched {
            fetch_id: fetch.fetch_id,
            what: Some(what),
        }));
        assert!(matches!(answer, response::Kind::Ack(_)), "{answer:?}");
    }
    added.id
}

/// The lists, as the core says them.
fn lists_said(shell: &mut TestShell) -> Vec<wt_proto::v1::GuardList> {
    let answer = shell.request(request::Kind::QueryGuardLists(
        wt_proto::v1::QueryGuardLists {},
    ));
    let response::Kind::GuardLists(lists) = answer else {
        panic!("the lists, not {answer:?}");
    };
    lists.lists
}

#[test]
fn a_list_a_person_added_is_in_force_when_it_has_arrived_with_their_own_rules_and_after_a_start() {
    let folder = tempfile::tempdir().unwrap();
    let mut config = fake_config();
    config.test_mode = wt_proto::v1::TestMode::Live as i32;
    config.data_dir = folder.path().to_str().unwrap().to_owned();
    // An engine that asks about each request, and what is hidden in each page.
    config.engines[0].kind = wt_proto::v1::EngineKind::Chromium as i32;
    let show = b"https://ads.tracker.example.net/show.js";
    let consent = b"https://ads.tracker.example.net/consent.js";
    let blocked = (0, WT_VERDICT_BLOCK);
    let allowed = (0, WT_VERDICT_ALLOW);

    let mut shell = TestShell::start(&config);
    assert_eq!(
        guard(shell.handle, show, PAGE, SCRIPT),
        allowed,
        "no rules yet"
    );
    let list = a_list_arrives(&mut shell, "https://lists.example.org/a.txt", A_LIST);
    // Arrived: the very next thing asked is decided by it. Of what it hides,
    // the rules for the page's site and for a name it is under are answered
    // for the page; its rule for every site is found by what a page has in
    // it (082), on any site.
    assert_eq!(guard(shell.handle, show, PAGE, SCRIPT), blocked);
    assert_eq!(hides(shell.handle, 1, PAGE).1, [".promo", ".wide"]);
    assert_eq!(
        hides(shell.handle, 1, b"https://www.example.org/").1,
        [] as [&str; 0]
    );
    let names = ".ad\n.promo\n.wide\n#ad\n.page-own";
    assert_eq!(
        hides_having(shell.handle, 1, PAGE, names),
        (0, vec![".ad".to_owned()])
    );
    assert_eq!(
        hides_having(shell.handle, 1, b"https://www.example.org/", names).1,
        [".ad"]
    );
    assert!(
        hides_having(shell.handle, 1, PAGE, ".page-own\n#ad")
            .1
            .is_empty()
    );
    // The blocker's own count of it, for this engine: every line a rule.
    let said = lists_said(&mut shell);
    assert_eq!(said.len(), 1);
    assert_eq!((said[0].id, said[0].name.as_str()), (list, "A list"));
    assert_eq!((said[0].in_force, said[0].unused), (4, 0));
    assert!(said[0].on && !said[0].fetching && said[0].fetched_at > 0);

    // A person's own rules stand with it, as one set: an exception lets by
    // what the list refuses and shows what it hides; and their own rule for
    // every site is answered.
    set_rules(
        &mut shell,
        "@@||ads.tracker.example.net/consent.js\nnews.example.com#@#.promo\n##.mine\n",
    );
    assert_eq!(guard(shell.handle, show, PAGE, SCRIPT), blocked);
    assert_eq!(guard(shell.handle, consent, PAGE, SCRIPT), allowed);
    assert_eq!(hides(shell.handle, 1, PAGE).1, [".wide", ".mine"]);
    // A person's exception shows, on its site, what the list hides on every
    // site; and a person's own rule is not waiting to be found by a name.
    set_rules(
        &mut shell,
        "@@||ads.tracker.example.net/consent.js\nnews.example.com#@#.promo\nnews.example.com#@#.ad\n##.mine\n",
    );
    assert!(
        hides_having(shell.handle, 1, PAGE, ".ad\n.mine")
            .1
            .is_empty()
    );
    assert_eq!(
        hides_having(shell.handle, 1, b"https://www.example.org/", ".ad\n.mine").1,
        [".ad"]
    );
    set_rules(
        &mut shell,
        "@@||ads.tracker.example.net/consent.js\nnews.example.com#@#.promo\n##.mine\n",
    );
    assert_eq!(hides_having(shell.handle, 1, PAGE, ".ad").1, [".ad"]);

    // Turned off: nothing of the list is in force, from the next thing
    // asked; a person's rules are. And on again.
    let turn = |shell: &mut TestShell, on: bool| {
        let answer = shell.request(request::Kind::SetGuardListOn(
            wt_proto::v1::SetGuardListOn { id: list, on },
        ));
        assert!(matches!(answer, response::Kind::Ack(_)), "{answer:?}");
    };
    turn(&mut shell, false);
    assert_eq!(guard(shell.handle, show, PAGE, SCRIPT), allowed);
    assert_eq!(hides(shell.handle, 1, PAGE).1, [".mine"]);
    assert!(hides_having(shell.handle, 1, PAGE, ".ad").1.is_empty());
    turn(&mut shell, true);
    assert_eq!(guard(shell.handle, show, PAGE, SCRIPT), blocked);
    assert_eq!(hides_having(shell.handle, 1, PAGE, ".ad").1, [".ad"]);
    // Guard off for every site: nothing is found by any name, as nothing is
    // hidden; and on again.
    {
        use wt_proto::v1::GuardSwitch::{Off, On};
        use wt_proto::v1::set_guard::Of;
        set_guard(&mut shell, Of::Everywhere(true), Off);
        assert_eq!(hides_having(shell.handle, 1, PAGE, ".ad"), (0, Vec::new()));
        set_guard(&mut shell, Of::Everywhere(true), On);
        assert_eq!(hides_having(shell.handle, 1, PAGE, ".ad").1, [".ad"]);
    }
    shell.stop();

    // Started again on the same store: the list is in force from the first
    // question, with a person's rules, before anything is asked of the core.
    let mut shell = TestShell::start(&config);
    assert_eq!(guard(shell.handle, show, PAGE, SCRIPT), blocked);
    assert_eq!(guard(shell.handle, consent, PAGE, SCRIPT), allowed);
    assert_eq!(hides(shell.handle, 1, PAGE).1, [".wide", ".mine"]);
    assert_eq!(hides_having(shell.handle, 1, PAGE, ".ad").1, [".ad"]);
    // Taken away: gone, with its rules.
    let answer = shell.request(request::Kind::RemoveGuardList(
        wt_proto::v1::RemoveGuardList { id: list },
    ));
    assert!(matches!(answer, response::Kind::Ack(_)), "{answer:?}");
    assert_eq!(guard(shell.handle, show, PAGE, SCRIPT), allowed);
    assert_eq!(hides(shell.handle, 1, PAGE).1, [".mine"]);
    assert!(hides_having(shell.handle, 1, PAGE, ".ad").1.is_empty());
    assert!(lists_said(&mut shell).is_empty());
}

#[test]
fn the_question_about_what_a_pages_names_hide_fails_with_nothing_hidden() {
    let folder = tempfile::tempdir().unwrap();
    let mut config = fake_config();
    config.test_mode = wt_proto::v1::TestMode::Live as i32;
    config.data_dir = folder.path().to_str().unwrap().to_owned();
    config.engines[0].kind = wt_proto::v1::EngineKind::Chromium as i32;
    let mut shell = TestShell::start(&config);
    a_list_arrives(&mut shell, "https://lists.example.org/a.txt", A_LIST);
    let handle = shell.handle;
    // (Where more than one rule is found: a selector to a line.)
    a_list_arrives(&mut shell, "https://lists.example.org/b.txt", "##.side\n");
    assert_eq!(
        hides_having(handle, 1, PAGE, ".side\n.ad"),
        (0, vec![".ad".to_owned(), ".side".to_owned()])
    );
    let ask = |handle: u64, page: (*const u8, usize), names: (*const u8, usize), room: usize| {
        let mut out = [7_u8; 32];
        let mut written = usize::MAX;
        // SAFETY: `out` covers `room` bytes or more and `written` is live; the
        // address and the names are NULL or cover their lengths, and one that
        // is NULL with a length is refused before anything is read.
        let status = unsafe {
            wt_guard_hides_having(
                handle,
                1,
                page.0,
                page.1,
                names.0,
                names.1,
                out.as_mut_ptr(),
                room,
                &raw mut written,
            )
        };
        (status, written, out)
    };
    let page = (PAGE.as_ptr(), PAGE.len());
    let names = (b".ad".as_ptr(), 3);
    // Something is found, where nothing fails: only a failure can have written 0.
    let (status, written, out) = ask(handle, page, names, 32);
    assert_eq!((status, written), (0, 3));
    assert_eq!(&out[..3], b".ad");
    assert!(out[3..].iter().all(|byte| *byte == 7));
    // With too little room nothing is written, and the length says how much
    // to ask again with.
    for room in [2, 0] {
        let (status, written, out) = ask(handle, page, names, room);
        assert_eq!((status, written), (0, 3), "room for {room}");
        assert_eq!(out, [7_u8; 32], "room for {room}");
    }
    // What is not text, for the address or for the names; and what is nowhere
    // but has a length.
    let not_text = [0xff_u8, 0xfe, 0xfd];
    let bad = (Status::BadArgument as i32, 0);
    let result = |(status, written, _): (i32, usize, [u8; 32])| (status, written);
    assert_eq!(result(ask(handle, (not_text.as_ptr(), 3), names, 32)), bad);
    assert_eq!(result(ask(handle, page, (not_text.as_ptr(), 3), 32)), bad);
    assert_eq!(result(ask(handle, (std::ptr::null(), 4), names, 32)), bad);
    assert_eq!(result(ask(handle, page, (std::ptr::null(), 4), 32)), bad);
    // No address, and no names, are empty ones: answered, with nothing.
    assert_eq!(
        result(ask(handle, (std::ptr::null(), 0), names, 32)),
        (0, 0)
    );
    assert_eq!(result(ask(handle, page, (std::ptr::null(), 0), 32)), (0, 0));
    // No core of that handle, and none at all.
    let unknown = (Status::UnknownCore as i32, 0);
    assert_eq!(result(ask(handle + 1000, page, names, 32)), unknown);
    assert_eq!(result(ask(0, page, names, 32)), unknown);
    // Nowhere to write the selectors, and nowhere to write their length.
    let mut written = usize::MAX;
    // SAFETY: the address and the names cover their lengths and `written` is
    // live; a NULL place for the selectors is refused before anything is
    // written there.
    let status = unsafe {
        wt_guard_hides_having(
            handle,
            1,
            page.0,
            page.1,
            names.0,
            names.1,
            std::ptr::null_mut(),
            32,
            &raw mut written,
        )
    };
    assert_eq!((status, written), (Status::NullArgument as i32, 0));
    let mut out = [7_u8; 32];
    // SAFETY: the address, the names and `out` cover their lengths; a NULL
    // length is refused before anything is written.
    let status = unsafe {
        wt_guard_hides_having(
            handle,
            1,
            page.0,
            page.1,
            names.0,
            names.1,
            out.as_mut_ptr(),
            out.len(),
            std::ptr::null_mut(),
        )
    };
    assert_eq!(status, Status::NullArgument as i32);
    assert_eq!(out, [7_u8; 32], "nothing was written");
    // A core that has stopped.
    shell.stop();
    assert_eq!(result(ask(handle, page, names, 32)), unknown);
}

#[test]
fn a_shell_with_webkit_is_handed_a_lists_rules_with_a_persons_and_counts_what_hides_everywhere() {
    let folder = tempfile::tempdir().unwrap();
    let mut config = fake_config();
    config.test_mode = wt_proto::v1::TestMode::Live as i32;
    config.data_dir = folder.path().to_str().unwrap().to_owned();
    let mut shell = TestShell::start(&config);
    set_rules(&mut shell, "##.mine\n");
    a_list_arrives(&mut shell, "https://lists.example.org/a.txt", A_LIST);
    // The list the engine reads has the list's rules and the person's: what
    // refuses, and all that hides, the rule for every site among it.
    let handed = lists_handed(&shell);
    let last = handed.last().expect("a list was handed over");
    assert_eq!(last, &{
        let list = wt_guard::RuleList::of_rules([A_LIST, "##.mine\n"]);
        wt_proto::v1::GuardRuleList {
            name: list.name,
            rules: list.rules,
            kept: list.kept,
            left_out: list.left_out,
            part: 1,
            parts: 1,
        }
    });
    for selector in [".ad", ".promo", ".wide", ".mine"] {
        assert!(
            last.rules.contains(&format!("\"selector\":\"{selector}\"")),
            "{selector}"
        );
    }
    assert_eq!((last.kept, last.left_out), (5, 0));
    // And where an engine holds a list, every rule of the list's is in force.
    let said = lists_said(&mut shell);
    assert_eq!((said[0].in_force, said[0].unused), (4, 0));
}

#[test]
fn a_suite_has_its_rules_handed_over_in_parts_of_as_few_rules_as_it_says() {
    // Four rules that refuse, an exception, a rule that holds whatever an
    // exception says, and a rule that hides: with three rules to a part,
    // each part that refuses has the exception, the rule for a page's own
    // document, and one rule of its own.
    let rules = "/kinds/picture\n/kinds/script\n/kinds/style\n/kinds/face\n@@/kinds/style\n/kinds/data$important\n##.box\n";
    let mut config = fake_config();
    config.fake.as_mut().unwrap().guard_rules = rules.to_owned();
    config.fake.as_mut().unwrap().guard_rules_a_part = 3;
    let mut shell = TestShell::start(&config);
    // (The list is handed over at the shell's first thing.)
    assert!(lists_said(&mut shell).is_empty());
    let handed = lists_handed(&shell);
    let made = wt_guard::RuleLists::of_rules_within([rules], 3, wt_guard::MOST_BYTES_A_PART);
    assert_eq!(made.parts.len(), 6, "five that refuse, and one that hides");
    assert_eq!(handed.len(), 6);
    for (number, (part, of_the_blocker)) in handed.iter().zip(&made.parts).enumerate() {
        assert_eq!(
            (part.name.as_str(), part.rules.as_str()),
            (of_the_blocker.name.as_str(), of_the_blocker.rules.as_str())
        );
        assert_eq!((part.part as usize, part.parts), (number + 1, 6));
        assert_eq!((part.kept, part.left_out), (7, 0));
    }
    // Outside fake mode nobody says how few: the rules are one part.
    let folder = tempfile::tempdir().unwrap();
    config.test_mode = wt_proto::v1::TestMode::Live as i32;
    config.data_dir = folder.path().to_str().unwrap().to_owned();
    let mut shell = TestShell::start(&config);
    set_rules(&mut shell, rules);
    assert_eq!(lists_handed(&shell).len(), 1);
}

#[test]
fn a_list_of_a_public_lists_size_reaches_a_shell_with_webkit_in_parts_a_message_carries() {
    use std::fmt::Write as _;
    let mut shell = TestShell::fake();
    // Forty thousand made-up rules of the public lists' shapes, with their
    // exceptions: more than a megabyte of text, which arrives in parts; and
    // more than four megabytes as WebKit reads it, which no message carries.
    let mut text = String::from("! Title: Made up\n");
    for n in 0..40_000 {
        match n % 5 {
            0 => writeln!(text, "||ads{n}.tracker{}.example.com^", n % 977),
            1 => writeln!(text, "/banner/{n}/*$image,third-party"),
            2 => writeln!(text, "||metrics{n}.example.net^$script,third-party"),
            3 => writeln!(text, "@@||good{n}.example.com^$script"),
            _ => writeln!(text, "-ad-unit-{n}."),
        }
        .unwrap();
    }
    assert!(text.len() > 1024 * 1024);
    let answer = shell.request(request::Kind::AddGuardList(wt_proto::v1::AddGuardList {
        address: "http://127.0.0.1:8080/made-up.txt".to_owned(),
    }));
    assert!(
        matches!(answer, response::Kind::GuardListAdded(_)),
        "{answer:?}"
    );
    let fetch = shell
        .host_requests
        .iter()
        .find_map(|request| match request {
            host_request::Kind::Fetch(fetch) => Some(fetch.fetch_id),
            _ => None,
        })
        .expect("a fetch was asked for");
    let says = |shell: &mut TestShell, what: wt_proto::v1::fetched::What| {
        let answer = shell.request(request::Kind::Fetched(wt_proto::v1::Fetched {
            fetch_id: fetch,
            what: Some(what),
        }));
        assert!(matches!(answer, response::Kind::Ack(_)), "{answer:?}");
    };
    for part in text.as_bytes().chunks(512 * 1024) {
        says(&mut shell, wt_proto::v1::fetched::What::Part(part.to_vec()));
    }
    says(
        &mut shell,
        wt_proto::v1::fetched::What::End(wt_proto::v1::FetchedEnd::default()),
    );

    // The shell was handed the list in parts, in order, each within what a
    // message carries: every one of them arrived.
    let handed = lists_handed(&shell);
    let parts = handed.last().expect("a list was handed over").parts;
    assert!(parts > 1, "{parts} part");
    let last: Vec<_> = handed.iter().rev().take(parts as usize).rev().collect();
    assert_eq!(
        last.iter().map(|part| part.part).collect::<Vec<_>>(),
        (1..=parts).collect::<Vec<_>>()
    );
    let mut bytes = 0;
    for part in &last {
        assert!(part.rules.len() <= wt_guard::MOST_BYTES_A_PART);
        assert!(part.rules.len() < MAX_MESSAGE_LEN);
        assert_eq!((part.kept, part.left_out, part.parts), (40_000, 0, parts));
        bytes += part.rules.len();
    }
    assert!(
        bytes > MAX_MESSAGE_LEN,
        "one list of it all would be more than a message: {bytes}"
    );
    // They are the blocker's own parts of that text.
    let made = wt_guard::RuleLists::of_rules([text.as_str()]);
    assert_eq!(
        last.iter()
            .map(|part| part.name.as_str())
            .collect::<Vec<_>>(),
        made.parts
            .iter()
            .map(|part| part.name.as_str())
            .collect::<Vec<_>>()
    );
    // And the blocker holds the list where each request is asked about.
    assert_eq!(
        guard(
            shell.handle,
            b"https://ads5.tracker5.example.com/x.js",
            PAGE,
            SCRIPT
        ),
        (0, WT_VERDICT_BLOCK)
    );
    let said = lists_said(&mut shell);
    assert_eq!(
        (said[0].name.as_str(), said[0].in_force),
        ("Made up", 40_000)
    );
}

/// The list the blocker makes of a text of rules, as the contract carries
/// it: one part of one where there is a list, and none of none where the
/// rules have nothing a list can say.
fn list_of(rules: &str) -> wt_proto::v1::GuardRuleList {
    let list = wt_guard::RuleList::of_rules([rules]);
    let parts = u32::from(!list.is_empty());
    wt_proto::v1::GuardRuleList {
        name: list.name,
        rules: list.rules,
        kept: list.kept,
        left_out: list.left_out,
        part: parts,
        parts,
    }
}

#[test]
fn a_shell_with_webkit_is_handed_the_blockers_own_list_of_the_rules_in_force() {
    // A core as an app runs it, started with a suite's rules: the list is the first
    // thing the shell is asked for, before the web view of its first page.
    let mut config = fake_config();
    config.fake = Some(wt_proto::v1::FakeOptions {
        guard_rules: RULES.to_owned(),
        start_address: "https://news.example.com/story".to_owned(),
        ..wt_proto::v1::FakeOptions::default()
    });
    let mut shell = TestShell::start(&config);
    let answer = shell.request(request::Kind::OpenWindow(OpenWindow::default()));
    assert!(
        matches!(answer, response::Kind::WindowOpened(_)),
        "{answer:?}"
    );
    assert!(
        matches!(
            shell.host_requests[..],
            [
                host_request::Kind::GuardRuleList(_),
                host_request::Kind::WebViewCreate(_),
                ..
            ]
        ),
        "the list, then the web view"
    );
    let handed = lists_handed(&shell);
    assert_eq!(handed, [list_of(RULES)]);
    // A list as WebKit reads one, under a name made of it; every rule in it.
    assert!(handed[0].rules.starts_with("[{\"action\""), "JSON");
    assert!(handed[0].name.starts_with("guard-"));
    assert_eq!((handed[0].kept, handed[0].left_out), (3, 0));

    // Rules that are set: their list, by the time the request is answered. A rule
    // the list cannot say is counted; and rules that leave no list are none.
    set_rules(&mut shell, "||other.example.net^\n/banner\\d+/\n");
    set_rules(&mut shell, "/banner\\d+/");
    set_rules(&mut shell, RULES);
    let handed = lists_handed(&shell);
    assert_eq!(handed.len(), 4);
    assert_eq!(handed[1], list_of("||other.example.net^\n/banner\\d+/\n"));
    assert_eq!(handed[1].rules, list_of("||other.example.net^").rules);
    assert_eq!((handed[1].kept, handed[1].left_out), (1, 1));
    let none = &handed[2];
    assert_eq!((none.name.as_str(), none.rules.as_str()), ("", ""));
    assert_eq!((none.kept, none.left_out), (0, 1));
    assert_eq!(
        handed[3], handed[0],
        "the same rules, the same list and name"
    );
    // And the blocker has the same rules: both ways of acting, of one text.
    assert_eq!(
        guard(
            shell.handle,
            b"https://ads.tracker.example.net/show.js",
            PAGE,
            SCRIPT
        ),
        (0, WT_VERDICT_BLOCK)
    );
}

#[test]
fn a_shell_without_webkit_is_handed_no_list_and_its_blocker_has_the_rules() {
    let mut config = fake_config();
    config.engines[0].kind = wt_proto::v1::EngineKind::Chromium as i32;
    config.fake = Some(wt_proto::v1::FakeOptions {
        guard_rules: RULES.to_owned(),
        start_address: "https://news.example.com/story".to_owned(),
        ..wt_proto::v1::FakeOptions::default()
    });
    let mut shell = TestShell::start(&config);
    let answer = shell.request(request::Kind::OpenWindow(OpenWindow::default()));
    assert!(
        matches!(answer, response::Kind::WindowOpened(_)),
        "{answer:?}"
    );
    set_rules(&mut shell, RULES);
    assert!(lists_handed(&shell).is_empty());
    assert_eq!(
        guard(
            shell.handle,
            b"https://ads.tracker.example.net/show.js",
            PAGE,
            SCRIPT
        ),
        (0, WT_VERDICT_BLOCK)
    );
}

/// What the core says of the rules (079): the text, how many of its lines
/// are rules in force, and how many cannot be used.
fn rules_said(shell: &mut TestShell) -> (String, u32, u32) {
    let answer = shell.request(request::Kind::QueryGuardRules(
        wt_proto::v1::QueryGuardRules {},
    ));
    let response::Kind::GuardRules(rules) = answer else {
        panic!("the rules, not {answer:?}");
    };
    (rules.text, rules.in_force, rules.unused)
}

#[test]
fn a_persons_rules_are_counted_by_the_blocker_for_the_engine_the_shell_has() {
    // A comment; a rule either engine holds; a rule only the blocker itself
    // can hold, its pattern a regular expression WebKit's list cannot say; a
    // line that hides part of a page (080), in force on either; and one that
    // would put a script in a page, which Guard does not take.
    let text = "! mine\n||ads.tracker.example.net^\n/banner\\d+/\nexample.com##.box\nexample.com##+js(nowebrtc)\n";
    for (engine, in_force, unused) in [
        (wt_proto::v1::EngineKind::Webkit, 2, 2),
        (wt_proto::v1::EngineKind::Chromium, 3, 1),
    ] {
        let mut config = fake_config();
        config.engines[0].kind = engine as i32;
        let mut shell = TestShell::start(&config);
        assert_eq!(rules_said(&mut shell), (String::new(), 0, 0), "{engine:?}");

        set_rules(&mut shell, text);
        assert_eq!(
            rules_said(&mut shell),
            (text.to_owned(), in_force, unused),
            "{engine:?}"
        );
        // It is what is so. Where the rules are a list, the list has as many.
        if let Some(list) = lists_handed(&shell).last() {
            assert_eq!((list.kept, list.left_out), (2, 1));
            assert!(
                list.rules.contains("css-display-none"),
                "what hides is in the list"
            );
        }
        // And the blocker holds what is counted, on either.
        assert_eq!(
            guard(
                shell.handle,
                b"https://ads.tracker.example.net/show.js",
                PAGE,
                SCRIPT
            ),
            (0, WT_VERDICT_BLOCK)
        );

        // Counted again when they change; and asking hands nothing over.
        let handed = lists_handed(&shell).len();
        set_rules(
            &mut shell,
            "||other.example.net^\n@@||other.example.net/ok.js\n",
        );
        assert_eq!(
            rules_said(&mut shell),
            (
                "||other.example.net^\n@@||other.example.net/ok.js\n".to_owned(),
                2,
                0
            )
        );
        let after = lists_handed(&shell).len();
        let _ = rules_said(&mut shell);
        assert_eq!(lists_handed(&shell).len(), after);
        assert!(after >= handed);
    }
}

fn clean(
    handle: u64,
    web_view: u64,
    url: &[u8],
    page: &[u8],
    flags: u32,
    room: usize,
) -> (i32, String) {
    let navigation = WtNavigation {
        url: url.as_ptr(),
        url_len: url.len(),
        web_view_id: web_view,
        flags,
    };
    // Marked, so that a byte written past what is said to be written shows.
    let mut out = vec![b'#'; room];
    let mut len = usize::MAX;
    // SAFETY: the navigation, the room and the length are live, and each
    // address covers its length.
    let status = unsafe {
        wt_nav_clean(
            handle,
            &raw const navigation,
            page.as_ptr(),
            page.len(),
            out.as_mut_ptr(),
            out.len(),
            &raw mut len,
        )
    };
    assert!(len <= room, "{len} written into room for {room}");
    assert!(
        out[len..].iter().all(|byte| *byte == b'#'),
        "nothing is written past what is said"
    );
    (status, String::from_utf8(out[..len].to_vec()).unwrap())
}

/// A link a person pressed, that takes the whole page somewhere, with room
/// for all of it.
fn pressed(handle: u64, web_view: u64, url: &[u8], page: &[u8]) -> (i32, String) {
    clean(
        handle,
        web_view,
        url,
        page,
        WT_NAV_MAIN_FRAME | WT_NAV_USER_GESTURE,
        url.len(),
    )
}

const TAILED: &[u8] = b"https://shop.example.org/thing?utm_source=news&id=7&fbclid=AbC#part";
const CLEAN: &str = "https://shop.example.org/thing?id=7#part";

#[test]
fn a_pressed_link_to_another_site_is_answered_with_where_it_is_to_lead_instead() {
    let mut shell = TestShell::fake();
    let (_, web_view, _) = a_page_in_a_web_view(&mut shell);
    let handle = shell.handle;
    let as_written = (0, String::new());
    assert_eq!(
        pressed(handle, web_view, TAILED, PAGE),
        (0, CLEAN.to_owned())
    );
    // Nothing to take out; within the page's own site; no address of the web.
    assert_eq!(
        pressed(handle, web_view, CLEAN.as_bytes(), PAGE),
        as_written
    );
    assert_eq!(
        pressed(
            handle,
            web_view,
            b"https://www.example.com/next?utm_source=news",
            PAGE
        ),
        as_written
    );
    assert_eq!(
        pressed(
            handle,
            web_view,
            b"mailto:ada@example.org?utm_source=news",
            PAGE
        ),
        as_written
    );
    // Only a link that takes the whole page somewhere, and that a person pressed.
    for flags in [0, WT_NAV_MAIN_FRAME, WT_NAV_USER_GESTURE] {
        assert_eq!(
            clean(handle, web_view, TAILED, PAGE, flags, TAILED.len()),
            as_written,
            "{flags}"
        );
    }
    // A page of no site leads to another site wherever it leads; and a web view
    // that is not known is under everywhere's switch, which is on.
    assert_eq!(
        pressed(handle, web_view, TAILED, b"about:blank"),
        (0, CLEAN.to_owned())
    );
    assert_eq!(
        pressed(handle, web_view + 500, TAILED, PAGE),
        (0, CLEAN.to_owned())
    );
    // Room for exactly the clean address is room enough; a byte less is none, and
    // the link is then as it is written: nothing is cut short.
    let flags = WT_NAV_MAIN_FRAME | WT_NAV_USER_GESTURE;
    assert_eq!(
        clean(handle, web_view, TAILED, PAGE, flags, CLEAN.len()),
        (0, CLEAN.to_owned())
    );
    assert_eq!(
        clean(handle, web_view, TAILED, PAGE, flags, CLEAN.len() - 1),
        as_written
    );
    assert_eq!(clean(handle, web_view, TAILED, PAGE, flags, 0), as_written);
}

#[test]
fn the_question_about_a_pressed_link_fails_as_written() {
    let shell = TestShell::fake();
    let handle = shell.handle;
    let navigation = |url: *const u8, url_len: usize| WtNavigation {
        url,
        url_len,
        web_view_id: 1,
        flags: WT_NAV_MAIN_FRAME | WT_NAV_USER_GESTURE,
    };
    let ask = |handle: u64,
               navigation: *const WtNavigation,
               page: *const u8,
               page_len: usize,
               room: bool| {
        let mut out = [b'#'; 128];
        let mut len = usize::MAX;
        let out_pointer = if room {
            out.as_mut_ptr()
        } else {
            std::ptr::null_mut()
        };
        // SAFETY: the length is live; the navigation is NULL or live; each text
        // covers its length or is NULL, which is refused before anything is read;
        // the room is NULL or covers what it is said to.
        let status = unsafe {
            wt_nav_clean(
                handle,
                navigation,
                page,
                page_len,
                out_pointer,
                out.len(),
                &raw mut len,
            )
        };
        assert!(out.iter().all(|byte| *byte == b'#'), "nothing was written");
        (status, len)
    };
    let whole = navigation(TAILED.as_ptr(), TAILED.len());
    // The question as it should be is answered: only a failure writes nothing.
    assert_eq!(pressed(handle, 1, TAILED, PAGE), (0, CLEAN.to_owned()));
    assert_eq!(
        ask(handle, std::ptr::null(), PAGE.as_ptr(), PAGE.len(), true),
        (Status::NullArgument as i32, 0)
    );
    assert_eq!(
        ask(handle, &raw const whole, PAGE.as_ptr(), PAGE.len(), false),
        (Status::NullArgument as i32, 0)
    );
    // An address that is NULL with a length, and one that is not text.
    let no_url = navigation(std::ptr::null(), 5);
    assert_eq!(
        ask(handle, &raw const no_url, PAGE.as_ptr(), PAGE.len(), true),
        (Status::BadArgument as i32, 0)
    );
    assert_eq!(
        ask(handle, &raw const whole, std::ptr::null(), 5, true),
        (Status::BadArgument as i32, 0)
    );
    let not_text = [0xff_u8, 0xfe, 0xfd];
    let bad = navigation(not_text.as_ptr(), not_text.len());
    assert_eq!(
        ask(handle, &raw const bad, PAGE.as_ptr(), PAGE.len(), true),
        (Status::BadArgument as i32, 0)
    );
    // A core there is none of.
    assert_eq!(
        ask(
            handle + 500,
            &raw const whole,
            PAGE.as_ptr(),
            PAGE.len(),
            true
        ),
        (Status::UnknownCore as i32, 0)
    );
    // And with nowhere to say how much was written, nothing is.
    let mut out = [b'#'; 128];
    // SAFETY: the navigation and the room are live; the length is NULL, which is
    // refused before anything is read or written.
    let status = unsafe {
        wt_nav_clean(
            handle,
            &raw const whole,
            PAGE.as_ptr(),
            PAGE.len(),
            out.as_mut_ptr(),
            out.len(),
            std::ptr::null_mut(),
        )
    };
    assert_eq!(status, Status::NullArgument as i32);
    assert!(out.iter().all(|byte| *byte == b'#'));
}

#[test]
fn where_guard_is_off_for_the_page_a_pressed_link_is_as_written_from_the_next_question() {
    use wt_proto::v1::GuardSwitch::{Off, On, Unspecified};
    use wt_proto::v1::set_guard::Of;
    let mut shell = TestShell::fake();
    let (tab, web_view, space) = a_page_in_a_web_view(&mut shell);
    let handle = shell.handle;
    let cleaned = (0, CLEAN.to_owned());
    let as_written = (0, String::new());
    let other_page: &[u8] = b"https://www.example.net/";
    let here = |web_view: u64| pressed(handle, web_view, TAILED, PAGE);
    let elsewhere = || pressed(handle, web_view, TAILED, other_page);

    assert_eq!(here(web_view), cleaned);
    // Off everywhere: the very next link is as it is written, in this web view and
    // in one that is not known. On again: cleaned again.
    set_guard(&mut shell, Of::Everywhere(true), Off);
    assert_eq!(here(web_view), as_written);
    assert_eq!(here(web_view + 500), as_written);
    set_guard(&mut shell, Of::Everywhere(true), On);
    assert_eq!(here(web_view), cleaned);
    // Off for the Space: whatever page the web view shows; a web view that is not
    // known is under everywhere's switch, which is on.
    set_guard(&mut shell, Of::SpaceId(space), Off);
    assert_eq!(here(web_view), as_written);
    assert_eq!(elsewhere(), as_written);
    assert_eq!(here(web_view + 500), cleaned);
    // On for the site, in a Space that is off: that site's pages' links are
    // cleaned, and another site's pages' are not.
    set_guard(&mut shell, Of::TabId(tab), On);
    assert_eq!(here(web_view), cleaned);
    assert_eq!(elsewhere(), as_written);
    // The Space says nothing again: everywhere's, which is on.
    set_guard(&mut shell, Of::SpaceId(space), Unspecified);
    assert_eq!(elsewhere(), cleaned);
    // Off for the site alone.
    set_guard(&mut shell, Of::TabId(tab), Off);
    assert_eq!(here(web_view), as_written);
    assert_eq!(elsewhere(), cleaned);
}

#[test]
fn a_pressed_link_is_asked_about_from_many_threads_while_a_switch_is_turned() {
    use wt_proto::v1::GuardSwitch::{Off, On};
    use wt_proto::v1::set_guard::Of;
    const CLEANED: usize = 0;
    const AS_WRITTEN: usize = 1;
    let mut shell = TestShell::fake();
    let (_, web_view, _) = a_page_in_a_web_view(&mut shell);
    let handle = shell.handle;
    let askers = Askers::start(2, move || {
        move || match pressed(handle, web_view, TAILED, PAGE) {
            (0, clean) if clean == CLEAN => Some(CLEANED),
            (0, clean) if clean.is_empty() => Some(AS_WRITTEN),
            _ => None,
        }
    });
    for turn in 0..150 {
        set_guard(&mut shell, Of::Everywhere(true), Off);
        // The first turn each way is held until a thread has seen it.
        if turn == 0 {
            askers.see(AS_WRITTEN);
        }
        set_guard(&mut shell, Of::Everywhere(true), On);
        if turn == 0 {
            askers.see(CLEANED);
        }
    }
    let (counts, wrong) = askers.stop();
    assert_eq!(wrong, 0, "an answer is whole, or none");
    assert!(
        counts[CLEANED] > 0 && counts[AS_WRITTEN] > 0,
        "both were seen: {counts:?}"
    );
    assert_eq!(
        pressed(handle, web_view, TAILED, PAGE),
        (0, CLEAN.to_owned()),
        "the last switch set is the one in force"
    );
}

#[test]
fn several_cores_run_side_by_side() {
    let mut shells: Vec<TestShell> = (0..6).map(|_| TestShell::fake()).collect();
    for (index, shell) in shells.iter_mut().enumerate() {
        let payload = [u8::try_from(index).unwrap()];
        let response::Kind::Pong(pong) = shell.request(ping(&payload, false)) else {
            panic!("Ping answers Pong");
        };
        assert_eq!(pong.payload, payload);
        assert_eq!(
            nav(shell.handle, b"https://example.com/", 0),
            (0, WT_NAV_ALLOW)
        );
    }
    let handles: std::collections::BTreeSet<u64> =
        shells.iter().map(|shell| shell.handle).collect();
    assert_eq!(handles.len(), 6, "every core has its own handle");
}

#[test]
fn live_mode_writes_its_store_in_the_data_folder() {
    let folder = tempfile::tempdir().unwrap();
    let mut config = fake_config();
    config.test_mode = wt_proto::v1::TestMode::Live as i32;
    config.data_dir = folder
        .path()
        .join("WebTiger")
        .to_string_lossy()
        .into_owned();
    let mut shell = TestShell::start(&config);
    assert_ne!(shell.handle, 0);
    assert!(matches!(shell.next_event(), event::Kind::Status(_)));
    shell.stop();
    assert!(
        folder
            .path()
            .join("WebTiger")
            .join("webtiger.sqlite")
            .is_file()
    );
}

/// A portable file as an importer writes one (002 §6): one Space with a
/// Favourite, a Group of one Site, a Site whose address is a script, and a
/// tab; a link rule; and a note of the importer's own.
fn portable_file() -> String {
    use wt_import::{
        Archived, Icon, LinkRule, LoginSet, Match, Node, Note, Portable, Space, Tab, Target,
    };
    let site = |title: &str, address: &str| Node::Site {
        title: title.to_owned(),
        address: address.to_owned(),
        added_at: Some(5),
    };
    let mut file = Portable::new("arc");
    file.login_sets.push(LoginSet {
        key: "a".to_owned(),
        name: "Personal".to_owned(),
    });
    file.spaces.push(Space {
        name: "Work".to_owned(),
        icon: Some(Icon::Emoji("\u{1F4BC}".to_owned())),
        colour: Some("#0A84FF".to_owned()),
        login_set: "a".to_owned(),
        favourites: vec![site("Mail", "https://mail.example.com/")],
        sites: vec![
            Node::Group {
                name: "Clients".to_owned(),
                children: vec![site("Acme", "https://acme.example.com/")],
            },
            site("Script", "javascript:alert(1)"),
        ],
        tabs: vec![Tab {
            title: "News".to_owned(),
            address: "https://news.example.com/".to_owned(),
            last_active_at: Some(7),
        }],
    });
    file.link_rules.push(LinkRule {
        matching: Match::Contains,
        pattern: "meet".to_owned(),
        target: Target::QuickWindow,
        space: None,
    });
    // And a rule for the Space (087): an address that is this one.
    file.link_rules.push(LinkRule {
        matching: Match::Equals,
        pattern: "example.org/board".to_owned(),
        target: Target::Space,
        space: Some(0),
    });
    file.notes.push(Note {
        code: "arc.boosts".to_owned(),
        count: 2,
    });
    // Two tabs that were put away (086): one from the Space, with its time;
    // and one that says neither.
    file.archive.push(Archived {
        title: "Old page".to_owned(),
        address: "https://old.example.com/".to_owned(),
        archived_at: Some(1_722_643_200_000),
        space: Some(0),
    });
    file.archive.push(Archived {
        title: "Stray".to_owned(),
        address: "https://stray.example.com/".to_owned(),
        archived_at: None,
        space: None,
    });
    file.to_json()
}

fn read_import(shell: &mut TestShell, part: &[u8], last: bool) -> response::Kind {
    shell.request(request::Kind::ReadImport(wt_proto::v1::ReadImport {
        part: part.to_vec(),
        last,
    }))
}

fn error_code_of(answer: response::Kind) -> String {
    match answer {
        response::Kind::Error(error) => error.code,
        other => panic!("expected an error, got {other:?}"),
    }
}

#[test]
fn a_portable_file_is_read_through_the_core_and_made_into_spaces() {
    // The core a shell starts has the portable file's own reader (085): a
    // file as an importer writes it, handed over in two parts.
    let mut shell = TestShell::fake();
    let file = portable_file();
    let (first, second) = file.as_bytes().split_at(file.len() / 2);
    assert!(matches!(
        read_import(&mut shell, first, false),
        response::Kind::Ack(_)
    ));
    let response::Kind::ImportRead(said) = read_import(&mut shell, second, true) else {
        panic!("the last part is answered with what the file holds");
    };
    assert_eq!(said.source, "arc");
    assert_eq!(said.space_names, ["Work"]);
    assert_eq!(
        (said.groups, said.sites, said.favourites, said.tabs),
        (1, 1, 1, 1)
    );
    // What was put away is handed over by the reader too (086); and the
    // file's rules (087): the one for the Space would be kept, and the one
    // for another app's small window not.
    assert_eq!(said.archived, 2);
    assert_eq!(said.link_rules, 1);
    assert_eq!(
        said.left_out
            .iter()
            .map(|note| format!("{}={}", note.code, note.count))
            .collect::<Vec<_>>(),
        [
            "import.addresses_refused=1",
            "import.link_rules=1",
            "file.arc.boosts=2"
        ]
    );
    // Told to, it makes the Space: after the app's own, with the colour
    // nearest its own and its icon.
    let response::Kind::ImportApplied(applied) =
        shell.request(request::Kind::ApplyImport(wt_proto::v1::ApplyImport {}))
    else {
        panic!("ApplyImport answers ImportApplied");
    };
    let response::Kind::SpacesPage(page) =
        shell.request(request::Kind::QuerySpaces(wt_proto::v1::QuerySpaces {}))
    else {
        panic!("QuerySpaces answers SpacesPage");
    };
    assert_eq!(page.spaces.len(), 2);
    let made = &page.spaces[1];
    assert_eq!(applied.space_ids, [made.space_id]);
    assert_eq!(
        (made.name.as_str(), made.colour.as_str(), made.icon.as_str()),
        ("Work", "blue", "\u{1F4BC}")
    );
    // Its Archive has what the file says was put away, the newest first:
    // the one with no time, which has the time of the import, and the one
    // with the time the file gave it.
    let response::Kind::WindowOpened(window) =
        shell.request(request::Kind::OpenWindow(OpenWindow::default()))
    else {
        panic!("OpenWindow answers WindowOpened");
    };
    assert!(matches!(
        shell.request(request::Kind::SwitchSpace(wt_proto::v1::SwitchSpace {
            window_id: window.window_id,
            space_id: made.space_id,
        })),
        response::Kind::Ack(_)
    ));
    let response::Kind::ArchivePage(archive) =
        shell.request(request::Kind::QueryArchive(wt_proto::v1::QueryArchive {
            window_id: window.window_id,
            before: 0,
            limit: 0,
        }))
    else {
        panic!("QueryArchive answers ArchivePage");
    };
    assert_eq!(
        archive
            .entries
            .iter()
            .map(|entry| entry.title.as_str())
            .collect::<Vec<_>>(),
        ["Stray", "Old page"]
    );
    assert_eq!(archive.entries[1].url, "https://old.example.com/");
    assert_eq!(archive.entries[1].tidied_at, 1_722_643_200_000);
    // And the file's rule for the Space is a rule for the Space made of it.
    let response::Kind::LinkRules(rules) = shell.request(request::Kind::QueryLinkRules(
        wt_proto::v1::QueryLinkRules {},
    )) else {
        panic!("QueryLinkRules answers LinkRules");
    };
    assert_eq!(
        rules
            .rules
            .iter()
            .map(|rule| (rule.pattern.as_str(), rule.how, rule.space_id))
            .collect::<Vec<_>>(),
        [(
            "example.org/board",
            i32::from(wt_proto::v1::LinkRuleHow::Is),
            made.space_id
        )]
    );

    // What is no portable file is refused by the reader's own codes: bytes
    // that are no text, text that is no such file, and a file written by a
    // later WebTiger.
    assert_eq!(
        error_code_of(read_import(&mut shell, &[0xFF, 0xFE], true)),
        "portable.malformed"
    );
    assert_eq!(
        error_code_of(read_import(&mut shell, b"not json", true)),
        "portable.malformed"
    );
    assert_eq!(
        error_code_of(read_import(&mut shell, b"{\"format\":\"another\"}", true)),
        "portable.wrong_format"
    );
    let later = file.replacen("\"version\": 1", "\"version\": 99", 1);
    assert_ne!(later, file, "the file says its version");
    assert_eq!(
        error_code_of(read_import(&mut shell, later.as_bytes(), true)),
        "portable.newer"
    );
    // None of them made anything.
    let response::Kind::SpacesPage(page) =
        shell.request(request::Kind::QuerySpaces(wt_proto::v1::QuerySpaces {}))
    else {
        panic!("QuerySpaces answers SpacesPage");
    };
    assert_eq!(page.spaces.len(), 2);
}
