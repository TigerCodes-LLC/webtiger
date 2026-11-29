//! HTTPS first (075): going on in the clear, the person's choice in a tab
//! whose secure address was tried first and could not be had. (Which
//! addresses are tried so is `wt-core`'s to say, and the load is the app's,
//! as every load is.)

use std::future::Future;

use wt_core::TabId;
use wt_proto::v1::{Ack, LoadInTheClear, response};

use crate::app::{App, AppFuture, refuse};
use crate::error::AppError;

/// Fake mode's one host of this device whose addresses in the clear are
/// tried at their secure address first, port and all, as those at a name of
/// the public web are: for a suite that must see what follows where a site
/// has no secure address, against the test site, which is this device. A
/// name under `localhost` is this device to every system the shells run on.
/// Outside fake mode it is a host of this device like any other, and loaded
/// as it is written.
pub const HTTPS_FIRST_FAKE_HOST: &str = "https-first.localhost";

impl App {
    /// Loads the address as it was written, as the kind of load it was to
    /// be; its host is loaded in the clear from now, in the tab's login set,
    /// until the app quits (075 §3).
    pub(crate) fn load_in_the_clear(&self, load: &LoadInTheClear) -> AppFuture {
        let tab = TabId(load.tab_id);
        let unknown = || AppError::new("tab.unknown").field("tab_id");
        let plain = match self.state.borrow_mut().go_on_in_the_clear(tab) {
            Ok(plain) => plain,
            Err(false) => return refuse(unknown()),
            Err(true) => return refuse(AppError::new("tab.no_fallback").field("tab_id")),
        };
        // Whoever answers the fast path knows the host is gone on to before
        // the shell is asked to load it (077): the engine asks about the
        // load, and is to be told it goes as written.
        self.tell_guard_switches();
        let Some(loading) = self.begin_load_as(tab, plain.address, plain.whose, None) else {
            return refuse(unknown());
        };
        Box::pin(async move {
            loading.await?;
            Ok(response::Kind::Ack(Ack {}))
        })
    }

    /// A tab that offers its address in the clear is loaded again: from
    /// that address, as the load it was, so that its secure address is
    /// tried first once more and the offer is there again should that fail
    /// again. `None` for a tab that offers nothing, which changes nothing.
    pub(crate) fn try_secure_again(
        &self,
        tab: TabId,
    ) -> Option<impl Future<Output = Result<(), AppError>> + use<>> {
        let plain = self.state.borrow_mut().offered_in_the_clear(tab)?;
        self.begin_load_as(tab, plain.address, plain.whose, None)
    }
}
