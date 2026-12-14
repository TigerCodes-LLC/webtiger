//! The plugin host (000 §5.10, 114): a plugin's manifest and script, its
//! QuickJS runtime, and the limits it runs within.
//!
//! - [`read_plugin`] checks what a shell hands the core of a plugin's folder,
//!   and reads its manifest with QuickJS's own `JSON.parse` (114 §3.1).
//! - [`Runner`] holds a runtime for each plugin that has run lately, and runs
//!   its events: what the core says to it goes in ([`ToHost`]), what the
//!   plugins say comes out ([`FromHost`]).
//! - [`Host`] gives a runner a thread of the plugins' own (114 D2): the
//!   core's thread never runs a plugin's code.
//!
//! **A plugin has nothing but the language** and the API the runner gives
//! it: QuickJS is built without its own library of the system's, so that a
//! script has no files, no network and no timers. What it asks of the API
//! leaves its runtime as a message, and the core, on its own thread, decides
//! whether it may and answers from its models.
//!
//! Nothing here writes a log: what a plugin threw, or showed, may hold what a
//! person visited.

mod host;
mod manifest;
mod runner;

use std::sync::Arc;
use std::time::Duration;

pub use host::Host;
pub use manifest::{Command, MOST_COMMANDS, PERMISSIONS, Plugin, read_plugin};
pub use runner::Runner;

/// Codes (`area.reason`) the core says to a shell. What a plugin did that
/// went wrong is one of the last four.
pub mod code {
    /// Not JSON, not an object, or a field of the wrong kind; or no manifest.
    pub const MANIFEST: &str = "plugin.manifest";
    /// A key the core does not know (114 D5).
    pub const MANIFEST_KEY: &str = "plugin.manifest_key";
    pub const ID: &str = "plugin.id";
    pub const NAME: &str = "plugin.name";
    pub const VERSION: &str = "plugin.version";
    pub const DESCRIPTION: &str = "plugin.description";
    /// No script, or not one the folder has.
    pub const MAIN: &str = "plugin.main";
    /// A permission the core does not know (114 D5).
    pub const PERMISSION_UNKNOWN: &str = "plugin.permission_unknown";
    pub const COMMAND: &str = "plugin.command";
    /// Too many files, or one or all of them too large.
    pub const TOO_BIG: &str = "plugin.too_big";
    /// What a plugin threw, and nothing caught.
    pub const SCRIPT: &str = "plugin.script";
    /// More memory or stack than the ceiling.
    pub const MEMORY: &str = "plugin.memory";
    /// Longer than its limit at a stretch, or in all.
    pub const TOO_LONG: &str = "plugin.too_long";
    /// More calls of the API in one event than its limit.
    pub const TOO_MANY_CALLS: &str = "plugin.too_many_calls";
    /// What a refused call's promise says to the plugin; never to a shell.
    pub const PERMISSION: &str = "plugin.permission";
}

/// What a plugin runs within (114 D3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    /// Its runtime's memory, by QuickJS's own count.
    pub memory: usize,
    /// Its runtime's stack.
    pub stack: usize,
    /// Its code, at a stretch: from what the core says to it until it waits.
    pub stretch: Duration,
    /// The script, run as its runtime is made.
    pub first_run: Duration,
    /// An event, from its start to its end, waits included.
    pub event: Duration,
    /// Calls of the API in one event.
    pub calls: u32,
    /// What an event may show; more are dropped.
    pub toasts: u32,
    /// How long a runtime is kept without an event.
    pub idle: Duration,
}

impl Default for Limits {
    fn default() -> Limits {
        Limits {
            memory: 16 << 20,
            stack: 256 << 10,
            stretch: Duration::from_millis(250),
            first_run: Duration::from_secs(1),
            event: Duration::from_secs(5),
            calls: 100,
            toasts: 3,
            idle: Duration::from_secs(30),
        }
    }
}

/// The most characters a toast shows; more are cut (114 §3.4).
pub const MOST_TOAST_CHARACTERS: usize = 200;

/// A plugin as its runtime is made from it: what the core hands the host
/// with each event, so that the host keeps nothing of a plugin's but its
/// runtime.
#[derive(Debug, PartialEq, Eq)]
pub struct Code {
    pub id: String,
    pub script: String,
    /// The commands its manifest names: a handler for any other is refused.
    pub commands: Vec<String>,
}

/// What the core says to the host.
#[derive(Debug)]
pub enum ToHost {
    /// Runs a command of a plugin's, as event `event`: the plugin's runtime
    /// is made first where it has none, or was made from other code.
    Run {
        event: u64,
        plugin: Arc<Code>,
        command: String,
    },
    /// The core's answer to what an event asked.
    Answer {
        event: u64,
        ask: u64,
        answer: Answer,
    },
    /// Drops a plugin's runtime: it was switched off, removed, or loaded
    /// again. Its events end ([`Outcome::Dropped`]).
    Drop { plugin: String },
}

/// What a plugin asks of the core.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ask {
    /// `webtiger.tabs.active()`: the tab in front of the event's window.
    ActiveTab,
}

/// The core's answer to an [`Ask`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Answer {
    /// The tab in front, or none.
    Tab(Option<Tab>),
    /// Refused, with the code the plugin's promise is refused with.
    Refused(&'static str),
}

/// A tab as a plugin is told of it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tab {
    pub id: u64,
    pub title: String,
    /// What its window's address field shows: a committed page's.
    pub address: String,
}

/// What the host says to the core.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FromHost {
    /// An event asks the core something: answered by [`ToHost::Answer`].
    Ask { event: u64, ask: u64, what: Ask },
    /// An event shows the person something.
    Toast { event: u64, text: String },
    /// An event is over.
    Ended { event: u64, outcome: Outcome },
}

/// How an event ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// It waits for nothing more of the core's.
    Done,
    /// It went wrong: one of the last four [`code`]s. Its plugin's runtime
    /// was dropped with it.
    WentWrong(&'static str),
    /// Its plugin's runtime was dropped, by the core or by another event's
    /// going wrong.
    Dropped,
}
