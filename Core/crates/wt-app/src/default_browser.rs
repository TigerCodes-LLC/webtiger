//! The default browser (109): what the system says of the browser that
//! links of the web open in, as a shell reads it; whether the first run's
//! question is asked over a window, and the command bar's command offered;
//! and the person's answer to the question, which is kept.

use wt_proto::v1::{Ack, DefaultBrowserState, DefaultBrowserView, SayDefaultBrowser, response};
use wt_store::Store;

use crate::app::App;
use crate::error::AppError;

/// The setting the question's answer is written by. Only that it was
/// answered is written: either answer is the end of the question.
const SETTING: &str = "default_browser.answered";

/// What the core knows of the default browser.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct DefaultBrowser {
    /// What a shell last said of the system. For this run only: it is the
    /// system's, and is read again at each start.
    said: Said,
    /// The person has answered the first run's question.
    answered: bool,
}

/// What the system says, as far as the core goes by it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Said {
    /// Links of the web open in WebTiger.
    IsDefault,
    /// They do not, and the system lets WebTiger ask.
    NotDefault,
    /// The system lets WebTiger neither be the default nor ask; or nothing
    /// has been said yet, or a state this core does not know.
    Unavailable,
}

impl DefaultBrowser {
    /// As the app starts: nothing said yet; the question answered where the
    /// store says it was, or where nobody is there to be asked (`settled`:
    /// fake mode, unless the run is to be a first run).
    pub(crate) fn kept(store: &Store, settled: bool) -> DefaultBrowser {
        DefaultBrowser {
            said: Said::Unavailable,
            answered: settled || store.setting(SETTING).ok().flatten().is_some(),
        }
    }

    /// What a window says of it, where there is anything to say. The
    /// question waits until where searches go has been chosen or kept
    /// (`search_chosen`): the first run's questions come one at a time, and
    /// that one first (020).
    fn view(self, search_chosen: bool) -> Option<DefaultBrowserView> {
        let may_ask = self.said == Said::NotDefault;
        may_ask.then_some(DefaultBrowserView {
            ask: !self.answered && search_chosen,
            offer: true,
        })
    }
}

impl App {
    /// What a window that shows a Space, or a private one, says of the
    /// default browser: nothing where WebTiger may not ask to be it.
    pub(crate) fn default_browser_view(&self) -> Option<DefaultBrowserView> {
        self.default_browser.get().view(self.search.get().1)
    }

    /// What the shell says the system says. Every window is told again
    /// where it changes what they say.
    pub(crate) fn say_default_browser(&self, said: &SayDefaultBrowser) -> response::Kind {
        let said = match DefaultBrowserState::try_from(said.state) {
            Ok(DefaultBrowserState::IsDefault) => Said::IsDefault,
            Ok(DefaultBrowserState::NotDefault) => Said::NotDefault,
            _ => Said::Unavailable,
        };
        let mut known = self.default_browser.get();
        if known.said != said {
            known.said = said;
            self.default_browser.set(known);
            self.state.borrow_mut().every_window_is_dirty();
        }
        response::Kind::Ack(Ack {})
    }

    /// The person asks for WebTiger to be the default browser, by the
    /// question or the command: the question is answered, and the shell,
    /// told so, asks the system its own way. Refused, changing nothing,
    /// where the shell has said WebTiger is the default, or may not ask.
    pub(crate) fn make_default_browser(&self) -> Result<response::Kind, AppError> {
        match self.default_browser.get().said {
            Said::IsDefault => Err(AppError::new("default_browser.already")),
            Said::Unavailable => Err(AppError::new("default_browser.unavailable")),
            Said::NotDefault => {
                self.answer_default_browser();
                Ok(response::Kind::Ack(Ack {}))
            }
        }
    }

    /// Not Now: the question is answered, and nothing else changes.
    pub(crate) fn decline_default_browser(&self) -> response::Kind {
        self.answer_default_browser();
        response::Kind::Ack(Ack {})
    }

    /// The question is answered, from now and at every later start.
    fn answer_default_browser(&self) {
        // A store that refuses keeps nothing: the answer holds for this run,
        // and the question is asked again at the next start, as for where
        // searches go (020).
        let _ = self.store.borrow_mut().set_setting(SETTING, "yes");
        let mut known = self.default_browser.get();
        known.answered = true;
        self.default_browser.set(known);
        self.state.borrow_mut().every_window_is_dirty();
    }
}
