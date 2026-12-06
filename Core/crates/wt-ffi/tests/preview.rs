//! The fast path's question about a Preview (100), through the C ABI, of a
//! real core: what it answers for a Site's page, a Preview's, and any other.
#![allow(
    unsafe_code,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "the tests call the C ABI, and their helpers fail the test the way assertions do"
)]

mod support;

use support::TestShell;
use webtiger_core::{
    Status, WT_NAV_LINK, WT_NAV_MAIN_FRAME, WT_NAV_USER_GESTURE, WT_PREVIEW_BACK, WT_PREVIEW_NONE,
    WT_PREVIEW_OPEN, WtNavigation, wt_nav_preview,
};
use wt_proto::v1::{
    EngineEvent, KeepTab, LoadState, NavigationCommitted, NavigationFinished, OpenWindow,
    PreviewRequested, SubmitAddress, Subscribe, WindowSnapshot, WindowTopic, engine_event, event,
    host_request, request, response, snapshot, subscribe,
};

/// The page the Site shows.
const PAGE: &str = "https://mail.example.com/inbox";
/// A link to another site.
const LINK: &str = "https://shop.example.org/order";
/// A page of the Site's site, that a Preview's page goes back to.
const BACK: &str = "https://mail.example.com/signed-in";
/// What a link a person pressed, for the whole page, is said to be.
const PRESSED: u32 = WT_NAV_MAIN_FRAME | WT_NAV_USER_GESTURE | WT_NAV_LINK;

/// The fast path's answer for a navigation: its status, and the verdict.
fn preview(handle: u64, web_view: u64, url: &str, page_url: &str, flags: u32) -> (i32, u32) {
    let navigation = WtNavigation {
        url: url.as_ptr(),
        url_len: url.len(),
        web_view_id: web_view,
        flags,
    };
    let mut verdict = 99;
    // SAFETY: the navigation and the verdict are live, and each address
    // covers its length.
    let status = unsafe {
        wt_nav_preview(
            handle,
            &raw const navigation,
            page_url.as_ptr(),
            page_url.len(),
            &raw mut verdict,
        )
    };
    (status, verdict)
}

/// Waits for a snapshot of the window that says this.
fn window_until(shell: &mut TestShell, says: impl Fn(&WindowSnapshot) -> bool) -> WindowSnapshot {
    loop {
        let event::Kind::Snapshot(snapshot) = shell.next_event() else {
            continue;
        };
        let Some(snapshot::Model::Window(window)) = snapshot.model else {
            continue;
        };
        if says(&window) {
            return window;
        }
    }
}

/// A window whose one tab is a Site, its page arrived in a web view: the
/// window, and the Site's web view.
fn a_site(shell: &mut TestShell) -> (u64, u64) {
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
    window_until(shell, |window| {
        window
            .tab
            .as_ref()
            .is_some_and(|tab| tab.load_state() == LoadState::Idle && tab.address.is_some())
    });
    let answer = shell.request(request::Kind::KeepTab(KeepTab {
        tab_id: opened.tab_id,
    }));
    assert!(matches!(answer, response::Kind::Ack(_)), "{answer:?}");
    // The fast path is told before the window is: once the window says the
    // tab is a Site, so does the fast path.
    window_until(shell, |window| {
        window.tab.as_ref().is_some_and(|tab| tab.kept)
    });
    (opened.window_id, web_view)
}

#[test]
fn a_sites_page_opens_a_preview_for_a_link_pressed_to_another_site_and_no_more() {
    let mut shell = TestShell::fake();
    let handle = shell.handle;
    let (_, web_view) = a_site(&mut shell);
    let ok = Status::Ok as i32;

    assert_eq!(
        preview(handle, web_view, LINK, PAGE, PRESSED),
        (ok, WT_PREVIEW_OPEN)
    );
    // Within the site, a frame's, with no press, and a form or a script's: none.
    assert_eq!(
        preview(handle, web_view, BACK, PAGE, PRESSED),
        (ok, WT_PREVIEW_NONE)
    );
    for flags in [
        WT_NAV_USER_GESTURE | WT_NAV_LINK,
        WT_NAV_MAIN_FRAME | WT_NAV_LINK,
        WT_NAV_MAIN_FRAME | WT_NAV_USER_GESTURE,
    ] {
        assert_eq!(
            preview(handle, web_view, LINK, PAGE, flags),
            (ok, WT_PREVIEW_NONE),
            "{flags}"
        );
    }
    // A web view the core has not said is a Site's is none's.
    assert_eq!(
        preview(handle, web_view + 500, LINK, PAGE, PRESSED),
        (ok, WT_PREVIEW_NONE)
    );
}

