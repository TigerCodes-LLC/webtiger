//! Printing a page, and saving it as a PDF (105), through the contract,
//! against the scripted engine: what may be printed, one thing at a time in
//! a window; what the job and the file are called; a PDF as a download; and
//! a page's own asks, which are honoured only from its own site, with
//! nothing else open, and not too often.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test's helpers fail the test the way its assertions do"
)]

use std::time::Duration;

use wt_app::PRINT_WAITS;
use wt_proto::v1::{
    ActivateTab, CreateSpace, DialogKind, DownloadEntry, DownloadState, MoveTabToSpace,
    MoveTabToWindow, OpenAddress, PrintPage, QueryDownloads, SavePageAsPdf, SleepOthers, Subscribe,
    SwitchSpace, TabView, WindowTopic, host_request, request, response, subscribe,
};
use wt_testkit::{FakeEngine, FakeShell, run};

const PAGE: &str = "https://www.example.com/";
const PAGE_ORIGIN: &str = "https://www.example.com";
const NEXT: &str = "https://www.example.com/next";
const ORDER: &str = "https://shop.example.com/orders/42?token=secret";
const UNTITLED: &str = "https://www.example.org/untitled";
const OTHER: &str = "https://news.example.net/";
const POPUP: &str = "https://www.example.com/receipt";
const BROKEN: &str = "https://broken.example.com/";
const EXPIRED: &str = "https://expired.example.com/";

fn web(shell: &mut FakeShell) {
    for (url, title) in [
        (PAGE, "Example"),
        (NEXT, "Next"),
        (ORDER, "  Your order  "),
        (UNTITLED, ""),
        (OTHER, "News"),
        (POPUP, "Receipt"),
    ] {
        shell.engine.page(url, title);
    }
    shell.engine.fail(BROKEN, "net.dns");
    shell
        .engine
        .untrusted(EXPIRED, "Expired", "net.cert_expired");
}

/// A window whose one tab shows a page: the window, the tab, the
/// subscription and the tab's web view.
async fn a_page(shell: &mut FakeShell, url: &str) -> (u64, u64, u64, u64) {
    web(shell);
    let (window, tab, subscription) = shell.open_window().await;
    shell.submit(tab, url).await;
    let web_view = front(shell, subscription).web_view_id;
    (window, tab, subscription, web_view)
}

/// The tab in front, whole.
fn front(shell: &FakeShell, subscription: u64) -> TabView {
    shell.window(subscription).tab.expect("a window has a tab")
}

fn printable(shell: &FakeShell, subscription: u64) -> bool {
    shell.window(subscription).printable
}

async fn print(shell: &mut FakeShell, tab: u64) -> response::Kind {
    shell
        .request(request::Kind::PrintPage(PrintPage { tab_id: tab }))
        .await
}

async fn save_as_pdf(shell: &mut FakeShell, tab: u64, download: u64) -> response::Kind {
    shell
        .request(request::Kind::SavePageAsPdf(SavePageAsPdf {
            tab_id: tab,
            download_id: download,
        }))
        .await
}

fn acked(answer: &response::Kind) {
    assert!(matches!(answer, response::Kind::Ack(_)), "{answer:?}");
}

/// A refusal's code and the field it names.
fn refused(answer: response::Kind) -> (String, String) {
    match answer {
        response::Kind::Error(error) => (error.code, error.field),
        other => panic!("expected a refusal, got {other:?}"),
    }
}

/// The panels the shell was asked to show, in order: the web view and the
/// job's name.
fn panels(shell: &FakeShell) -> Vec<(u64, String)> {
    shell.engine.prints.clone()
}

/// The shell says the panel shown for a web view's page was closed.
async fn closed(shell: &mut FakeShell, web_view: u64, printed: bool) {
    shell.report(FakeEngine::print_ended(web_view, printed));
    shell.settle().await;
}

/// A web view's page calls `print()` in a frame of `origin`.
async fn asks(shell: &mut FakeShell, web_view: u64, origin: &str, top_frame: bool) {
    shell.report(FakeEngine::print_asked(web_view, origin, top_frame));
    shell.settle().await;
}

/// Moves a tab to the end of another window's tabs (097).
async fn move_to_window(shell: &mut FakeShell, tab: u64, window: u64) {
    let answer = shell
        .request(request::Kind::MoveTabToWindow(MoveTabToWindow {
            tab_id: tab,
            window_id: window,
            to: None,
        }))
        .await;
    acked(&answer);
}

/// How many panels a page's asks have brought, as it asks once more.
async fn shown_after_asking(shell: &mut FakeShell, web_view: u64) -> usize {
    asks(shell, web_view, PAGE_ORIGIN, true).await;
    panels(shell).len()
}

