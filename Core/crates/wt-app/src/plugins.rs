//! Plugins (114): the ones a person has loaded, their commands in the
//! command bar, and the host their code runs in.
//!
//! **A plugin's code never runs on the core's thread** in the app: it is
//! handed to the plugins' thread ([`wt_plugins::Host`]), and what the plugin
//! says comes back as messages the dispatcher hands to
//! [`App::plugin_said`]. In the core's own tests it runs on the core's
//! thread instead, as the dispatcher flushes (114 §3.3), so that what it does
//! is settled as everything else is. Either way the host is started the
//! first time a command is run, and not before.
//!
//! **What a plugin asks is answered here,** on the core's thread, by the
//! permissions the store says the person granted, from the models: nothing
//! a plugin says of itself is taken for a permission.
//!
//! **What a plugin shows, and what it threw, is written in no log**: it may
//! hold what a person visited.

use std::collections::{BTreeMap, VecDeque};
use std::sync::Arc;
use std::time::Instant;

use tokio::sync::mpsc::{UnboundedReceiver, unbounded_channel};
use wt_core::WindowId;
use wt_core::words::{all_found, typed_words};
use wt_plugins::{Answer, Ask, Code, FromHost, Host, Limits, Outcome, Runner, Tab, ToHost};
use wt_proto::v1::{
    Ack, AddressSuggestion, InstallPlugin, PluginCommand, PluginCommandRef, PluginEntry,
    PluginFile, PluginInstalled, PluginRead, PluginToast, PluginsPage, ReadPlugin, RemovePlugin,
    RunPluginCommand, SetPluginOn, event, response,
};
use wt_store::{KeptPlugin, Store};

use crate::app::{App, AppFuture, refuse};
use crate::error::AppError;

/// The most plugins' commands the command bar offers at once, as of the
/// window's own (048).
const COMMANDS_OFFERED: usize = 3;

/// The permission that lets a plugin be told the tab in front (114 §3.4).
const TABS: &str = "tabs";

/// The plugins loaded, and the host their code runs in.
pub(crate) struct Plugins {
    /// As the store keeps them, but for their manifests and scripts, which
    /// are read only when they are wanted.
    loaded: Vec<KeptPlugin>,
    /// Where their code runs: nowhere until a command is first run.
    port: Option<Port>,
    /// The core's tests: the host runs on the core's thread (114 §3.3).
    in_line: bool,
    /// The commands running, by the host's number for each.
    running: BTreeMap<u64, Running>,
    last_event: u64,
}

/// A command that is running: whose, and for which window.
struct Running {
    plugin: String,
    window: WindowId,
}

/// Where the plugins' code runs.
enum Port {
    /// On the plugins' thread. What it says arrives through `said`, until
    /// the dispatcher takes it to listen to.
    Thread {
        host: Host,
        said: Option<UnboundedReceiver<FromHost>>,
    },
    /// On the core's thread, as the dispatcher flushes: what is to be said
    /// to the runner waits there till then.
    InLine {
        runner: Runner,
        waiting: VecDeque<ToHost>,
    },
}

impl Plugins {
    /// The plugins the store has kept; none when it cannot say.
    pub(crate) fn kept(store: &Store) -> Plugins {
        Plugins {
            loaded: store.plugins().unwrap_or_default(),
            port: None,
            in_line: false,
            running: BTreeMap::new(),
            last_event: 0,
        }
    }

    fn find(&self, id: &str) -> Option<&KeptPlugin> {
        self.loaded.iter().find(|plugin| plugin.id == id)
    }

    /// Forgets the commands of plugin `id` that are running: its runtime is
    /// to be dropped, and what it says from now on is nobody's.
    fn forget_running(&mut self, id: &str) {
        self.running.retain(|_, running| running.plugin != id);
    }

    /// Hands the host a message, starting it first where it is not going.
    /// Whether it could be.
    fn send(&mut self, message: ToHost) -> bool {
        if self.port.is_none() {
            self.port = Some(if self.in_line {
                Port::InLine {
                    runner: Runner::new(Limits::default()),
                    waiting: VecDeque::new(),
                }
            } else {
                let (told, said) = unbounded_channel();
                let started = Host::start(Limits::default(), move |one| {
                    // The receiver goes only with the core.
                    let _ = told.send(one);
                });
                match started {
                    Ok(host) => Port::Thread {
                        host,
                        said: Some(said),
                    },
                    Err(_) => return false,
                }
            });
        }
        match &mut self.port {
            Some(Port::Thread { host, .. }) => host.send(message),
            Some(Port::InLine { waiting, .. }) => waiting.push_back(message),
            None => return false,
        }
        true
    }

