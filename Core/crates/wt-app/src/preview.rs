//! Preview (100): a link pressed in a Site's page that leads to another site
//! opens over it, in a tab of the core's own; and is kept as a tab, closed,
//! or comes back to the Site. Which navigations do so is the fast path's to
//! say (`wt-core`'s `preview`); the tab, and when a Preview is a look no
//! longer, are the model's.

use std::future::ready;

use wt_core::{Address, WebViewId, WindowId, leads_elsewhere};
use wt_proto::v1::{
    Ack, ClosePreview, KeepPreview, PreviewCameBack, PreviewRequested, WebViewDestroy,
    host_request, response,
};

use crate::app::{App, AppFuture, refuse};
use crate::error::AppError;
use crate::model::Whose;

impl App {
    /// A person pressed a link in a Site's page that leads to another site,
    /// and the shell refused it there on the fast path's word (100). It opens
    /// in a Preview over the tab, loaded as a link opened in a tab of its own
    /// is: without what is there to follow the click (068), and as a page's
    /// navigation (072). Where the tab can have no Preview by now (it was let
    /// go, left the front, or has one over it already), the link is loaded
    /// in the tab, where it would have gone: the press is not lost, and a
    /// Preview over the tab closes.
    pub(crate) fn preview_requested(&self, web_view: WebViewId, asked: &PreviewRequested) {
        let Some(address) = Address::web(&asked.url) else {
            return;
        };
        let address = if self.state.borrow().cleans_link_from(web_view, &address) {
            address.cleaned().unwrap_or(address)
        } else {
            address
        };
        let opened = self.state.borrow_mut().open_preview(web_view, &address);
        let (tab, elsewhere) = match opened {
            Some(tab) => (tab, true),
            None => {
                let Some(tab) = self.state.borrow().tab_id_of(web_view) else {
                    return;
                };
                // A press in the page behind a Preview closes it (D8).
                let gone = self.state.borrow_mut().close_preview_over(tab);
                self.destroy_web_views(gone);
                // Held against the document that had it (073): a document
                // not said is another site.
                let elsewhere =
                    Address::web(&asked.from).is_none_or(|from| leads_elsewhere(&from, &address));
                (tab, elsewhere)
            }
        };
        if let Some(loading) = self.begin_load_as(tab, address, Whose::Link { elsewhere }, None) {
            tokio::task::spawn_local(async move {
                let _ = loading.await;
            });
        }
    }

    /// A Preview's page went back to the site its link was pressed in, and
    /// the shell refused it there on the fast path's word (100). The Preview
    /// closes, and the tab it came from loads the address, as a page's
    /// navigation: it comes from another site's page.
    pub(crate) fn preview_came_back(&self, web_view: WebViewId, asked: &PreviewCameBack) {
        let Some(address) = Address::web(&asked.url) else {
            return;
        };
        let found = self.state.borrow_mut().preview_came_back(web_view);
        let Some((tab, gone)) = found else {
            return;
        };
        self.destroy_web_views(gone);
        if let Some(loading) =
            self.begin_load_as(tab, address, Whose::Link { elsewhere: true }, None)
        {
            tokio::task::spawn_local(async move {
                let _ = loading.await;
            });
        }
    }

    /// Keeps a window's Preview as a tab of its row (100).
    pub(crate) fn keep_preview(&self, keep: &KeepPreview) -> AppFuture {
        let kept = self
            .state
            .borrow_mut()
            .keep_preview(WindowId(keep.window_id));
        if kept.is_none() {
            return refuse(AppError::new("window.unknown").field("window_id"));
        }
        Box::pin(ready(Ok(response::Kind::Ack(Ack {}))))
    }

    /// Closes a window's Preview (100).
    pub(crate) fn close_preview(&self, close: &ClosePreview) -> AppFuture {
        let closed = self
            .state
            .borrow_mut()
            .close_preview(WindowId(close.window_id));
        let Some(gone) = closed else {
            return refuse(AppError::new("window.unknown").field("window_id"));
        };
        self.destroy_web_views(gone);
        Box::pin(ready(Ok(response::Kind::Ack(Ack {}))))
    }

    /// Closes each Preview that is a look no longer (100 D6): its tab left
    /// the front, slept, closed, or was sent somewhere by the person. Done
    /// before the windows are told of what changed.
    pub(crate) fn settle_previews(&self) {
        let gone = self.state.borrow_mut().settle_previews();
        self.destroy_web_views(gone);
    }

    /// Asks the shell to destroy web views no tab has any more. The models
    /// have let them go already: a shell that fails to keeps a leak, not a
    /// tab.
    pub(crate) fn destroy_web_views(&self, web_views: impl IntoIterator<Item = WebViewId>) {
        for web_view in web_views {
            let destroying =
                self.host
                    .request(host_request::Kind::WebViewDestroy(WebViewDestroy {
                        web_view_id: web_view.get(),
                    }));
            tokio::task::spawn_local(async move {
                let _ = destroying.await;
            });
        }
    }
}
