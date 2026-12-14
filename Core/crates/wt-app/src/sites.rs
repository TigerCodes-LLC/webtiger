//! Sites in the system's search (113): every Site, for a shell to put in
//! the system's search, each by its key; and a Site shown by its key, as it
//! is picked there. What names a Site outside the app is the model's
//! (`Site::key`): given when the tab became a Site, kept with it wherever it
//! goes and across a quit, never another Site's.

use wt_proto::v1::{OpenSite, SiteOpened, SitesPage, response};

use crate::app::{App, AppFuture, refuse};
use crate::error::AppError;

impl App {
    /// Every Site there is, of every kept window, in the model's order.
    pub(crate) fn query_sites(&self) -> response::Kind {
        response::Kind::SitesPage(SitesPage {
            sites: self.state.borrow().sites(),
        })
    }

    /// Shows a Site by its key: the window whose row holds it shows its
    /// Space, and the Site comes in front, asleep or not, as a Space shown
    /// and a tab pressed do; the answer names the window. Refused, changing
    /// nothing, for a key no Site has, and for one of a kept window that no
    /// window is yet.
    pub(crate) fn open_site(&self, open: &OpenSite) -> AppFuture {
        let key = open.site_key;
        let place = self.state.borrow().place_of_site(key);
        let Some((window, space)) = place else {
            return refuse(AppError::new("site.unknown").field("site_key"));
        };
        if let Err(code) = self.state.borrow_mut().switch_space(window, space) {
            return refuse(AppError::new(code).field("site_key"));
        }
        // A Space that was away (061) is tidied before the window is told of
        // its row (049), as when the person shows it.
        self.tidy();
        // The Site is in the row the window shows now, from what was kept
        // where the Space was put away: it comes in front, and is woken.
        let tab = self.state.borrow().tab_of_site(key);
        if let Some(tab) = tab {
            self.state.borrow_mut().activate_tab(tab);
        }
        let waking = self.wake();
        let window_id = window.get();
        Box::pin(async move {
            for loading in waking {
                let _ = loading.await;
            }
            Ok(response::Kind::SiteOpened(SiteOpened { window_id }))
        })
    }
}