    /// Drops plugin `id`'s runtime, where the host is going: it was
    /// switched off, removed, or loaded again.
    fn stop(&mut self, id: &str) {
        self.forget_running(id);
        if self.port.is_some() {
            self.send(ToHost::Drop {
                plugin: id.to_owned(),
            });
        }
    }
}

impl App {
    /// The core's tests: plugins run on the core's thread, as the
    /// dispatcher flushes (114 §3.3). Said before any command is run.
    pub(crate) fn run_plugins_in_line(&self, in_line: bool) {
        self.plugins.borrow_mut().in_line = in_line;
    }

    /// What the plugins' thread says, for the dispatcher to listen to: once,
    /// after the host has been started on it.
    pub(crate) fn take_plugins_said(&self) -> Option<UnboundedReceiver<FromHost>> {
        match &mut self.plugins.borrow_mut().port {
            Some(Port::Thread { said, .. }) => said.take(),
            _ => None,
        }
    }

    /// Runs what waits for the plugins on the core's thread, and what that
    /// leads to, until nothing more waits: the events for the shells it
    /// leaves. Nothing where they run on their thread.
    pub(crate) fn run_plugins_here(&self) -> Vec<event::Kind> {
        let mut events = Vec::new();
        loop {
            let said = {
                let mut plugins = self.plugins.borrow_mut();
                let Some(Port::InLine { runner, waiting }) = &mut plugins.port else {
                    return events;
                };
                let Some(message) = waiting.pop_front() else {
                    return events;
                };
                // A plugin's code cannot reach the app as it runs: what it
                // says comes back here, once the runner is done.
                runner.handle(message, Instant::now())
            };
            for one in said {
                events.extend(self.plugin_said(one));
            }
        }
    }

    /// Takes what a plugin said: an ask is answered, what it shows is an
    /// event for its window's shell, and its command's end is kept.
    pub(crate) fn plugin_said(&self, said: FromHost) -> Vec<event::Kind> {
        match said {
            FromHost::Ask { event, ask, what } => {
                if let Some(answer) = self.answer_plugin(event, what) {
                    self.plugins
                        .borrow_mut()
                        .send(ToHost::Answer { event, ask, answer });
                }
                Vec::new()
            }
            FromHost::Toast { event, text } => {
                let plugins = self.plugins.borrow();
                let Some(running) = plugins.running.get(&event) else {
                    return Vec::new();
                };
                let Some(plugin) = plugins.find(&running.plugin) else {
                    return Vec::new();
                };
                if !self.state.borrow().has_window(running.window) {
                    return Vec::new();
                }
                vec![event::Kind::PluginToast(PluginToast {
                    window_id: running.window.get(),
                    plugin: plugin.id.clone(),
                    plugin_name: plugin.name.clone(),
                    text,
                })]
            }
            FromHost::Ended { event, outcome } => {
                let Some(running) = self.plugins.borrow_mut().running.remove(&event) else {
                    return Vec::new();
                };
                let went_wrong = match outcome {
                    // A command that goes right forgets what went wrong.
                    Outcome::Done => "",
                    Outcome::WentWrong(code) => code,
                    Outcome::Dropped => return Vec::new(),
                };
                let changed = {
                    let mut plugins = self.plugins.borrow_mut();
                    match plugins
                        .loaded
                        .iter_mut()
                        .find(|plugin| plugin.id == running.plugin)
                    {
                        Some(plugin) if plugin.went_wrong != went_wrong => {
                            went_wrong.clone_into(&mut plugin.went_wrong);
                            true
                        }
                        _ => false,
                    }
                };
                if changed {
                    let _ = self
                        .store
                        .borrow_mut()
                        .set_plugin_went_wrong(&running.plugin, went_wrong);
                }
                Vec::new()
            }
        }
    }

    /// The answer to what a command asks; `None` where the command is
    /// nobody's any longer.
    fn answer_plugin(&self, event: u64, what: Ask) -> Option<Answer> {
        let plugins = self.plugins.borrow();
        let running = plugins.running.get(&event)?;
        let plugin = plugins.find(&running.plugin)?;
        match what {
            Ask::ActiveTab => {
                if !plugin.granted.iter().any(|granted| granted == TABS) {
                    return Some(Answer::Refused(wt_plugins::code::PERMISSION));
                }
                let state = self.state.borrow();
                // No command runs for a private window: nor is one told of.
                if state.is_private_window(running.window) {
                    return Some(Answer::Tab(None));
                }
                Some(Answer::Tab(
                    state
                        .front_told_to_plugins(running.window)
                        .map(|(id, title, address)| Tab {
                            id: id.get(),
                            title,
                            address,
                        }),
                ))
            }
        }
    }