/// A window's downloads, newest first.
async fn downloads(shell: &mut FakeShell, window: u64) -> Vec<DownloadEntry> {
    let answer = shell
        .request(request::Kind::QueryDownloads(QueryDownloads {
            window_id: window,
            before_id: 0,
            limit: 0,
        }))
        .await;
    match answer {
        response::Kind::DownloadsPage(page) => page.downloads,
        other => panic!("QueryDownloads answers DownloadsPage, not {other:?}"),
    }
}

/// Each download's name, kind and how it stands.
async fn standing(shell: &mut FakeShell, window: u64) -> Vec<(String, String, String)> {
    downloads(shell, window)
        .await
        .into_iter()
        .map(|download| {
            let state = match download.state() {
                DownloadState::Coming => "coming".to_owned(),
                DownloadState::Finished => "finished".to_owned(),
                DownloadState::Failed => download.error_code.clone(),
                DownloadState::Unspecified => panic!("a download has a state"),
            };
            (download.file_name, download.mime_type, state)
        })
        .collect()
}

async fn subscribe_to(shell: &mut FakeShell, window: u64) -> u64 {
    let answer = shell
        .request(request::Kind::Subscribe(Subscribe {
            topic: Some(subscribe::Topic::Window(WindowTopic { window_id: window })),
        }))
        .await;
    let response::Kind::Subscribed(subscribed) = answer else {
        panic!("subscribed, not {answer:?}");
    };
    subscribed.subscription_id
}

// What may be printed

#[test]
fn a_page_of_the_web_in_front_is_printed_with_the_systems_panel_one_thing_at_a_time() {
    run(async {
        let mut shell = FakeShell::fake();
        let (window, tab, subscription, web_view) = a_page(&mut shell, PAGE).await;
        assert!(printable(&shell, subscription));

        acked(&print(&mut shell, tab).await);
        assert_eq!(panels(&shell), [(web_view, "Example".to_owned())]);
        // Open: nothing else is printed in the window, nor saved as a PDF.
        assert!(!printable(&shell, subscription));
        assert_eq!(
            refused(print(&mut shell, tab).await),
            ("print.busy".to_owned(), String::new())
        );
        assert_eq!(
            refused(save_as_pdf(&mut shell, tab, 7).await).0,
            "print.busy"
        );
        assert!(shell.engine.pdfs.is_empty());
        assert_eq!(panels(&shell).len(), 1);
        // Nor another page brought in front meanwhile, by the person or at
        // its own ask.
        let news = shell.open_tab(window, OTHER).await;
        let news_view = front(&shell, subscription).web_view_id;
        assert_eq!(front(&shell, subscription).tab_id, news);
        assert!(!printable(&shell, subscription));
        assert_eq!(refused(print(&mut shell, news).await).0, "print.busy");
        asks(&mut shell, news_view, "https://news.example.net", true).await;
        assert_eq!(panels(&shell).len(), 1);
        acked(
            &shell
                .request(request::Kind::ActivateTab(ActivateTab {
                    tab_id: tab,
                    ..ActivateTab::default()
                }))
                .await,
        );

        // Closed, whether it printed or not, the window may print again.
        closed(&mut shell, web_view, false).await;
        assert!(printable(&shell, subscription));
        acked(&print(&mut shell, tab).await);
        assert_eq!(panels(&shell).len(), 2);
        closed(&mut shell, web_view, true).await;
        assert!(printable(&shell, subscription));
        assert_eq!(shell.pending_host_requests(), 0);
    });
}

#[test]
fn what_is_no_committed_page_of_the_web_may_not_be_printed() {
    run(async {
        let mut shell = FakeShell::fake();
        web(&mut shell);
        let (window, tab, subscription) = shell.open_window().await;
        // A tab with no page yet.
        assert!(!printable(&shell, subscription));
        assert_eq!(
            refused(print(&mut shell, tab).await),
            ("print.no_page".to_owned(), "tab_id".to_owned())
        );
        // A page, and then a load that failed: the app draws the failure in
        // the page's place.
        shell.submit(tab, PAGE).await;
        assert!(printable(&shell, subscription));
        shell.submit(tab, BROKEN).await;
        assert!(!printable(&shell, subscription));
        assert_eq!(refused(print(&mut shell, tab).await).0, "print.no_page");
        // Nor a certificate's error (021), which it draws there too.
        shell.submit(tab, PAGE).await;
        shell.submit(tab, EXPIRED).await;
        assert!(!printable(&shell, subscription));
        assert_eq!(refused(print(&mut shell, tab).await).0, "print.no_page");
        // A tab there is none of.
        assert_eq!(
            refused(print(&mut shell, 9_999).await),
            ("tab.unknown".to_owned(), "tab_id".to_owned())
        );
        assert_eq!(
            refused(save_as_pdf(&mut shell, 9_999, 7).await).0,
            "tab.unknown"
        );
        assert!(panels(&shell).is_empty());
        assert!(shell.engine.pdfs.is_empty());
        assert!(standing(&mut shell, window).await.is_empty());
    });
}

