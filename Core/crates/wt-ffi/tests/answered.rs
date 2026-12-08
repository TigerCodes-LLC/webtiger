//! What the core changes once a shell has answered it is published at once,
//! on the core's own thread: a window is not left saying what was so before
//! the answer until the shell happens to send something else. Through the C
//! ABI, with a page's ask to be printed (105) whose panel the shell could
//! not show.
#![allow(
    unsafe_code,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "the tests call the C ABI, and their helpers fail the test the way assertions do"
)]

mod support;

use support::{PATIENCE, TestShell};
use wt_proto::v1::{
    EngineEvent, Envelope, Error, HostResponse, NavigationCommitted, NavigationFinished,
    OpenWindow, PrintAsked, SubmitAddress, Subscribe, WindowSnapshot, WindowTopic, engine_event,
    envelope, event, host_request, host_response, request, response, snapshot, subscribe,
};

const PAGE: &str = "https://mail.example.com/inbox";

/// A window's snapshot, from an envelope that is one.
fn window_of(envelope: &Envelope) -> Option<WindowSnapshot> {
    let Some(envelope::Body::Event(event)) = &envelope.body else {
        return None;
    };
    let Some(event::Kind::Snapshot(snapshot)) = &event.kind else {
        return None;
    };
    match &snapshot.model {
        Some(snapshot::Model::Window(window)) => Some(window.clone()),
        _ => None,
    }
}

/// Waits for a snapshot of the window that says this, answering what the
/// shell is asked on the way.
fn window_until(shell: &mut TestShell, says: impl Fn(&WindowSnapshot) -> bool) {
    loop {
        let event::Kind::Snapshot(snapshot) = shell.next_event() else {
            continue;
        };
        if let Some(snapshot::Model::Window(window)) = snapshot.model
            && says(&window)
        {
            return;
        }
    }
}

#[test]
fn a_windows_state_after_a_shells_answer_is_published_with_nothing_else_sent() {
    let mut shell = TestShell::fake();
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
        text: PAGE.to_owned(),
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
            url: PAGE.to_owned(),
        }),
        engine_event::Kind::NavigationFinished(NavigationFinished {}),
    ] {
        shell.report(EngineEvent {
            web_view_id: web_view,
            kind: Some(kind),
        });
    }
    window_until(&mut shell, |window| window.printable);

    // The page asks to be printed; the shell is asked for its panel, and the
    // window says it may print nothing else meanwhile.
    shell.answer_host = false;
    shell.report(EngineEvent {
        web_view_id: web_view,
        kind: Some(engine_event::Kind::PrintAsked(PrintAsked {
            origin: "https://mail.example.com".to_owned(),
            top_frame: true,
        })),
    });
    let mut asked = None;
    let mut busy = false;
    while asked.is_none() || !busy {
        let envelope = shell
            .try_next(PATIENCE)
            .expect("the core asks for the panel, and says the window is printing");
        if let Some(envelope::Body::HostRequest(request)) = &envelope.body
            && let Some(host_request::Kind::ShowPrint(show)) = &request.kind
        {
            assert_eq!(show.web_view_id, web_view);
            asked = Some(envelope.id);
        }
        busy |= window_of(&envelope).is_some_and(|window| !window.printable);
    }

    // It cannot show one. Nothing else is sent: the window says so all the
    // same, and at once.
    let status = shell.send_envelope(&Envelope {
        id: asked.expect("asked for the panel"),
        body: Some(envelope::Body::HostResponse(HostResponse {
            kind: Some(host_response::Kind::Error(Error {
                code: "print.failed".to_owned(),
                ..Error::default()
            })),
        })),
    });
    assert_eq!(status, 0, "wt_core_send");
    let mut free = false;
    while !free {
        let envelope = shell
            .try_next(PATIENCE)
            .expect("the window says it may print again, with nothing more sent");
        free = window_of(&envelope).is_some_and(|window| window.printable);
    }
}
