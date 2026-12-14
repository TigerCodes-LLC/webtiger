//! Plugins (114), through the contract, against the scripted engine: a
//! plugin read without being loaded; loaded, listed, switched, loaded again
//! in its own place, removed, and kept across a quit; its commands offered in
//! the command bar; run, and what it shows said to its window, with the tab
//! in front as the plugin is told of it; refused where it may not run or may
//! not be told; and what went wrong kept, and forgotten. The plugins' code
//! runs as the core flushes, as the core's tests have it, and in one test on
//! its own thread, as in the app.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test's helpers fail the test the way its assertions do"
)]

use std::time::Duration;

use wt_proto::v1::{
    AddressSuggestion, InstallPlugin, OfferedCommand, PluginCommand, PluginEntry, PluginFile,
    PluginToast, QueryPlugins, ReadPlugin, RemovePlugin, RunPluginCommand, SetPluginOn,
    SubmitAddress, SuggestAddresses, event, request, response,
};
use wt_testkit::{FakeShell, run};

const LANDED: &str = "https://shop.example.com/landed";

const HELLO: &str = r#"{
  "id": "com.example.hello",
  "name": "Greeter",
  "version": "1.0.0",
  "description": "Says hello.",
  "main": "main.js",
  "permissions": ["tabs"],
  "commands": [{"id": "hello", "title": "Say Hello"}]
}"#;

const HELLO_SCRIPT: &str = r"
webtiger.commands.on('hello', async () => {
  const tab = await webtiger.tabs.active();
  webtiger.ui.toast(JSON.stringify(tab));
});
";

fn files(manifest: &str, script: &str) -> Vec<PluginFile> {
    vec![
        PluginFile {
            name: "manifest.json".to_owned(),
            content: manifest.as_bytes().to_vec(),
        },
        PluginFile {
            name: "main.js".to_owned(),
            content: script.as_bytes().to_vec(),
        },
    ]
}