#[test]
fn a_page_that_is_not_the_webs_or_whose_renderer_has_gone_may_not_be_printed() {
    run(async {
        let mut shell = FakeShell::fake();
        let (_, tab, subscription, web_view) = a_page(&mut shell, PAGE).await;
        // The page sends itself to a page of no site's.
        shell.report(FakeEngine::navigation_committed(web_view, "about:blank"));
        shell.settle().await;
        assert!(!printable(&shell, subscription));
        assert_eq!(refused(print(&mut shell, tab).await).0, "print.no_page");

        shell.submit(tab, PAGE).await;
        assert!(printable(&shell, subscription));
        shell.report(FakeEngine::renderer_gone(web_view));
        shell.settle().await;
        assert!(!printable(&shell, subscription));
        assert_eq!(refused(print(&mut shell, tab).await).0, "print.no_page");
        assert!(panels(&shell).is_empty());
    });
}

#[test]
fn a_tab_asleep_or_on_its_way_back_from_a_sleep_may_not_be_printed() {
    run(async {
        let mut shell = FakeShell::fake();
        let (window, first, subscription, _) = a_page(&mut shell, PAGE).await;
        shell.open_tab(window, OTHER).await;
        let answer = shell
            .request(request::Kind::SleepOthers(SleepOthers {
                window_id: window,
            }))
            .await;
        acked(&answer);
        assert_eq!(refused(print(&mut shell, first).await).0, "print.no_page");

        // In front again, with the shell slow to begin anything: the tab is
        // woken, and its page has not arrived.
        shell.hold_host = true;
        shell.send(request::Kind::ActivateTab(ActivateTab {
            tab_id: first,
            chosen_while_typing: false,
        }));
        shell.settle().await;
        assert_eq!(front(&shell, subscription).tab_id, first);
        assert!(!printable(&shell, subscription));
        let asked = shell.send(request::Kind::PrintPage(PrintPage { tab_id: first }));
        shell.settle().await;
        assert_eq!(
            shell
                .take_response(asked)
                .map(refused)
                .map(|(code, _)| code),
            Some("print.no_page".to_owned())
        );

        // Its page arrives.
        shell.release_host();
        shell.settle().await;
        assert!(printable(&shell, subscription));
        acked(&print(&mut shell, first).await);
    });
}

#[test]
fn a_page_may_be_printed_while_it_is_still_loading_and_a_tab_behind_may_not_be() {
    run(async {
        let mut shell = FakeShell::fake();
        let (window, tab, subscription, web_view) = a_page(&mut shell, PAGE).await;
        // The page starts a load of its own: the page that is there is what
        // is printed (105 D6).
        shell.report(FakeEngine::navigation_started(web_view, NEXT));
        shell.settle().await;
        assert!(printable(&shell, subscription));
        acked(&print(&mut shell, tab).await);
        closed(&mut shell, web_view, false).await;

        // Another tab in front: the first is behind, and is not the page the
        // window shows.
        let other = shell.open_tab(window, OTHER).await;
        let other_view = front(&shell, subscription).web_view_id;
        assert_eq!(refused(print(&mut shell, tab).await).0, "print.no_page");
        assert!(printable(&shell, subscription));
        acked(&print(&mut shell, other).await);
        assert_eq!(
            panels(&shell).last(),
            Some(&(other_view, "News".to_owned()))
        );
        closed(&mut shell, other_view, false).await;
    });
}

#[test]
fn of_a_split_the_page_in_use_is_printed_and_the_other_is_not() {
    run(async {
        let mut shell = FakeShell::fake();
        let (window, first, subscription, _) = a_page(&mut shell, PAGE).await;
        let second = shell.open_tab(window, OTHER).await;
        let answer = shell
            .request(request::Kind::SplitTab(wt_proto::v1::SplitTab {
                tab_id: second,
                beside_tab_id: first,
            }))
            .await;
        let response::Kind::SplitMade(made) = answer else {
            panic!("a split, not {answer:?}");
        };
        let in_use = made.tab_id;
        let other = if in_use == first { second } else { first };
        assert_eq!(shell.window(subscription).panes.len(), 2);

        assert!(printable(&shell, subscription));
        assert_eq!(refused(print(&mut shell, other).await).0, "print.no_page");
        acked(&print(&mut shell, in_use).await);
        let printing = front(&shell, subscription).web_view_id;
        assert_eq!(panels(&shell).len(), 1);
        assert_eq!(panels(&shell)[0].0, printing);
        closed(&mut shell, printing, false).await;

        // The page in use asks while the other pane's page says something
        // to the person: dropped, as with its own.
        let beside = shell
            .window(subscription)
            .panes
            .iter()
            .find(|pane| pane.tab_id == other)
            .map(|pane| pane.web_view_id)
            .expect("the other pane");
        let (origin, beside_origin) = if in_use == first {
            (PAGE_ORIGIN, "https://news.example.net")
        } else {
            ("https://news.example.net", PAGE_ORIGIN)
        };
        shell.report(FakeEngine::dialog_requested(
            beside,
            1,
            beside_origin,
            DialogKind::Alert,
            "Hello",
            "",
        ));
        shell.settle().await;
        asks(&mut shell, printing, origin, true).await;
        assert_eq!(panels(&shell).len(), 1);
    });
}