#[test]
fn a_previews_page_going_back_to_the_site_its_link_was_pressed_in_goes_back() {
    let mut shell = TestShell::fake();
    let handle = shell.handle;
    let (_, web_view) = a_site(&mut shell);
    shell.report(EngineEvent {
        web_view_id: web_view,
        kind: Some(engine_event::Kind::PreviewRequested(PreviewRequested {
            url: LINK.to_owned(),
            from: "https://mail.example.com".to_owned(),
        })),
    });
    let over = window_until(&mut shell, |window| window.preview.is_some())
        .preview
        .expect("a Preview")
        .web_view_id;
    let ok = Status::Ok as i32;

    // By any means: with a press or none.
    for flags in [WT_NAV_MAIN_FRAME, PRESSED] {
        assert_eq!(
            preview(handle, over, BACK, LINK, flags),
            (ok, WT_PREVIEW_BACK),
            "{flags}"
        );
    }
    // Its own links to other sites, and its frames, go where they lead.
    assert_eq!(
        preview(handle, over, "https://example.net/", LINK, PRESSED),
        (ok, WT_PREVIEW_NONE)
    );
    assert_eq!(
        preview(handle, over, BACK, LINK, WT_NAV_USER_GESTURE),
        (ok, WT_PREVIEW_NONE)
    );
}

#[test]
fn the_question_fails_to_none() {
    let mut shell = TestShell::fake();
    let handle = shell.handle;
    let (_, web_view) = a_site(&mut shell);

    // An address that is not UTF-8, and arguments that are not there.
    let navigation = WtNavigation {
        url: b"\xff\xfe".as_ptr(),
        url_len: 2,
        web_view_id: web_view,
        flags: PRESSED,
    };
    let mut verdict = 99;
    // SAFETY: all is live, and each address covers its length.
    let status = unsafe {
        wt_nav_preview(
            handle,
            &raw const navigation,
            PAGE.as_ptr(),
            PAGE.len(),
            &raw mut verdict,
        )
    };
    assert_eq!(
        (status, verdict),
        (Status::BadArgument as i32, WT_PREVIEW_NONE)
    );
    let mut verdict = 99;
    // SAFETY: a NULL navigation is the call's to refuse.
    let status = unsafe {
        wt_nav_preview(
            handle,
            std::ptr::null(),
            PAGE.as_ptr(),
            PAGE.len(),
            &raw mut verdict,
        )
    };
    assert_eq!(
        (status, verdict),
        (Status::NullArgument as i32, WT_PREVIEW_NONE)
    );
    let navigation = WtNavigation {
        url: LINK.as_ptr(),
        url_len: LINK.len(),
        web_view_id: web_view,
        flags: PRESSED,
    };
    // SAFETY: a NULL page with a length is the call's to refuse; with none,
    // it is a page of no address, with no site to leave.
    let status = unsafe {
        wt_nav_preview(
            handle,
            &raw const navigation,
            std::ptr::null(),
            PAGE.len(),
            &raw mut verdict,
        )
    };
    assert_eq!(
        (status, verdict),
        (Status::BadArgument as i32, WT_PREVIEW_NONE)
    );
    assert_eq!(
        preview(handle, web_view, LINK, "", PRESSED),
        (Status::Ok as i32, WT_PREVIEW_NONE)
    );
    // SAFETY: a NULL verdict is the call's to refuse.
    let status = unsafe {
        wt_nav_preview(
            handle,
            &raw const navigation,
            PAGE.as_ptr(),
            PAGE.len(),
            std::ptr::null_mut(),
        )
    };
    assert_eq!(status, Status::NullArgument as i32);
    // No core: none.
    assert_eq!(
        preview(0, web_view, LINK, PAGE, PRESSED),
        (Status::UnknownCore as i32, WT_PREVIEW_NONE)
    );
    assert_eq!(shell.stop(), Status::Ok as i32);
    assert_eq!(
        preview(handle, web_view, LINK, PAGE, PRESSED),
        (Status::UnknownCore as i32, WT_PREVIEW_NONE)
    );
}
