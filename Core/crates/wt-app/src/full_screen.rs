//! A page full screen (112): which tab of a window shows its page full
//! screen, as its engine's adapter says, and the core's ask that a page whose
//! tab is in sight no longer leave it. The engine shows the page full screen
//! by itself; the core decides only that a tab out of sight is not.

use wt_proto::v1::{WebViewLeaveFullScreen, host_request};

use crate::app::App;

impl App {
    /// Asks the engine of each tab whose page is full screen, and that is in
    /// sight no longer, to have the page leave it (112 D3): another tab came
    /// in front, or another Space is shown, or the tab went to another place.
    /// Asked before this returns, once until the page next says what it does;
    /// what came of it is said as the page's activity. A tab that closed has
    /// no web view to ask: its page went with it.
    pub(crate) fn leave_full_screen_out_of_sight(&self) {
        let leaving = self.state.borrow_mut().full_screen_to_leave();
        for web_view in leaving {
            let asking = self
                .host
                .request(host_request::Kind::WebViewLeaveFullScreen(
                    WebViewLeaveFullScreen {
                        web_view_id: web_view.get(),
                    },
                ));
            // An engine that cannot leaves the page as it is: the page says
            // whether it is full screen, and nothing else is asked of it.
            tokio::task::spawn_local(async move {
                let _ = asking.await;
            });
        }
    }
}