#[test]
fn over_a_site_its_previews_page_is_the_one_printed() {
    run(async {
        let mut shell = FakeShell::fake();
        let (window, site, subscription, web_view) = a_page(&mut shell, PAGE).await;
        acked(&shell.keep_tab(site).await);
        shell.report(FakeEngine::preview_requested(web_view, OTHER, PAGE_ORIGIN));
        shell.settle().await;
        let preview = shell
            .window(subscription)
            .preview
            .expect("a link pressed in a Site's page opens a Preview");

        assert!(printable(&shell, subscription));
        assert_eq!(refused(print(&mut shell, site).await).0, "print.no_page");
        acked(&print(&mut shell, preview.tab_id).await);
        assert_eq!(panels(&shell), [(preview.web_view_id, "News".to_owned())]);
        closed(&mut shell, preview.web_view_id, false).await;

        // Its page asks while it says something to the person: dropped.
        shell.report(FakeEngine::dialog_requested(
            preview.web_view_id,
            1,
            "https://news.example.net",
            DialogKind::Alert,
            "Hello",
            "",
        ));
        shell.settle().await;
        asks(
            &mut shell,
            preview.web_view_id,
            "https://news.example.net",
            true,
        )
        .await;
        assert_eq!(panels(&shell).len(), 1);

        // Closed, the Site's page is the one shown again.
        acked(
            &shell
                .request(request::Kind::ClosePreview(wt_proto::v1::ClosePreview {
                    window_id: window,
                }))
                .await,
        );
        acked(&print(&mut shell, site).await);
        assert_eq!(panels(&shell).last().map(|panel| panel.0), Some(web_view));
    });
}

#[test]
fn a_quick_windows_one_page_is_the_one_printed() {
    run(async {
        let mut shell = FakeShell::fake();
        let (window, _, _, _) = a_page(&mut shell, PAGE).await;
        let answer = shell
            .request(request::Kind::OpenAddress(OpenAddress {
                window_id: window,
                url: OTHER.to_owned(),
                draws_quick_window: true,
            }))
            .await;
        let response::Kind::QuickWindowOpened(opened) = answer else {
            panic!("a Quick window, not {answer:?}");
        };
        let shown = subscribe_to(&mut shell, opened.window_id).await;
        assert!(shell.window(shown).quick_window);
        assert!(printable(&shell, shown));
        acked(&print(&mut shell, opened.tab_id).await);
        let web_view = front(&shell, shown).web_view_id;
        assert_eq!(panels(&shell), [(web_view, "News".to_owned())]);
        assert!(!printable(&shell, shown));
        closed(&mut shell, web_view, false).await;
        assert!(printable(&shell, shown));
    });
}

#[test]
fn a_tab_closed_while_its_page_is_printed_leaves_its_window_free_to_print() {
    run(async {
        let mut shell = FakeShell::fake();
        let (window, first, subscription, _) = a_page(&mut shell, PAGE).await;
        let second = shell.open_tab(window, OTHER).await;
        acked(&print(&mut shell, second).await);
        assert!(!printable(&shell, subscription));
        acked(&shell.close_tab(second).await);
        assert_eq!(front(&shell, subscription).tab_id, first);
        assert!(printable(&shell, subscription));
        acked(&print(&mut shell, first).await);
    });
}

#[test]
fn a_panel_that_cannot_be_shown_is_said_and_nothing_is_printing() {
    run(async {
        let mut shell = FakeShell::fake();
        let (_, tab, subscription, web_view) = a_page(&mut shell, PAGE).await;
        shell.engine.cannot_print = true;
        assert_eq!(refused(print(&mut shell, tab).await).0, "print.failed");
        assert!(printable(&shell, subscription));
        // A word that no panel was closed for changes nothing.
        closed(&mut shell, web_view, true).await;
        closed(&mut shell, 4_242, true).await;
        assert!(printable(&shell, subscription));
        shell.engine.cannot_print = false;
        acked(&print(&mut shell, tab).await);
    });
}

// The names

#[test]
fn a_job_is_named_by_the_pages_title_or_its_site_and_never_by_its_address() {
    run(async {
        let mut shell = FakeShell::fake();
        let (window, tab, _, web_view) = a_page(&mut shell, ORDER).await;
        acked(&print(&mut shell, tab).await);
        closed(&mut shell, web_view, false).await;
        // A page with no title is called by its site.
        let untitled = shell.open_tab(window, UNTITLED).await;
        acked(&print(&mut shell, untitled).await);
        let named: Vec<String> = panels(&shell).into_iter().map(|panel| panel.1).collect();
        assert_eq!(named, ["Your order", "example.org"]);
    });
}

