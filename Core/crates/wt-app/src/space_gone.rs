//! Deleting a Space (088): the Space goes with everything that is its own,
//! and its logins with it where no other Space has them.
//!
//! The store deletes all of it or nothing, and is asked first; the model
//! then lets go of it, and the shell is asked to destroy the web views its
//! tabs had and, where the logins went, to delete each engine's store for
//! them. The Space is gone whatever the shell says of that store: a login
//! set whose store is not known to be deleted stays on the store's list,
//! and the shell is asked again when the app next starts. No Space has it
//! meanwhile, and no page is made in it.

use std::rc::Rc;

use wt_core::{LoginSetId, SpaceId};
use wt_proto::v1::{
    Ack, DeleteSpace, LoginSet, LoginSetDelete, WebViewDestroy, host_request, response,
};
use wt_store::Deleted;

use crate::app::{App, AppFuture, refuse};
use crate::error::AppError;
use crate::host::HostFuture;

impl App {
    /// Deletes a Space (088 §3). Refused, nothing has changed.
    pub(crate) fn delete_space(&self, delete: &DeleteSpace) -> AppFuture {
        let space = SpaceId(delete.space_id);
        let refused = |code: &'static str| refuse(AppError::new(code).field("space_id"));
        let deletable = self.state.borrow().deletable(space);
        let (login_set, own) = match deletable {
            Ok(found) => found,
            Err(code) => return refused(code),
        };
        // A download that is still coming in logins that go is stopped
        // (§3.2), while the store still has the list it is on.
        if own {
            self.stop_downloads_of(login_set);
        }
        // The store first: all of it, or nothing. What the core keeps of a
        // Space by a setting goes in the same writing.
        let setting = crate::guard::space_setting(space);
        let deleted = self.store.borrow_mut().delete_space(space, &[&setting]);
        match deleted {
            Ok(Deleted::Gone(_)) => {}
            // The model said it may go, and the store has no such Space to
            // delete: they do not agree, and nothing has changed.
            Ok(Deleted::Unknown | Deleted::Only) => return refused("space.unknown"),
            Err(error) => return refuse(error.into()),
        }
        let gone = self.state.borrow_mut().delete_space(space);
        let Some(gone) = gone else {
            return refused("space.unknown");
        };
        // The states its tabs were kept by hold the pages each had gone
        // back through: they go now and for good, from the store's files
        // too, as its history has. (The store deleted those the session
        // named; a tab of another window's is named by none.)
        let _ = self.forget_states();
        let destroying: Vec<HostFuture> = gone
            .web_views
            .into_iter()
            .map(|web_view| {
                self.host
                    .request(host_request::Kind::WebViewDestroy(WebViewDestroy {
                        web_view_id: web_view.get(),
                    }))
            })
            .collect();
        // The engines' stores, once every web view of theirs has been asked
        // to go: the shell has the requests in that order.
        if let Some(login_set) = gone.login_set {
            self.delete_store_of(login_set);
        }
        // What waited in its tabs for the person has nobody to ask.
        self.drop_orphaned_downloads();
        // A window that showed it shows another, as after a switch (024):
        // what is past that Space's time is tidied before the window is
        // told of its row (049), and its tab in front is loaded where it
        // was asleep (009).
        self.tidy();
        let waking = self.wake();
        Box::pin(async move {
            // The Space is gone in the models already. A shell that fails
            // to destroy a web view keeps a leak, not a Space.
            for destroyed in destroying {
                let _ = destroyed.await;
            }
            for loading in waking {
                let _ = loading.await;
            }
            Ok(response::Kind::Ack(Ack {}))
        })
    }

    /// Asks the shell, once in a run and before a window's first page is
    /// made, to delete the engines' stores of the login sets that went in
    /// an earlier run and are on the store's list still (088 §3.4).
    pub(crate) fn delete_stores_left(&self) {
        if self.stores_left_asked.replace(true) {
            return;
        }
        let left = self.store.borrow().login_sets_gone().unwrap_or_default();
        for login_set in left {
            self.delete_store_of(login_set);
        }
    }

    /// Asks the shell to delete each engine's store of a login set that
    /// went (088 §3.4), and takes the login set off the store's list when
    /// the shell says they are gone. Nobody waits for it: a shell that does
    /// not say so leaves the login set on the list, for the next start.
    /// Must be called from inside a `LocalSet`.
    fn delete_store_of(&self, login_set: LoginSetId) {
        let asked = self
            .host
            .request(host_request::Kind::LoginSetDelete(LoginSetDelete {
                login_set: Some(LoginSet {
                    id: login_set.to_string(),
                    ephemeral: false,
                }),
            }));
        let store = Rc::clone(&self.store);
        tokio::task::spawn_local(async move {
            if asked.await.is_ok() {
                let _ = store.borrow_mut().login_set_deleted(login_set);
            }
        });
    }
}
