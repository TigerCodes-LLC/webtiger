//! The Quick window (101): an address from another app that no link rule
//! sends to a Space opens in a window of the core's with one tab, in no row
//! and kept nowhere, in the logins of the Space the window it was handed to
//! shows; and what its page opens in a tab or a window of its own opens in
//! a Quick window too. One request moves its tab into its Space, as a tab
//! of a window's row; otherwise it is closed, as any window is.

use std::future::ready;

use wt_core::{Address, WebViewId, WindowId};
use wt_proto::v1::{MoveQuickWindow, QuickWindowMoved, QuickWindowOpened, response};

use crate::app::{App, AppFuture, refuse};
use crate::error::AppError;
use crate::model::Whose;

impl App {
    /// Opens an address from outside in a Quick window (101), from `window`,
    /// the window it was handed to, in the logins of the Space that window
    /// shows. The window it was handed to is as it was. Answered with the
    /// Quick window and its tab, whatever becomes of its page: a failed load
    /// shows in it, as in a tab (031).
    pub(crate) fn open_in_quick_window(&self, window: WindowId, address: Address) -> AppFuture {
        // What comes from outside the browser never opens in a private
        // window (037), nor in a Quick window's logins from one.
        if self.state.borrow().is_private_window(window) {
            return refuse(AppError::new("window.private").field("window_id"));
        }
        let space = self.state.borrow().space_shown(window);
        let opened =
            space.and_then(|space| self.state.borrow_mut().open_quick_window(window, space));
        let Some((quick, tab)) = opened else {
            return refuse(AppError::new("window.unknown").field("window_id"));
        };
        let answer = response::Kind::QuickWindowOpened(QuickWindowOpened {
            window_id: quick.get(),
            tab_id: tab.get(),
        });
        // The person's own, as an address from outside is in a tab (031):
        // the window says where it goes from the start.
        let Some(loading) = self.begin_load_as(tab, address, Whose::Person, None) else {
            return Box::pin(ready(Ok(answer)));
        };
        Box::pin(async move {
            let _ = loading.await;
            Ok(answer)
        })
    }

    /// Moves a Quick window's page into its Space (101): to the window it
    /// was opened from, where that is open still and is neither private nor
    /// a Quick window, and otherwise to the first window that is open and is
    /// neither (063). That window shows the Space from then on, as when a
    /// person chooses it. With no such window, nothing changes, and the
    /// answer names none.
    pub(crate) fn move_quick_window(&self, asked: &MoveQuickWindow) -> AppFuture {
        let quick = WindowId(asked.window_id);
        let found = self.state.borrow().quick_window(quick);
        let Some((space, from)) = found else {
            return refuse(AppError::new("window.unknown").field("window_id"));
        };
        let to = {
            let state = self.state.borrow();
            if state.is_ordinary_window(from) {
                Some(from)
            } else {
                state.first_ordinary_window()
            }
        };
        let Some(to) = to else {
            return Box::pin(ready(Ok(response::Kind::QuickWindowMoved(
                QuickWindowMoved { window_id: 0 },
            ))));
        };
        if self.state.borrow().space_shown(to) != Some(space) {
            let switched = self.state.borrow_mut().switch_space(to, space);
            if switched.is_err() {
                return refuse(AppError::new("window.unknown").field("window_id"));
            }
            // The Space may have been away (061): its tabs that are past its
            // time are tidied before the window is told of its row (049).
            self.tidy();
        }
        let moved = self.state.borrow_mut().move_quick_tab(quick, to);
        let Some(gone) = moved else {
            return refuse(AppError::new("window.unknown").field("window_id"));
        };
        self.destroy_web_views(gone);
        let answer = response::Kind::QuickWindowMoved(QuickWindowMoved {
            window_id: to.get(),
        });
        // The tab is in front, alive; a tab that came back from the session
        // and is in front is loaded as it comes there (009), as when the
        // Space is switched.
        let waking = self.wake();
        Box::pin(async move {
            for loading in waking {
                let _ = loading.await;
            }
            Ok(answer)
        })
    }

    /// Ends each Quick window whose tab is its own no more, or whose Space
    /// is gone (101). Done before the windows are told of what changed.
    pub(crate) fn settle_quick_windows(&self) {
        let gone = self.state.borrow_mut().settle_quick_windows();
        self.destroy_web_views(gone);
    }

    /// A link of a Quick window's page asked for in a tab of its own (101,
    /// 018): it opens in a Quick window of its own, loaded as such a link is
    /// in a tab. `false` where the web view is no Quick window's.
    pub(crate) fn quick_window_link(
        &self,
        web_view: WebViewId,
        address: Address,
        elsewhere: bool,
    ) -> bool {
        let Some(opener) = self.state.borrow().tab_id_of(web_view) else {
            return false;
        };
        if self.state.borrow().quick_window_of_tab(opener).is_none() {
            return false;
        }
        let opened = self.state.borrow_mut().open_quick_window_from(opener, None);
        if let Some((_, tab)) = opened
            && let Some(loading) = self.begin_load_as(tab, address, Whose::Link { elsewhere }, None)
        {
            tokio::task::spawn_local(async move {
                let _ = loading.await;
            });
        }
        true
    }
}