#[test]
fn in_a_private_window_the_job_has_no_name_of_the_pages() {
    run(async {
        let mut shell = FakeShell::fake();
        web(&mut shell);
        let (_, tab, subscription) = shell.open_private_window().await;
        shell.submit(tab, ORDER).await;
        let web_view = front(&shell, subscription).web_view_id;
        acked(&print(&mut shell, tab).await);
        assert_eq!(panels(&shell), [(web_view, String::new())]);
    });
}

// Save as PDF

#[test]
fn a_page_saved_as_a_pdf_is_a_download_named_by_its_title() {
    run(async {
        let mut shell = FakeShell::fake();
        let (window, tab, subscription, web_view) = a_page(&mut shell, ORDER).await;
        acked(&save_as_pdf(&mut shell, tab, 7).await);
        assert_eq!(
            shell.engine.pdfs,
            [(7, web_view, "Your order.pdf".to_owned())]
        );
        assert!(panels(&shell).is_empty(), "no panel");
        let listed = downloads(&mut shell, window).await;
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].url, ORDER, "from the page");
        assert_eq!(
            standing(&mut shell, window).await,
            [(
                "Your order.pdf".to_owned(),
                "application/pdf".to_owned(),
                "coming".to_owned()
            )]
        );
        assert_eq!(shell.window(subscription).downloads_active, 1);
        // While it is made, nothing else is printed in the window.
        assert!(!printable(&shell, subscription));
        assert_eq!(refused(print(&mut shell, tab).await).0, "print.busy");

        // It ends as a download does, under the name the shell used.
        shell.report(FakeEngine::download_finished(7, "Your order (2).pdf"));
        shell.settle().await;
        assert_eq!(
            standing(&mut shell, window).await,
            [(
                "Your order (2).pdf".to_owned(),
                "application/pdf".to_owned(),
                "finished".to_owned()
            )]
        );
        assert!(printable(&shell, subscription));
        assert_eq!(shell.window(subscription).downloads_active, 0);

        // One that fails leaves the window free to print as well.
        acked(&save_as_pdf(&mut shell, tab, 8).await);
        shell.report(FakeEngine::download_failed(8, "download.disk"));
        shell.settle().await;
        assert_eq!(standing(&mut shell, window).await[0].2, "download.disk");
        assert!(printable(&shell, subscription));
    });
}

#[test]
fn a_private_windows_pdf_is_on_its_own_list_and_named_as_any() {
    run(async {
        let mut shell = FakeShell::fake();
        let (window, _, _, _) = a_page(&mut shell, PAGE).await;
        let (private, tab, _) = shell.open_private_window().await;
        shell.submit(tab, ORDER).await;
        acked(&save_as_pdf(&mut shell, tab, 7).await);
        assert_eq!(shell.engine.pdfs[0].2, "Your order.pdf");
        assert_eq!(standing(&mut shell, private).await.len(), 1);
        assert!(standing(&mut shell, window).await.is_empty());
    });
}

#[test]
fn a_pdf_the_shell_cannot_begin_ends_as_failed_and_a_name_in_use_is_refused() {
    run(async {
        let mut shell = FakeShell::fake();
        let (window, tab, subscription, web_view) = a_page(&mut shell, PAGE).await;
        shell.answer_next_with = Some(response_error("webview.unknown"));
        assert_eq!(
            refused(save_as_pdf(&mut shell, tab, 7).await).0,
            "webview.unknown"
        );
        assert_eq!(
            standing(&mut shell, window).await,
            [(
                "Example.pdf".to_owned(),
                "application/pdf".to_owned(),
                "download.failed".to_owned()
            )]
        );
        assert!(printable(&shell, subscription));

        // A download the person chose in a menu, coming under the shell's
        // name 9: a PDF may not be given the same.
        shell.report(FakeEngine::download_chosen(
            web_view,
            9,
            "https://www.example.com/file.zip",
            "file.zip",
        ));
        shell.settle().await;
        assert_eq!(
            refused(save_as_pdf(&mut shell, tab, 9).await),
            ("download.exists".to_owned(), "download_id".to_owned())
        );
        // Nor that of one the page asked for, which waits for the person to
        // say whether its site may download (015).
        shell.report(FakeEngine::download_requested(
            web_view,
            10,
            "https://www.example.com/report.pdf",
            "report.pdf",
            "application/pdf",
            1_000,
        ));
        shell.settle().await;
        assert!(front(&shell, subscription).prompt.is_some(), "it waits");
        assert_eq!(
            refused(save_as_pdf(&mut shell, tab, 10).await).0,
            "download.exists"
        );
        assert!(shell.engine.pdfs.is_empty());
        assert!(printable(&shell, subscription));
    });
}