/// A manifest of a plugin of the test's, with its commands.
fn manifest(id: &str, name: &str, permissions: &str, commands: &[(&str, &str)]) -> String {
    let commands: Vec<String> = commands
        .iter()
        .map(|(id, title)| format!(r#"{{"id": "{id}", "title": "{title}"}}"#))
        .collect();
    format!(
        r#"{{"id": "{id}", "name": "{name}", "version": "1", "main": "main.js", "permissions": [{permissions}], "commands": [{}]}}"#,
        commands.join(", ")
    )
}

fn shell() -> FakeShell {
    let mut shell = FakeShell::fake();
    shell.engine.page(LANDED, "Landed");
    shell
}

async fn install(shell: &mut FakeShell, manifest: &str, script: &str) -> response::Kind {
    shell
        .request(request::Kind::InstallPlugin(InstallPlugin {
            files: files(manifest, script),
        }))
        .await
}

async fn installed(shell: &mut FakeShell, manifest: &str, script: &str) -> PluginEntry {
    match install(shell, manifest, script).await {
        response::Kind::PluginInstalled(installed) => installed.plugin.unwrap(),
        other => panic!("InstallPlugin answers PluginInstalled, not {other:?}"),
    }
}

async fn plugins(shell: &mut FakeShell) -> Vec<PluginEntry> {
    match shell
        .request(request::Kind::QueryPlugins(QueryPlugins {}))
        .await
    {
        response::Kind::PluginsPage(page) => page.plugins,
        other => panic!("QueryPlugins answers PluginsPage, not {other:?}"),
    }
}

async fn run_command(
    shell: &mut FakeShell,
    plugin: &str,
    command: &str,
    window: u64,
) -> response::Kind {
    shell
        .request(request::Kind::RunPluginCommand(RunPluginCommand {
            plugin: plugin.to_owned(),
            command: command.to_owned(),
            window_id: window,
        }))
        .await
}

/// What plugins have shown since this was last asked.
fn toasts(shell: &mut FakeShell) -> Vec<PluginToast> {
    std::mem::take(&mut shell.events)
        .into_iter()
        .filter_map(|event| match event {
            event::Kind::PluginToast(toast) => Some(toast),
            _ => None,
        })
        .collect()
}

fn texts(toasts: &[PluginToast]) -> Vec<&str> {
    toasts.iter().map(|toast| toast.text.as_str()).collect()
}

fn refused(answer: &response::Kind) -> (&str, &str) {
    match answer {
        response::Kind::Error(error) => (error.code.as_str(), error.field.as_str()),
        other => panic!("refused, not {other:?}"),
    }
}

async fn suggest(
    shell: &mut FakeShell,
    window: u64,
    text: &str,
    plugin_commands: bool,
) -> Vec<AddressSuggestion> {
    let answer = shell
        .request(request::Kind::SuggestAddresses(SuggestAddresses {
            window_id: window,
            text: text.to_owned(),
            commands: vec![OfferedCommand {
                name: "tab.say".to_owned(),
                words: "Say Something".to_owned(),
            }],
            plugin_commands,
            ..SuggestAddresses::default()
        }))
        .await;
    match answer {
        response::Kind::AddressSuggestions(offered) => offered.suggestions,
        other => panic!("SuggestAddresses answers AddressSuggestions, not {other:?}"),
    }
}

/// What is offered that is no page, a line each: its title, then the
/// command, or the plugin, command and plugin's name of a plugin's.
fn commands(offered: &[AddressSuggestion]) -> Vec<String> {
    offered
        .iter()
        .filter(|row| !row.command.is_empty() || row.plugin_command.is_some())
        .map(|row| match &row.plugin_command {
            Some(of) => format!(
                "{}: {} {} ({})",
                row.title, of.plugin, of.command, of.plugin_name
            ),
            None => format!("{}: {}", row.title, row.command),
        })
        .collect()
}

#[test]
fn a_plugin_is_read_without_being_loaded() {
    run(async {
        let mut shell = shell();
        let answer = shell
            .request(request::Kind::ReadPlugin(ReadPlugin {
                files: files(HELLO, HELLO_SCRIPT),
            }))
            .await;
        let response::Kind::PluginRead(read) = answer else {
            panic!("ReadPlugin answers PluginRead, not {answer:?}");
        };
        assert_eq!(
            read.plugin.unwrap(),
            PluginEntry {
                id: "com.example.hello".to_owned(),
                name: "Greeter".to_owned(),
                version: "1.0.0".to_owned(),
                description: "Says hello.".to_owned(),
                permissions: vec!["tabs".to_owned()],
                commands: vec![PluginCommand {
                    id: "hello".to_owned(),
                    title: "Say Hello".to_owned(),
                }],
                on: true,
                went_wrong: String::new(),
            }
        );
        assert!(
            plugins(&mut shell).await.is_empty(),
            "nothing is loaded by reading"
        );
    });
}

#[test]
fn what_is_wrong_with_a_plugin_is_refused_by_its_code_and_nothing_is_loaded() {
    run(async {
        let mut shell = shell();
        let answer = shell
            .request(request::Kind::ReadPlugin(ReadPlugin {
                files: files("{not json", HELLO_SCRIPT),
            }))
            .await;
        assert_eq!(refused(&answer), ("plugin.manifest", "files"));
        let answer = install(
            &mut shell,
            &manifest("a.b", "A", r#""tabs", "history""#, &[]),
            "",
        )
        .await;
        assert_eq!(refused(&answer), ("plugin.permission_unknown", "files"));
        let answer = install(
            &mut shell,
            &HELLO.replace("main.js", "other.js"),
            HELLO_SCRIPT,
        )
        .await;
        assert_eq!(refused(&answer), ("plugin.main", "files"));
        let mut many = files(HELLO, HELLO_SCRIPT);
        many.extend((0..31).map(|n| PluginFile {
            name: format!("f{n}.js"),
            content: Vec::new(),
        }));
        let answer = shell
            .request(request::Kind::InstallPlugin(InstallPlugin { files: many }))
            .await;
        assert_eq!(refused(&answer), ("plugin.too_big", "files"));
        assert!(plugins(&mut shell).await.is_empty());
    });
}

#[test]
fn a_plugin_is_loaded_listed_switched_and_removed() {
    run(async {
        let mut shell = shell();
        let hello = installed(&mut shell, HELLO, HELLO_SCRIPT).await;
        assert_eq!(hello.id, "com.example.hello");
        assert!(hello.on);
        let another = installed(
            &mut shell,
            &manifest("org.example.another", "another one", "", &[]),
            "",
        )
        .await;
        assert!(another.permissions.is_empty());
        let names = |page: &[PluginEntry]| -> Vec<(String, bool)> {
            page.iter()
                .map(|plugin| (plugin.name.clone(), plugin.on))
                .collect()
        };
        // By their names, as a person reads them.
        assert_eq!(
            names(&plugins(&mut shell).await),
            [
                ("another one".to_owned(), true),
                ("Greeter".to_owned(), true)
            ]
        );

        let answer = shell
            .request(request::Kind::SetPluginOn(SetPluginOn {
                id: hello.id.clone(),
                on: false,
            }))
            .await;
        let response::Kind::PluginsPage(page) = answer else {
            panic!("SetPluginOn answers PluginsPage, not {answer:?}");
        };
        assert_eq!(
            names(&page.plugins),
            [
                ("another one".to_owned(), true),
                ("Greeter".to_owned(), false)
            ]
        );
        let answer = shell
            .request(request::Kind::SetPluginOn(SetPluginOn {
                id: "com.example.none".to_owned(),
                on: true,
            }))
            .await;
        assert_eq!(refused(&answer), ("plugin.unknown", "id"));

        let answer = shell
            .request(request::Kind::RemovePlugin(RemovePlugin {
                id: hello.id.clone(),
            }))
            .await;
        let response::Kind::PluginsPage(page) = answer else {
            panic!("RemovePlugin answers PluginsPage, not {answer:?}");
        };
        assert_eq!(names(&page.plugins), [("another one".to_owned(), true)]);
        let answer = shell
            .request(request::Kind::RemovePlugin(RemovePlugin {
                id: hello.id.clone(),
            }))
            .await;
        assert_eq!(refused(&answer), ("plugin.unknown", "id"));
    });
}

#[test]
fn a_command_is_run_and_what_it_shows_is_said_to_its_window() {
    run(async {
        let mut shell = shell();
        let (window, tab, _) = shell.open_window().await;
        shell.submit(tab, LANDED).await;
        let _ = installed(&mut shell, HELLO, HELLO_SCRIPT).await;
        let _ = toasts(&mut shell);
        let answer = run_command(&mut shell, "com.example.hello", "hello", window).await;
        assert_eq!(answer, response::Kind::Ack(wt_proto::v1::Ack {}));
        assert_eq!(
            toasts(&mut shell),
            [PluginToast {
                window_id: window,
                plugin: "com.example.hello".to_owned(),
                plugin_name: "Greeter".to_owned(),
                text: format!(r#"{{"id":{tab},"title":"Landed","address":"{LANDED}"}}"#),
            }]
        );
        // Run for another window, it is told that window's tab in front, and
        // what it shows is said to that window.
        let (second, empty, _) = shell.open_window().await;
        let _ = run_command(&mut shell, "com.example.hello", "hello", second).await;
        let shown = toasts(&mut shell);
        assert_eq!(shown.len(), 1);
        assert_eq!(shown[0].window_id, second);
        assert_eq!(
            shown[0].text,
            format!(r#"{{"id":{empty},"title":"","address":""}}"#)
        );
    });
}

#[test]
fn a_plugin_is_told_only_the_page_that_committed() {
    run(async {
        let mut shell = shell();
        let (window, tab, _) = shell.open_window().await;
        let _ = installed(&mut shell, HELLO, HELLO_SCRIPT).await;
        // An empty tab: no title, and no address.
        let _ = run_command(&mut shell, "com.example.hello", "hello", window).await;
        assert_eq!(
            texts(&toasts(&mut shell)),
            [format!(r#"{{"id":{tab},"title":"","address":""}}"#)]
        );
        shell.submit(tab, LANDED).await;
        // An address typed, on its way: the field shows it, and the plugin
        // is told the page that committed.
        shell.hold_host = true;
        shell.send(request::Kind::SubmitAddress(SubmitAddress {
            tab_id: tab,
            text: "secret.example.com/typed".to_owned(),
        }));
        shell.settle().await;
        let _ = run_command(&mut shell, "com.example.hello", "hello", window).await;
        let shown = toasts(&mut shell);
        assert_eq!(
            texts(&shown),
            [format!(
                r#"{{"id":{tab},"title":"Landed","address":"{LANDED}"}}"#
            )]
        );
        shell.release_host();
        shell.settle().await;
    });
}

#[test]
fn without_its_permission_a_plugin_is_not_told_the_tab_in_front() {
    run(async {
        let mut shell = shell();
        let (window, tab, _) = shell.open_window().await;
        shell.submit(tab, LANDED).await;
        let script = r"webtiger.commands.on('peek', async () => {
            try { await webtiger.tabs.active(); webtiger.ui.toast('told'); }
            catch (e) { webtiger.ui.toast(e.message); }
          });";
        let _ = installed(
            &mut shell,
            &manifest("com.example.peek", "Peek", "", &[("peek", "Peek")]),
            script,
        )
        .await;
        let _ = toasts(&mut shell);
        let _ = run_command(&mut shell, "com.example.peek", "peek", window).await;
        assert_eq!(texts(&toasts(&mut shell)), ["plugin.permission"]);
    });
}

#[test]
fn a_command_is_refused_where_it_may_not_run() {
    run(async {
        let mut shell = shell();
        let (window, _, _) = shell.open_window().await;
        let (private_window, _, _) = shell.open_private_window().await;
        let _ = installed(&mut shell, HELLO, HELLO_SCRIPT).await;
        let answer = run_command(&mut shell, "com.example.none", "hello", window).await;
        assert_eq!(refused(&answer), ("plugin.unknown", "plugin"));
        let answer = run_command(&mut shell, "com.example.hello", "wave", window).await;
        assert_eq!(refused(&answer), ("plugin.command_unknown", "command"));
        let answer = run_command(&mut shell, "com.example.hello", "hello", window + 1000).await;
        assert_eq!(refused(&answer), ("window.unknown", "window_id"));
        let answer = run_command(&mut shell, "com.example.hello", "hello", private_window).await;
        assert_eq!(refused(&answer), ("plugin.private", "window_id"));
        let _ = shell
            .request(request::Kind::SetPluginOn(SetPluginOn {
                id: "com.example.hello".to_owned(),
                on: false,
            }))
            .await;
        let answer = run_command(&mut shell, "com.example.hello", "hello", window).await;
        assert_eq!(refused(&answer), ("plugin.off", "plugin"));
        assert!(toasts(&mut shell).is_empty(), "nothing ran");
    });
}

#[test]
fn what_went_wrong_is_kept_and_a_command_that_goes_right_forgets_it() {
    run(async {
        let mut shell = shell();
        let (window, _, _) = shell.open_window().await;
        let script = r"webtiger.commands.on('break', () => { throw new Error('broken'); });
                       webtiger.commands.on('loop', () => { for (;;) {} });
                       webtiger.commands.on('fine', () => webtiger.ui.toast('fine'));";
        let commands = [("break", "Break"), ("loop", "Loop"), ("fine", "Fine")];
        let _ = installed(
            &mut shell,
            &manifest("com.example.fickle", "Fickle", "", &commands),
            script,
        )
        .await;
        let went_wrong = |page: Vec<PluginEntry>| page[0].went_wrong.clone();
        let _ = run_command(&mut shell, "com.example.fickle", "break", window).await;
        assert_eq!(went_wrong(plugins(&mut shell).await), "plugin.script");
        let _ = run_command(&mut shell, "com.example.fickle", "loop", window).await;
        assert_eq!(went_wrong(plugins(&mut shell).await), "plugin.too_long");
        // The runtime went with it: the next command starts the plugin afresh.
        let _ = toasts(&mut shell);
        let _ = run_command(&mut shell, "com.example.fickle", "fine", window).await;
        assert_eq!(texts(&toasts(&mut shell)), ["fine"]);
        assert_eq!(went_wrong(plugins(&mut shell).await), "");
    });
}

#[test]
fn a_plugin_loaded_again_takes_its_own_place_and_forgets_what_went_wrong() {
    run(async {
        let mut shell = shell();
        let (window, _, _) = shell.open_window().await;
        let first = manifest("com.example.again", "Again", "", &[("go", "Go")]);
        let _ = installed(
            &mut shell,
            &first,
            "let n = 0; webtiger.commands.on('go', () => { n += 1; throw new Error(String(n)); });",
        )
        .await;
        let _ = run_command(&mut shell, "com.example.again", "go", window).await;
        assert_eq!(plugins(&mut shell).await[0].went_wrong, "plugin.script");

        let second = manifest("com.example.again", "Again, Better", "", &[("go", "Go On")]);
        let entry = installed(
            &mut shell,
            &second,
            "webtiger.commands.on('go', () => webtiger.ui.toast('second'));",
        )
        .await;
        assert_eq!(entry.name, "Again, Better");
        let page = plugins(&mut shell).await;
        assert_eq!(page.len(), 1, "in its own place");
        assert_eq!(page[0].went_wrong, "");
        assert_eq!(page[0].commands[0].title, "Go On");
        let _ = toasts(&mut shell);
        let _ = run_command(&mut shell, "com.example.again", "go", window).await;
        assert_eq!(
            texts(&toasts(&mut shell)),
            ["second"],
            "the new script runs"
        );
    });
}

#[test]
fn plugins_are_kept_across_a_quit() {
    let folder = tempfile::tempdir().unwrap();
    run(async {
        let mut shell = FakeShell::live(folder.path());
        shell.engine.page(LANDED, "Landed");
        let (window, _, _) = shell.open_window().await;
        let script = "webtiger.commands.on('break', () => { throw 1; }); webtiger.commands.on('fine', () => webtiger.ui.toast('kept'));";
        let _ = installed(
            &mut shell,
            &manifest(
                "com.example.kept",
                "Kept",
                r#""tabs""#,
                &[("break", "Break"), ("fine", "Fine")],
            ),
            script,
        )
        .await;
        let _ = installed(&mut shell, HELLO, HELLO_SCRIPT).await;
        let _ = run_command(&mut shell, "com.example.kept", "break", window).await;
        let _ = shell
            .request(request::Kind::SetPluginOn(SetPluginOn {
                id: "com.example.hello".to_owned(),
                on: false,
            }))
            .await;
        let before = plugins(&mut shell).await;
        drop(shell);

        let mut shell = FakeShell::live(folder.path());
        let after = plugins(&mut shell).await;
        assert_eq!(after, before);
        assert_eq!(after[1].went_wrong, "plugin.script");
        assert!(!after[0].on);
        let (window, _, _) = shell.open_window().await;
        let _ = toasts(&mut shell);
        let _ = run_command(&mut shell, "com.example.kept", "fine", window).await;
        assert_eq!(texts(&toasts(&mut shell)), ["kept"], "its script was kept");
    });
}

#[test]
fn a_plugins_commands_are_offered_after_the_windows_own() {
    run(async {
        let mut shell = shell();
        let (window, _, _) = shell.open_window().await;
        let _ = installed(&mut shell, HELLO, HELLO_SCRIPT).await;
        let hello = "Say Hello: com.example.hello hello (Greeter)";
        let say = "Say Something: tab.say";
        // By a word of its title, after the window's own command.
        assert_eq!(
            commands(&suggest(&mut shell, window, "say", true).await),
            [say, hello]
        );
        // By its plugin's name, and by both.
        assert_eq!(
            commands(&suggest(&mut shell, window, "greet", true).await),
            [hello]
        );
        assert_eq!(
            commands(&suggest(&mut shell, window, "greeter hello", true).await),
            [hello]
        );
        assert!(commands(&suggest(&mut shell, window, "wave", true).await).is_empty());
        // Not where the shell does not show them.
        assert_eq!(
            commands(&suggest(&mut shell, window, "say", false).await),
            [say]
        );
        // Not to a private window.
        let (private_window, _, _) = shell.open_private_window().await;
        assert_eq!(
            commands(&suggest(&mut shell, private_window, "say", true).await),
            [say]
        );
        // Not while it is off.
        let _ = shell
            .request(request::Kind::SetPluginOn(SetPluginOn {
                id: "com.example.hello".to_owned(),
                on: false,
            }))
            .await;
        assert_eq!(
            commands(&suggest(&mut shell, window, "say", true).await),
            [say]
        );
        // Typed text is never run as one: nothing ran.
        assert!(toasts(&mut shell).is_empty());
    });
}

#[test]
fn on_their_own_thread_plugins_run_as_they_do_in_line() {
    run(async {
        let mut shell = shell();
        shell.plugins_on_their_thread();
        let (window, tab, _) = shell.open_window().await;
        shell.submit(tab, LANDED).await;
        let _ = installed(&mut shell, HELLO, HELLO_SCRIPT).await;
        let _ = toasts(&mut shell);
        let answer = run_command(&mut shell, "com.example.hello", "hello", window).await;
        assert_eq!(answer, response::Kind::Ack(wt_proto::v1::Ack {}));
        // What the thread says arrives as it says it.
        let mut shown = Vec::new();
        for _ in 0..1000 {
            shown.extend(toasts(&mut shell));
            if !shown.is_empty() {
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
            shell.settle().await;
        }
        assert_eq!(
            texts(&shown),
            [format!(
                r#"{{"id":{tab},"title":"Landed","address":"{LANDED}"}}"#
            )]
        );
        assert_eq!(shown[0].window_id, window);
    });
}
