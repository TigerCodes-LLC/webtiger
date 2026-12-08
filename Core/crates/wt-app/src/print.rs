//! Printing a page, and saving it as a PDF (105): the core says what may be
//! printed, names it, and keeps a page that asks from asking too often; the
//! shell shows the system's panel, or has its engine lay the page out in
//! pages into a file.

use std::time::Duration;

use tokio::time::Instant;
use wt_core::{TabId, WebViewId, page_file_name};
use wt_proto::v1::{
    Ack, PrintAsked, PrintPage, SavePageAsPdf, SavePdf, ShowPrint, host_request, response,
};

use crate::app::{App, AppFuture, refuse};
use crate::error::AppError;
use crate::host::HostFuture;
use crate::model::Printable;

/// How long each of a page's asks to be printed must come after the last
/// print it asked for was closed (105 §3.4), by how many of its asks have
/// been honoured since the person last printed it: its second, third and
/// fourth 2 seconds, then 4, 8 and 16, and 32 from then on. Chromium's
/// waits, kept for the same reason: a page that asks in a loop leaves the
/// person time to leave it.
pub const PRINT_WAITS: [Duration; 7] = [
    Duration::from_secs(2),
    Duration::from_secs(2),
    Duration::from_secs(2),
    Duration::from_secs(4),
    Duration::from_secs(8),
    Duration::from_secs(16),
    Duration::from_secs(32),
];

/// The kind of file a page is saved as.
const PDF: &str = "application/pdf";

/// How long a page's next ask must wait when so many have been honoured
/// (105 §3.4): `None` for its first, which is honoured at once.
pub(crate) fn wait_before(honoured: u32) -> Option<Duration> {
    let index = usize::try_from(honoured.checked_sub(1)?).unwrap_or(usize::MAX);
    PRINT_WAITS.get(index).or(PRINT_WAITS.last()).copied()
}

/// A refusal of a page that may not be printed now, by its code.
fn refusal(code: &'static str) -> AppError {
    match code {
        "print.busy" => AppError::new(code),
        _ => AppError::new(code).field("tab_id"),
    }
}

impl App {
    /// The person asked to print a tab's page (105 §3.1): the shell is asked
    /// for the system's panel, and nothing else is printed in the window
    /// until it is closed.
    pub(crate) fn print_page(&self, print: &PrintPage) -> AppFuture {
        let page = match self.state.borrow().printable(TabId(print.tab_id)) {
            Ok(page) => page,
            Err(code) => return refuse(refusal(code)),
        };
        let showing = self.show_print(&page, false);
        let app = self.clone();
        Box::pin(async move {
            if let Err(error) = showing.await {
                // No panel: nothing is being printed.
                app.print_ended(page.web_view, false);
                return Err(error.into());
            }
            Ok(response::Kind::Ack(Ack {}))
        })
    }

    /// A page asked to be printed (105 §3.4): honoured as the person's own
    /// Print is, or dropped. The page is told nothing either way, and
    /// nothing of it is said anywhere.
    pub(crate) fn print_asked(&self, web_view: WebViewId, asked: &PrintAsked) {
        let honoured = self
            .state
            .borrow_mut()
            .print_asked(web_view, &asked.origin, Instant::now());
        let Some(page) = honoured else {
            return;
        };
        let showing = self.show_print(&page, true);
        let app = self.clone();
        tokio::task::spawn_local(async move {
            if showing.await.is_err() {
                app.print_ended(page.web_view, false);
            }
        });
    }

    /// Asks the shell for its panel for a page, which is being printed from
    /// now (105): asked before this returns, and the future is the wait for
    /// the shell's answer, which comes once the panel is shown.
    fn show_print(&self, page: &Printable, by_page: bool) -> HostFuture {
        self.state.borrow_mut().begin_printing(page, None, by_page);
        self.host.request(host_request::Kind::ShowPrint(ShowPrint {
            web_view_id: page.web_view.get(),
            job_name: page.job_name.clone(),
        }))
    }

    /// The panel a web view's page was printed with is closed (105), or was
    /// never shown: the window may print again, and a tab whose page asked
    /// to close it meanwhile is closed.
    pub(crate) fn print_ended(&self, web_view: WebViewId, printed: bool) {
        let closing = self
            .state
            .borrow_mut()
            .print_ended(web_view, printed, Instant::now());
        if let Some(tab) = closing {
            self.close_held(tab);
        }
    }

    /// The person asked to save a tab's page as a PDF (105 §3.3): a
    /// download, which the shell names. Its record is written, and the
    /// shell is asked for the file.
    pub(crate) fn save_page_as_pdf(&self, save: &SavePageAsPdf) -> AppFuture {
        let page = match self.state.borrow().printable(TabId(save.tab_id)) {
            Ok(page) => page,
            Err(code) => return refuse(refusal(code)),
        };
        let shell_id = save.download_id;
        let name = page_file_name(&page.name, &page.url, PDF);
        let written = self.begin_pdf(
            shell_id,
            page.web_view,
            page.login_set,
            &page.url,
            &name,
            PDF,
        );
        if let Err(error) = written {
            return refuse(error);
        }
        self.state
            .borrow_mut()
            .begin_printing(&page, Some(shell_id), false);
        let saving = self.host.request(host_request::Kind::SavePdf(SavePdf {
            download_id: shell_id,
            web_view_id: page.web_view.get(),
            file_name: name,
        }));
        let app = self.clone();
        Box::pin(async move {
            if let Err(error) = saving.await {
                // Nothing was begun: the download has ended, and the list
                // says so.
                app.pdf_not_begun(shell_id);
                return Err(error.into());
            }
            Ok(response::Kind::Ack(Ack {}))
        })
    }

    /// A page's PDF has been made, or has not (105 §3.3): its window may
    /// print again, and a tab whose page asked to close it meanwhile is
    /// closed.
    pub(crate) fn pdf_ended(&self, download: u64) {
        let closing = self.state.borrow_mut().pdf_ended(download);
        if let Some(tab) = closing {
            self.close_held(tab);
        }
    }

    /// Closes a tab whose page asked to be closed while it was being
    /// printed (105 §3.4), now that it is not, as it would have been closed
    /// then.
    fn close_held(&self, tab: TabId) {
        let gone = self.state.borrow_mut().close_tab(tab).flatten();
        self.destroy_web_views(gone);
        self.drop_orphaned_downloads();
        self.wake_in_the_background();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_page_asks_at_once_first_then_waits_as_chromium_does() {
        let waits: Vec<Option<u64>> = (0..10)
            .map(|honoured| wait_before(honoured).map(|wait| wait.as_secs()))
            .collect();
        assert_eq!(
            waits,
            [
                None,
                Some(2),
                Some(2),
                Some(2),
                Some(4),
                Some(8),
                Some(16),
                Some(32),
                Some(32),
                Some(32)
            ]
        );
        assert_eq!(wait_before(u32::MAX).map(|wait| wait.as_secs()), Some(32));
    }
}