fn response_error(code: &str) -> wt_proto::v1::host_response::Kind {
    wt_proto::v1::host_response::Kind::Error(wt_proto::v1::Error {
        code: code.to_owned(),
        ..wt_proto::v1::Error::default()
    })
}

// A page's own print()

#[test]
fn a_page_may_ask_from_its_own_site_and_from_no_other() {
    run(async {
        let mut shell = FakeShell::fake();
        let (_, _, subscription, web_view) = a_page(&mut shell, PAGE).await;
        let wait = PRINT_WAITS[0];

        // Its top frame: honoured, as the person's own Print is.
        asks(&mut shell, web_view, PAGE_ORIGIN, true).await;
        assert_eq!(panels(&shell), [(web_view, "Example".to_owned())]);
        assert!(!printable(&shell, subscription));
        closed(&mut shell, web_view, false).await;
        tokio::time::advance(wait).await;

        // A frame of another host of its site.
        asks(&mut shell, web_view, "https://cdn.example.com", false).await;
        assert_eq!(panels(&shell).len(), 2);
        closed(&mut shell, web_view, false).await;
        tokio::time::advance(wait).await;

        // Never another site's frame (an advertisement's), one of no site's
        // (a sandboxed frame), nor one of the site in the clear.
        for origin in [
            "https://ads.example.net",
            "null",
            "",
            "http://www.example.com",
            "https://www.example.com.evil.example.net",
        ] {
            asks(&mut shell, web_view, origin, false).await;
            asks(&mut shell, web_view, origin, true).await;
        }
        assert_eq!(panels(&shell).len(), 2);
        assert!(printable(&shell, subscription));
        // And what was dropped was not counted: the next waits no longer.
        asks(&mut shell, web_view, PAGE_ORIGIN, true).await;
        assert_eq!(panels(&shell).len(), 3);
    });
}

#[test]
fn a_page_asks_only_while_its_window_shows_it_with_nothing_else_open() {
    run(async {
        let mut shell = FakeShell::fake();
        let (window, first, subscription, web_view) = a_page(&mut shell, PAGE).await;

        // While the person's own print is open.
        acked(&print(&mut shell, first).await);
        asks(&mut shell, web_view, PAGE_ORIGIN, true).await;
        assert_eq!(panels(&shell).len(), 1);
        closed(&mut shell, web_view, false).await;

        // From a tab behind: not kept waiting, as its dialogs are, but
        // dropped.
        shell.open_tab(window, OTHER).await;
        assert_ne!(front(&shell, subscription).tab_id, first);
        asks(&mut shell, web_view, PAGE_ORIGIN, true).await;
        assert_eq!(panels(&shell).len(), 1);

        // In front again, with nothing open: honoured. Nothing that was
        // dropped was counted.
        acked(&shell.activate_tab(first).await);
        asks(&mut shell, web_view, PAGE_ORIGIN, true).await;
        assert_eq!(panels(&shell).len(), 2);
        closed(&mut shell, web_view, false).await;
        tokio::time::advance(PRINT_WAITS[0]).await;

        // While the page says something to the person (016).
        shell.report(FakeEngine::dialog_requested(
            web_view,
            1,
            PAGE_ORIGIN,
            DialogKind::Alert,
            "Hello",
            "",
        ));
        shell.settle().await;
        asks(&mut shell, web_view, PAGE_ORIGIN, true).await;
        assert_eq!(panels(&shell).len(), 2);
    });
}

#[test]
fn a_page_that_asks_again_and_again_waits_longer_each_time() {
    run(async {
        let mut shell = FakeShell::fake();
        let (_, _, _, web_view) = a_page(&mut shell, PAGE).await;
        let tick = Duration::from_millis(1);

        // The first at once.
        assert_eq!(shown_after_asking(&mut shell, web_view).await, 1);
        // The wait is from the panel's closing, not from the ask.
        tokio::time::advance(Duration::from_secs(60)).await;
        closed(&mut shell, web_view, false).await;
        assert_eq!(shown_after_asking(&mut shell, web_view).await, 1);

        let mut shown = 1;
        // Then 2, 2, 2, 4, 8, 16 and 32 seconds, and 32 from then on.
        for wait in PRINT_WAITS.iter().chain([&PRINT_WAITS[6], &PRINT_WAITS[6]]) {
            tokio::time::advance(*wait - tick).await;
            assert_eq!(
                shown_after_asking(&mut shell, web_view).await,
                shown,
                "{wait:?} less a moment"
            );
            tokio::time::advance(tick).await;
            shown += 1;
            assert_eq!(
                shown_after_asking(&mut shell, web_view).await,
                shown,
                "{wait:?}"
            );
            closed(&mut shell, web_view, false).await;
        }
        assert_eq!(shown, 10);
    });
}

