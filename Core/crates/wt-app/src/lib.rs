//! The headless app (000 §5.2): **the core decides, the shell draws, the
//! engine renders.**
//!
//! - [`App`] holds the models: windows, tabs, what each address field shows.
//!   It changes them when a shell asks ([`App::request`]) or reports what a
//!   web view did ([`App::notify`]), and asks the shell for web views through
//!   a [`Host`].
//! - [`Dispatcher`] is the contract around it: envelopes in, envelopes out,
//!   subscriptions, the host bridge, and a panic fence around every request.
//!   It needs no thread or C ABI of its own, so the tests and the command
//!   line drive the whole contract in process. `wt-ffi` gives it a thread.
//!
//! Everything here runs on one thread. State is borrowed only between
//! awaits (the workspace denies `await_holding_refcell_ref`).

mod app;
mod certificates;
mod default_browser;
mod dialogs;
mod dispatch;
mod downloads;
mod error;
mod fence;
mod full_screen;
mod guard;
mod host;
mod https_first;
mod icons;
mod import;
mod layout;
mod link_rules;
mod lists;
mod model;
mod permissions;
mod picture;
mod pictures;
mod playing;
mod plugins;
mod preview;
mod print;
mod quick_window;
mod search;
mod signin;
mod sites;
mod space_data;
mod space_gone;
mod spaces;
mod standard;
mod states;
mod tidying;

pub use app::{App, AppFuture, AppOptions, HISTORY_PAGE, OUTSIDE_LINK_INTERVAL, SUGGESTIONS};
pub use dialogs::DIALOG_WORDS;
pub use dispatch::{CORE_VERSION, Dispatcher, MAX_PING_PAYLOAD, Outbox, StartError};
pub use downloads::{DOWNLOAD_INTERVAL, DOWNLOADS_PAGE};
pub use error::{AppError, HostError, is_code};
pub use host::{HOST_TIMEOUT, Host, HostBridge, HostFuture};
pub use https_first::HTTPS_FIRST_FAKE_HOST;
pub use import::{
    ImportArchived, ImportFile, ImportIcon, ImportNode, ImportReader, ImportRule, ImportSpace,
    ImportTab,
};
pub use lists::{LISTS_FIRST_LOOK, LISTS_LOOK_EVERY};
pub use permissions::PROMPT_DELAY;
pub use print::PRINT_WAITS;
pub use tidying::TIDY_LOOK_EVERY;
