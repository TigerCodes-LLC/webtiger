//! What is playing (110): which tab of a window plays something that can be
//! heard, or was paused from a window, and the person's pause and play,
//! which the core keeps and asks the shell's engine to do. The engine's
//! adapter does them in the page, and says what became of them as the
//! page's activity (052).

use wt_core::{TabId, WebViewId};
use wt_proto::v1::{Ack, PauseSound, PlaySound, WebViewSound, host_request, response};

use crate::app::{App, AppFuture, refuse};
use crate::error::AppError;

/// A refusal of a pause or a play, by its code.
fn refusal(code: &'static str) -> AppError {
    AppError::new(code).field("tab_id")
}

impl App {
    /// The person paused what a tab's page plays (110 §3.2): the tab is
    /// paused before this returns, and its engine asked; the future is the
    /// wait for the shell's answer.
    pub(crate) fn pause_sound(&self, pause: &PauseSound) -> AppFuture {
        let asked = match self.state.borrow_mut().pause_sound(TabId(pause.tab_id)) {
            Ok(asked) => asked,
            Err(code) => return refuse(refusal(code)),
        };
        match asked {
            Some(web_view) => self.ask_sound(TabId(pause.tab_id), web_view, true),
            // Paused already: nothing more is asked.
            None => Box::pin(async { Ok(response::Kind::Ack(Ack {})) }),
        }
    }

    /// The person asked a tab they paused to play again (110 §3.2).
    pub(crate) fn play_sound(&self, play: &PlaySound) -> AppFuture {
        let web_view = match self.state.borrow_mut().play_sound(TabId(play.tab_id)) {
            Ok(web_view) => web_view,
            Err(code) => return refuse(refusal(code)),
        };
        self.ask_sound(TabId(play.tab_id), web_view, false)
    }

    /// Asks the shell's engine to pause what a tab's page plays, or to play
    /// again what it paused: asked before this returns. Where the engine
    /// does not, what the person asked is taken back: no window says a tab
    /// is paused whose page was not.
    fn ask_sound(&self, tab: TabId, web_view: WebViewId, pause: bool) -> AppFuture {
        let asking = self
            .host
            .request(host_request::Kind::WebViewSound(WebViewSound {
                web_view_id: web_view.get(),
                pause,
            }));
        let app = self.clone();
        Box::pin(async move {
            if let Err(error) = asking.await {
                app.state.borrow_mut().sound_refused(tab, pause);
                return Err(error.into());
            }
            Ok(response::Kind::Ack(Ack {}))
        })
    }
}