#[test]
fn a_print_the_person_asked_for_holds_up_no_ask_of_the_pages() {
    run(async {
        let mut shell = FakeShell::fake();
        let (_, tab, _, web_view) = a_page(&mut shell, PAGE).await;
        assert_eq!(shown_after_asking(&mut shell, web_view).await, 1);
        closed(&mut shell, web_view, false).await;
        tokio::time::advance(PRINT_WAITS[0]).await;
        // The person's own, closed without printing just now: the page's
        // next waits from the close of the last it asked for.
        acked(&print(&mut shell, tab).await);
        closed(&mut shell, web_view, false).await;
        assert_eq!(shown_after_asking(&mut shell, web_view).await, 3);
    });
}

#[test]
fn printing_or_another_page_begins_the_count_again() {
    run(async {
        let mut shell = FakeShell::fake();
        let (_, _, _, web_view) = a_page(&mut shell, PAGE).await;
        // Four asks honoured: the fifth must wait 4 seconds.
        for _ in 0..4 {
            shown_after_asking(&mut shell, web_view).await;
            closed(&mut shell, web_view, false).await;
            tokio::time::advance(PRINT_WAITS[3]).await;
        }
        assert_eq!(panels(&shell).len(), 4);

        // The person printed the next: the one after is honoured at once.
        shown_after_asking(&mut shell, web_view).await;
        closed(&mut shell, web_view, true).await;
        assert_eq!(shown_after_asking(&mut shell, web_view).await, 6);
        closed(&mut shell, web_view, false).await;
        assert_eq!(shown_after_asking(&mut shell, web_view).await, 6);

        // Another page has asked for nothing yet.
        for report in shell.engine.goes_to(web_view, NEXT) {
            shell.report(report);
        }
        shell.settle().await;
        assert_eq!(shown_after_asking(&mut shell, web_view).await, 7);
    });
}

#[test]
fn a_page_that_closes_itself_after_asking_is_closed_when_its_print_is() {
    run(async {
        let mut shell = FakeShell::fake();
        let (_, first, subscription, receipt) = a_receipt(&mut shell).await;

        // print(); close();
        asks(&mut shell, receipt, PAGE_ORIGIN, true).await;
        shell.report(FakeEngine::close_requested(receipt));
        shell.settle().await;
        assert_eq!(panels(&shell), [(receipt, "Receipt".to_owned())]);
        assert_eq!(front(&shell, subscription).web_view_id, receipt);
        assert!(!destroyed(&shell).contains(&receipt));

        closed(&mut shell, receipt, true).await;
        assert_eq!(front(&shell, subscription).tab_id, first);
        assert_eq!(destroyed(&shell), [receipt]);
        assert!(printable(&shell, subscription));
    });
}

/// A window whose tab in front is a window its page opened, on the receipt:
/// the window, the first tab, the subscription and the receipt's web view.
async fn a_receipt(shell: &mut FakeShell) -> (u64, u64, u64, u64) {
    let (window, first, subscription, web_view) = a_page(shell, PAGE).await;
    let (receipt, report) = shell.engine.ask_for_window(web_view, POPUP, true);
    shell.report(report);
    shell.settle().await;
    for report in shell.engine.goes_to(receipt, POPUP) {
        shell.report(report);
    }
    shell.settle().await;
    assert_eq!(front(shell, subscription).web_view_id, receipt);
    (window, first, subscription, receipt)
}

#[test]
fn a_page_that_closes_itself_while_it_is_saved_as_a_pdf_is_closed_when_that_ends() {
    run(async {
        let mut shell = FakeShell::fake();
        let (_, first, subscription, receipt) = a_receipt(&mut shell).await;
        let tab = front(&shell, subscription).tab_id;
        acked(&save_as_pdf(&mut shell, tab, 7).await);
        shell.report(FakeEngine::close_requested(receipt));
        shell.settle().await;
        assert_eq!(front(&shell, subscription).web_view_id, receipt);

        shell.report(FakeEngine::download_finished(7, "Receipt.pdf"));
        shell.settle().await;
        assert_eq!(front(&shell, subscription).tab_id, first);
        assert_eq!(destroyed(&shell), [receipt]);
    });
}

