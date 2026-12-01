//! Clearing a Space's data (089): what its pages kept is deleted on every
//! engine, so that the Space is signed out of every site, and its pages
//! that are alive are loaded again.
//!
//! The data is a login set's: other Spaces that share the logins are
//! cleared with it. Nothing of the core's own is: not history, not the list
//! of downloads, not what a person chose for a site. The shell is asked for
//! the clearing and then for each page again, in that order and in one go;
//! an adapter has cleared before it answers, so that a page loaded again
//! finds nothing.

use wt_core::SpaceId;
use wt_proto::v1::{
    Ack, ForgetSpaceData, LoginSet, LoginSetClear, NavigationCommand, WebViewCommand, host_request,
    response,
};

use crate::app::{App, AppFuture, refuse};
use crate::error::AppError;
use crate::host::HostFuture;

impl App {
    /// Clears what a Space's pages kept (089 §3). Refused with the code for
    /// a Space that is not there, which a private window's row is too; or,
    /// once the shell has answered, for a store the shell could not clear.
    pub(crate) fn forget_space_data(&self, clear: &ForgetSpaceData) -> AppFuture {
        let space = SpaceId(clear.space_id);
        let found = {
            let state = self.state.borrow();
            state
                .logins_of_space(space)
                .map(|login_set| (login_set, state.web_views_in(login_set)))
        };
        let Some((login_set, web_views)) = found else {
            return refuse(AppError::new("space.unknown").field("space_id"));
        };
        // The clearing, and then each page again: in that order, at once.
        let clearing = self
            .host
            .request(host_request::Kind::LoginSetClear(LoginSetClear {
                login_set: Some(LoginSet {
                    id: login_set.to_string(),
                    ephemeral: false,
                }),
            }));
        let reloading: Vec<HostFuture> = web_views
            .into_iter()
            .map(|web_view| {
                self.host
                    .request(host_request::Kind::WebViewCommand(WebViewCommand {
                        web_view_id: web_view.get(),
                        command: NavigationCommand::Reload as i32,
                    }))
            })
            .collect();
        Box::pin(async move {
            let cleared = clearing.await;
            // A page is asked for again whatever becomes of its load: a
            // failure shows in its tab.
            for reloaded in reloading {
                let _ = reloaded.await;
            }
            match cleared {
                Ok(_) => Ok(response::Kind::Ack(Ack {})),
                // "Cleared" is said only when the shell says so.
                Err(_) => Err(AppError::new("space.data_kept")),
            }
        })
    }
}