    /// Reads a plugin's files, and loads nothing.
    pub(crate) fn read_plugin(&self, read: &ReadPlugin) -> Result<response::Kind, AppError> {
        let plugin = read_files(&read.files)?;
        Ok(response::Kind::PluginRead(PluginRead {
            plugin: Some(entry_of_read(&plugin)),
        }))
    }

    /// Loads a plugin, on, with what it asks for granted, in the place of
    /// one with its id.
    pub(crate) fn install_plugin(
        &self,
        install: &InstallPlugin,
    ) -> Result<response::Kind, AppError> {
        let plugin = read_files(&install.files)?;
        let kept = KeptPlugin {
            id: plugin.id.clone(),
            name: plugin.name.clone(),
            version: plugin.version.clone(),
            description: plugin.description.clone(),
            granted: plugin.permissions.clone(),
            commands: plugin
                .commands
                .iter()
                .map(|command| (command.id.clone(), command.title.clone()))
                .collect(),
            on: true,
            loaded_at: self.clock.now().unix_millis(),
            went_wrong: String::new(),
        };
        self.store
            .borrow_mut()
            .keep_plugin(&kept, &plugin.manifest, &plugin.script)
            .map_err(|_| AppError::new("plugin.not_kept"))?;
        let mut plugins = self.plugins.borrow_mut();
        match plugins
            .loaded
            .iter()
            .position(|loaded| loaded.id == kept.id)
        {
            Some(at) => {
                plugins.loaded[at] = kept.clone();
                // What ran of the one it takes the place of stops.
                plugins.stop(&kept.id);
            }
            None => plugins.loaded.push(kept.clone()),
        }
        Ok(response::Kind::PluginInstalled(PluginInstalled {
            plugin: Some(entry(&kept)),
        }))
    }

    /// The plugins loaded, by their names.
    pub(crate) fn query_plugins(&self) -> response::Kind {
        let plugins = self.plugins.borrow();
        let mut listed: Vec<&KeptPlugin> = plugins.loaded.iter().collect();
        listed.sort_by(|one, other| {
            one.name
                .to_lowercase()
                .cmp(&other.name.to_lowercase())
                .then_with(|| one.id.cmp(&other.id))
        });
        response::Kind::PluginsPage(PluginsPage {
            plugins: listed.into_iter().map(entry).collect(),
        })
    }

    /// Switches a plugin on or off.
    pub(crate) fn set_plugin_on(&self, set: &SetPluginOn) -> Result<response::Kind, AppError> {
        {
            let mut plugins = self.plugins.borrow_mut();
            let Some(plugin) = plugins.loaded.iter_mut().find(|plugin| plugin.id == set.id) else {
                return Err(AppError::new("plugin.unknown").field("id"));
            };
            if plugin.on != set.on {
                plugin.on = set.on;
                let _ = self.store.borrow_mut().set_plugin_on(&set.id, set.on);
                if !set.on {
                    plugins.stop(&set.id);
                }
            }
        }
        Ok(self.query_plugins())
    }

    /// Takes a plugin away.
    pub(crate) fn remove_plugin(&self, remove: &RemovePlugin) -> Result<response::Kind, AppError> {
        {
            let mut plugins = self.plugins.borrow_mut();
            let Some(at) = plugins
                .loaded
                .iter()
                .position(|plugin| plugin.id == remove.id)
            else {
                return Err(AppError::new("plugin.unknown").field("id"));
            };
            plugins.loaded.remove(at);
            plugins.stop(&remove.id);
        }
        let _ = self.store.borrow_mut().remove_plugin(&remove.id);
        Ok(self.query_plugins())
    }