#[test]
fn a_page_moved_to_other_logins_while_it_is_printed_is_not_closed_for_what_it_asked_before() {
    run(async {
        let mut shell = FakeShell::fake();
        let (_, _, subscription, receipt) = a_receipt(&mut shell).await;
        let tab = front(&shell, subscription).tab_id;
        asks(&mut shell, receipt, PAGE_ORIGIN, true).await;
        shell.report(FakeEngine::close_requested(receipt));
        shell.settle().await;

        // Moved to a Space of its own logins: it arrives there asleep, with
        // nothing of its page.
        let answer = shell
            .request(request::Kind::CreateSpace(CreateSpace {
                name: "Work".to_owned(),
                ..CreateSpace::default()
            }))
            .await;
        let response::Kind::SpaceCreated(work) = answer else {
            panic!("a Space, not {answer:?}");
        };
        acked(
            &shell
                .request(request::Kind::MoveTabToSpace(MoveTabToSpace {
                    tab_id: tab,
                    space_id: work.space_id,
                }))
                .await,
        );
        assert!(destroyed(&shell).contains(&receipt));
        assert!(printable(&shell, subscription), "nothing is printing");

        // The panel its page had is closed: the tab it is now is not closed.
        closed(&mut shell, receipt, true).await;
        let answer = shell
            .request(request::Kind::SwitchSpace(SwitchSpace {
                window_id: shell.window(subscription).window_id,
                space_id: work.space_id,
            }))
            .await;
        acked(&answer);
        assert!(
            shell
                .window(subscription)
                .tabs
                .iter()
                .any(|kept| kept.tab_id == tab),
            "still there, in the Space it was moved to"
        );
    });
}

#[test]
fn a_page_moved_to_another_window_while_it_is_printed_is_printed_there_once_that_print_is_closed() {
    run(async {
        let mut shell = FakeShell::fake();
        let (window, tab, subscription, web_view) = a_page(&mut shell, PAGE).await;
        let news = shell.open_tab(window, OTHER).await;
        acked(
            &shell
                .request(request::Kind::ActivateTab(ActivateTab {
                    tab_id: tab,
                    ..ActivateTab::default()
                }))
                .await,
        );
        acked(&print(&mut shell, tab).await);
        let (other, _, there) = shell.open_window().await;
        move_to_window(&mut shell, tab, other).await;
        assert_eq!(
            front(&shell, there).web_view_id,
            web_view,
            "its page, alive"
        );
        assert_eq!(front(&shell, subscription).tab_id, news);

        // It is being printed from the window it left: not again here, nor
        // at its own ask. A page is printed one job at a time; and the
        // window it left prints nothing else meanwhile.
        assert!(!printable(&shell, there));
        assert!(!printable(&shell, subscription));
        assert_eq!(refused(print(&mut shell, tab).await).0, "print.busy");
        assert_eq!(
            refused(save_as_pdf(&mut shell, tab, 7).await).0,
            "print.busy"
        );
        asks(&mut shell, web_view, PAGE_ORIGIN, true).await;
        assert_eq!(panels(&shell).len(), 1);

        // That print closed, each window may print what it shows, and says
        // so with nothing more asked of it.
        closed(&mut shell, web_view, false).await;
        assert!(printable(&shell, there));
        assert!(printable(&shell, subscription));
        acked(&print(&mut shell, tab).await);
        assert_eq!(panels(&shell).len(), 2);
    });
}

#[test]
fn a_page_that_closes_itself_in_another_window_than_it_is_printed_from_is_closed_when_that_ends() {
    run(async {
        let mut shell = FakeShell::fake();
        let (_, _, subscription, receipt) = a_receipt(&mut shell).await;
        let tab = front(&shell, subscription).tab_id;
        asks(&mut shell, receipt, PAGE_ORIGIN, true).await;
        assert_eq!(panels(&shell).len(), 1);
        let (other, _, there) = shell.open_window().await;
        move_to_window(&mut shell, tab, other).await;

        // print(); close(); with its tab in the other window by then.
        shell.report(FakeEngine::close_requested(receipt));
        shell.settle().await;
        assert_eq!(front(&shell, there).web_view_id, receipt);
        assert!(destroyed(&shell).is_empty());

        closed(&mut shell, receipt, false).await;
        assert_eq!(destroyed(&shell), [receipt]);
        assert_ne!(front(&shell, there).tab_id, tab);
    });
}

/// The web views the core has had destroyed, in order.
fn destroyed(shell: &FakeShell) -> Vec<u64> {
    shell
        .host_requests
        .iter()
        .filter_map(|request| match request {
            host_request::Kind::WebViewDestroy(destroy) => Some(destroy.web_view_id),
            _ => None,
        })
        .collect()
}

#[test]
fn an_ask_whose_panel_cannot_be_shown_leaves_the_window_free_and_counts() {
    run(async {
        let mut shell = FakeShell::fake();
        let (_, tab, subscription, web_view) = a_page(&mut shell, PAGE).await;
        shell.engine.cannot_print = true;
        asks(&mut shell, web_view, PAGE_ORIGIN, true).await;
        assert_eq!(panels(&shell).len(), 1, "asked for");
        assert!(printable(&shell, subscription));
        shell.engine.cannot_print = false;
        // The next ask waits, from when the shell said so.
        asks(&mut shell, web_view, PAGE_ORIGIN, true).await;
        assert_eq!(panels(&shell).len(), 1);
        tokio::time::advance(PRINT_WAITS[0]).await;
        asks(&mut shell, web_view, PAGE_ORIGIN, true).await;
        assert_eq!(panels(&shell).len(), 2);
        let _ = tab;
    });
}
