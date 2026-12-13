//! Picture in picture (111): the core's asks that the video a tab's page
//! plays go into the system's small window as the tab is left, and come back
//! as it is shown again; and the person's own ask, from the command bar.
//! The engine's adapter does them in the page, and says what became of them
//! as the page's activity (052): the core takes nothing as done before.

use wt_core::TabId;
use wt_proto::v1::{Ack, PictureInPicture, WebViewPictureInPicture, host_request, response};

use crate::app::{App, AppFuture, refuse};
use crate::error::AppError;

impl App {
    /// The person asked for the video a tab's page plays to go into picture
    /// in picture, or to come back (111 D4). The engine is asked before this
    /// returns; the future is the wait for its answer, whose refusal is the
    /// person's to hear.
    pub(crate) fn picture_in_picture(&self, ask: &PictureInPicture) -> AppFuture {
        let asked = self
            .state
            .borrow()
            .picture_asked_by_person(TabId(ask.tab_id), ask.enter);
        let web_view = match asked {
            Ok(Some(web_view)) => web_view,
            // There already: nothing more is asked.
            Ok(None) => return Box::pin(async { Ok(response::Kind::Ack(Ack {})) }),
            Err(code) => return refuse(AppError::new(code).field("tab_id")),
        };
        let asking = self
            .host
            .request(host_request::Kind::WebViewPictureInPicture(
                WebViewPictureInPicture {
                    web_view_id: web_view.get(),
                    enter: ask.enter,
                },
            ));
        Box::pin(async move {
            if let Err(error) = asking.await {
                return Err(error.into());
            }
            Ok(response::Kind::Ack(Ack {}))
        })
    }

    /// Asks the engines of the tabs left since the last look to put the
    /// video their page plays in picture in picture (111 D1), and of those
    /// shown again whose video the core put there to bring it back (D2).
    /// Asked before this returns; what came of each is said as the page's
    /// activity. An engine that cannot leaves the page as it is, and nothing
    /// is taken as done.
    pub(crate) fn ask_pictures(&self) {
        let asks = self.state.borrow_mut().pictures_to_ask();
        for (web_view, enter) in asks {
            let asking = self
                .host
                .request(host_request::Kind::WebViewPictureInPicture(
                    WebViewPictureInPicture {
                        web_view_id: web_view.get(),
                        enter,
                    },
                ));
            tokio::task::spawn_local(async move {
                let _ = asking.await;
            });
        }
    }
}