    /// Runs a plugin's command for a window: handed to the host, and
    /// answered at once.
    pub(crate) fn run_plugin_command(&self, run: &RunPluginCommand) -> AppFuture {
        let window = WindowId(run.window_id);
        let commands = {
            let plugins = self.plugins.borrow();
            let Some(plugin) = plugins.find(&run.plugin) else {
                return refuse(AppError::new("plugin.unknown").field("plugin"));
            };
            if !plugin.on {
                return refuse(AppError::new("plugin.off").field("plugin"));
            }
            if !plugin.commands.iter().any(|(id, _)| *id == run.command) {
                return refuse(AppError::new("plugin.command_unknown").field("command"));
            }
            plugin.commands.iter().map(|(id, _)| id.clone()).collect()
        };
        {
            let state = self.state.borrow();
            if !state.has_window(window) {
                return refuse(AppError::new("window.unknown").field("window_id"));
            }
            if state.is_private_window(window) {
                return refuse(AppError::new("plugin.private").field("window_id"));
            }
        }
        let script = match self.store.borrow().plugin_script(&run.plugin) {
            Ok(Some(script)) => script,
            Ok(None) => return refuse(AppError::new("plugin.unknown").field("plugin")),
            Err(error) => return refuse(AppError::new(error.code())),
        };
        let code = Arc::new(Code {
            id: run.plugin.clone(),
            script,
            commands,
        });
        let mut plugins = self.plugins.borrow_mut();
        plugins.last_event = plugins.last_event.saturating_add(1);
        let event = plugins.last_event;
        plugins.running.insert(
            event,
            Running {
                plugin: run.plugin.clone(),
                window,
            },
        );
        let handed = plugins.send(ToHost::Run {
            event,
            plugin: code,
            command: run.command.clone(),
        });
        if !handed {
            plugins.running.remove(&event);
            return refuse(AppError::new("plugin.unavailable"));
        }
        Box::pin(std::future::ready(Ok(response::Kind::Ack(Ack {}))))
    }

    /// The plugins' commands to offer a window for what is typed: of the
    /// plugins that are on, those whose titles, or whose plugins' names,
    /// have every word typed, by the plugins' names and in each's order; at
    /// most [`COMMANDS_OFFERED`], and none to a private window.
    pub(crate) fn plugin_commands_offered(
        &self,
        window: WindowId,
        text: &str,
    ) -> Vec<AddressSuggestion> {
        if self.state.borrow().is_private_window(window) {
            return Vec::new();
        }
        let typed = typed_words(text);
        let plugins = self.plugins.borrow();
        let mut on: Vec<&KeptPlugin> = plugins.loaded.iter().filter(|plugin| plugin.on).collect();
        on.sort_by(|one, other| {
            one.name
                .to_lowercase()
                .cmp(&other.name.to_lowercase())
                .then_with(|| one.id.cmp(&other.id))
        });
        on.into_iter()
            .flat_map(|plugin| {
                plugin
                    .commands
                    .iter()
                    .filter(|(_, title)| all_found(&typed, &[title, &plugin.name]))
                    .map(|(id, title)| AddressSuggestion {
                        title: title.clone(),
                        plugin_command: Some(PluginCommandRef {
                            plugin: plugin.id.clone(),
                            command: id.clone(),
                            plugin_name: plugin.name.clone(),
                        }),
                        ..AddressSuggestion::default()
                    })
            })
            .take(COMMANDS_OFFERED)
            .collect()
    }
}

/// A plugin's files, read; or the code of what is wrong first.
fn read_files(files: &[PluginFile]) -> Result<wt_plugins::Plugin, AppError> {
    let named: Vec<(&str, &[u8])> = files
        .iter()
        .map(|file| (file.name.as_str(), file.content.as_slice()))
        .collect();
    wt_plugins::read_plugin(&named).map_err(|code| AppError::new(code).field("files"))
}

/// A plugin as the page lists it.
fn entry(plugin: &KeptPlugin) -> PluginEntry {
    PluginEntry {
        id: plugin.id.clone(),
        name: plugin.name.clone(),
        version: plugin.version.clone(),
        description: plugin.description.clone(),
        permissions: plugin.granted.clone(),
        commands: plugin
            .commands
            .iter()
            .map(|(id, title)| PluginCommand {
                id: id.clone(),
                title: title.clone(),
            })
            .collect(),
        on: plugin.on,
        went_wrong: plugin.went_wrong.clone(),
    }
}

/// A plugin read from its files, as the page would list it once loaded.
fn entry_of_read(plugin: &wt_plugins::Plugin) -> PluginEntry {
    PluginEntry {
        id: plugin.id.clone(),
        name: plugin.name.clone(),
        version: plugin.version.clone(),
        description: plugin.description.clone(),
        permissions: plugin.permissions.clone(),
        commands: plugin
            .commands
            .iter()
            .map(|command| PluginCommand {
                id: command.id.clone(),
                title: command.title.clone(),
            })
            .collect(),
        on: true,
        went_wrong: String::new(),
    }
}
