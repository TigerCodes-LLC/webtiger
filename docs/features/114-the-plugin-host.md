# 114 — The plugin host, and a plugin's commands (W8)

| | |
|---|---|
| **Status** | **Designed; the engine tried on every system the core is built for (step 1, 2026-12-14, §8); the host, the core's side of plugins, the store and the contract built (step 2, 2026-12-14), and gated (gate 156).** No shell shows a plugin yet: Apple's systems (step 3) and Android (step 4) follow. The engine is the owner's choice (D1); the other recommendations of §6 are put to the owner in 000 §11.1, and built on until they say otherwise |
| **Phase** | W8 of [000](000-master-plan.md) §9: "The host and its limits; manifests and permissions; the API". 000 §5.10: a plugin's logic runs in a QuickJS runtime inside the core |
| **Contract** | 1.99 (§4) |
| **Store** | 26: the plugins a person has loaded (§5) |
| **Builds on** | [048](048-the-command-bar.md): the command bar, where the window's commands are offered by their words. [079](079-the-page-of-your-rules.md): a page of the app's own, reached by the command bar. [085](085-an-imported-file-becomes-spaces.md): a file the person picks, read by the shell and handed to the core, and fake mode's stand-in for the system's picker |
| **Last updated** | 2026-12-18 |

## 1. User story

I write a plugin: a folder with a manifest and a script. I load it in WebTiger, which tells me first what it will be able to do. Its command is then in the command bar; I choose it, and it shows me a message with the title of the tab in front. It costs nothing while I do not use it. If it runs away, it is stopped, and the browser goes on as if it had never started.

## 2. What is in it, and what is not

**In:**

- **The host** in the core: QuickJS, through the `rquickjs` crate, one runtime for each plugin, on a thread of the plugins' own, with a ceiling on its memory and limits on each event (§3.2).
- **A plugin:** a folder with `manifest.json` and the script it names, read by the shell from a folder the person picks, handed to the core, checked, and kept in the store (§3.1).
- **The first of the API** (§3.4): `webtiger.commands.on`, `webtiger.tabs.active()` with the `tabs` permission, and `webtiger.ui.toast()`.
- **A plugin's commands in the command bar,** matched as the window's own are (048), and done by the plugin (§3.5).
- **A page, "Plugins",** on Apple's systems and Android: what is loaded, what each plugin may do, its commands; "Load from Folder…", a switch, and Remove. Before a plugin is loaded, the person is shown what it may do, in plain words, and asked (§3.7).
- **Codes** for what the core refuses, and the shells' words for them and for the one permission.

**Not in, each with where it goes:**

- **Content scripts and styles, panels, toolbar buttons and menu items, keywords, themes, a new-tab page, filter lists, link rules, Space templates and a credential provider** (000 §5.10): each a later part of W8.
- **Events other than a command** (a tab's load, a Space shown): with the parts of the API they belong to.
- **`storage`, `net.fetch`, and the rest of the API:** later in W8, each with its permission.
- **A plugin on in some Spaces and off in others:** later in W8. Here a plugin is on or off for the whole app.
- **The tools for making plugins:** reloading as the folder's files are saved, the inspector, `webtiger plugin new`, `dev` and `pack`. Later in W8. `console.log` and its kin are there, so that a script that uses them runs, and what they are given is dropped.
- **A signed `.wtplugin`, the public index, and the block list:** later in W8.
- **Tweaks and userscripts:** later in W8.
- **Modules (`import`), more than one script, and timers (`setTimeout`):** later. `main` is one script, run as a script.
- **Windows:** not built (CLAUDE.md).
- **Sync of which plugins are loaded** (000 §5.11): W9.

## 3. The design

### 3.1 A plugin, and loading it

A plugin is a folder. **Its manifest,** `manifest.json`, says what 000 §5.10 has it say:

```json
{
  "id": "com.example.hello",
  "name": "Hello",
  "version": "1.0.0",
  "description": "Says hello to the tab in front.",
  "main": "main.js",
  "permissions": ["tabs"],
  "commands": [{ "id": "hello", "title": "Say Hello" }]
}
```

- **`id`:** two or more parts joined by dots, each of lower-case letters, digits and hyphens; at most 100 characters. A plugin loaded again with an id that is loaded already takes the old one's place (§3.6).
- **`name`:** 1 to 40 characters, as the person sees it: not blank, and with no control character and none of those that turn the direction of the text after them, which could make one name read as another.
- **`version`:** one to three numbers joined by dots.
- **`description`:** optional; at most 200 characters, of the kinds a name may have.
- **`main`:** the script's file name, in the folder itself (no folder in the name, not starting with `.`), ending in `.js`; one of the files handed over, and text (UTF-8).
- **`permissions`:** optional; names the core knows. In 114 there is one, `tabs`. A name the core does not know is refused, so that a plugin never runs with less than it asked for while nobody knows why (D5).
- **`commands`:** optional; at most 20, each an `id` (lower-case letters, digits and hyphens, at most 40 characters, none twice) and a `title` (1 to 60 characters: the author's words, in the author's language).
- **Anything else is refused** (`plugin.manifest_key`): a manifest written for a later WebTiger, which asks for something this one cannot give, is not taken in part (D5).
- **What is wrong first is said:** a field that must be there and is not has its own code (`plugin.id` and the rest); a field of the wrong kind is `plugin.manifest`. A manifest may start with a byte-order mark, which is passed over.

**The shell reads the folder; the core reads the files** (D4). The person picks a folder in the system's picker. The shell reads `manifest.json` and every `.js` file at the folder's top (at most 32 files, each at most 1 MB, 2 MB in all) and hands them to the core with their names. The core never reads a path: on every system a folder a person picked is the shell's to open (an address with its own access on Apple's systems, a document tree on Android). Of what it is handed, the core keeps what the manifest names, and nothing else.

**The core says what it would load before it loads it.** The shell first asks the core to read the files (`ReadPlugin`). The core checks them as it would to load them, and answers with the plugin as the page would list it, or the code of what is wrong. The shell shows the person the plugin's name and what it may do, in plain words, and loads it only when they say so (`InstallPlugin`, which checks again: what is loaded is what is sent then).

**The manifest is read by QuickJS's own `JSON.parse`,** in a runtime of its own with a ceiling of 1 MB, on the core's thread. The app's crates have no other reader of JSON (`Core/Cargo.toml` says why), and this one is already there. A manifest is at most 64 KB.

### 3.2 The host, its thread and its limits

**One runtime for each plugin, on a thread of the plugins' own** (D2). The core's thread never runs a plugin's code: a contract round trip there is to take 2 ms, and suggestions for what is typed 10 ms (000 §7), and a plugin may run for a quarter of a second at a stretch. The core's thread hands the plugins' thread what is to be done, and goes on. What a plugin asks of the API comes back to the core's thread, which checks its permission and answers it from the models (§3.4).

- **The thread** is started the first time a plugin is to run. It is never stopped by the core, and while no plugin's runtime is alive it waits for work with no timer: an idle core still wakes for nothing (000 §7).
- **A runtime** is made for an event, the plugin's script run in it first. It is dropped after 30 seconds without an event (000 §5.10), or at once when its plugin is switched off, removed, or loaded again.
- **Its ceiling** (D3) is 16 MB of memory, by QuickJS's own count, and 256 KB of stack. A script that asks for more is refused the memory: QuickJS throws, and if nothing catches it the event ends (`plugin.memory`). Recursion past the stack ends it with the same code: to the person, both are a plugin that wanted more than it may have.
- **Its limits for each event** (D3): its code may run for 250 ms at a stretch, a regular expression's search included (QuickJS's looks at the clock as it goes); it may ask the API 100 times; and the event may last 5 seconds in all, its waits on the core's answers included. Past any of them the event is stopped (`plugin.too_long`, `plugin.too_many_calls`), and no `try` of the script's can stop the stop. Running the script as the runtime is made has 1 second.
- **Whatever goes wrong drops the plugin's runtime** (step 2): a limit passed, memory refused, or a script that threw with nothing to catch it. The plugin's other events end with it, unheard, and the next event starts the plugin afresh: no runtime goes on from a state its script did not mean to leave it in.
- **QuickJS has nothing but the language** here: no files, no network, no timers, no modules of the system's. rquickjs builds the engine without QuickJS's own library of the system's (`quickjs-libc`). The API of §3.4 is a plugin's only way out of its runtime.
- **What went wrong last** is kept with the plugin, as a code (`plugin.script`, `plugin.memory`, `plugin.too_long`, `plugin.too_many_calls`), and the page says it (§3.7). It is written in no log: what a plugin threw may hold what a person visited. A command that goes right forgets it.

### 3.3 The host in the core's tests

In the app, and in fake mode, the host runs on its thread. The core's own tests (`FakeShell`) have it run on the core's thread instead, as the core publishes what changed after each request, so that what a plugin does is settled as everything else is; one of them has it on its thread, as the app does (`FakeShell::plugins_on_their_thread`), and the host's own tests run it on its thread and without it. What the host does with a message is the same function either way. On the core's thread nothing watches the 5 seconds of an event or the 30 of a quiet runtime: those are the thread's, and its tests see them.

### 3.4 The API (114)

```js
webtiger.commands.on("hello", async () => {
  const tab = await webtiger.tabs.active();
  webtiger.ui.toast(`Hello from ${tab.title}`);
});
```

- **`webtiger.commands.on(id, handler)`:** the handler of a command the manifest names. A second handler for the same command takes the first's place; a command the manifest does not name, or a handler that is no function, throws a `TypeError`. The handler is called with no arguments. Where it returns a promise, the event lasts until the promise is settled, within the limits of §3.2; a promise refused is what went wrong (`plugin.script`). A command with no handler ends at once, as one that went right.
- **`webtiger.tabs.active()`:** a promise of the tab in front of the window the event came from, as `{ id, title, address }` (the id a number), or `null` where that window has gone. The address is that of the page that committed in the tab, never one on its way there, which may be what the person typed (CLAUDE.md); an empty tab's title and address are empty. It needs `tabs`; without it the promise is refused with an `Error` whose message is `plugin.permission`.
- **`webtiger.ui.toast(text)`:** shows `text`, at most 200 characters (more are cut), to the person, in the window the event came from, with the plugin's name. At most 3 to an event; more are dropped. It needs nothing.
- **`console.log`, `info`, `warn`, `error`, `debug`:** there, and what they are given is dropped (§2).
- **`webtiger` cannot be replaced or deleted,** and it and its parts are frozen: a plugin cannot take the API from itself, or put another in its place. Beyond it there is the language and nothing else: no `require`, `process`, `setTimeout` or `fetch`.
- **A plugin's script is strict code,** as if it began with `"use strict"`: `rquickjs` runs a script so unless told otherwise, and the host does not tell it otherwise. Writing to a name never declared throws a `ReferenceError`, and writing to what cannot be written (`webtiger` itself) a `TypeError`, where loose JavaScript would pass over both.

**Every call is answered on the core's thread.** The permission is checked there against what the person granted when they loaded the plugin, as the store has it, and the answer is made from the models. The core's thread is where a plugin's question becomes the person's data, and nothing a plugin's runtime says of itself is taken for its permission.

### 3.5 A plugin's commands in the command bar

**Offered as the window's commands are** (048 §3). With each question, a shell that shows plugins' commands says so (`SuggestAddresses.plugin_commands`). The core offers the commands of the plugins that are on for which each word typed starts a word of the command's title or of its plugin's name: at most 3, by the plugins' names and in each manifest's order, after the window's own commands and within their share of the rows. **Never in a private window:** no plugin runs for one (D6).

A row says its command's title, and at its end the plugin's name, where a window's command says "Command". **Chosen,** the shell asks the core to run it (`RunPluginCommand`, with its window). The core answers once the command has been handed to the plugins' thread; what the plugin shows follows (`PluginToast`, to that window).

As every command, it is done only when its row is chosen: typed text is never done as one (048 §3).

### 3.6 What is kept

Each plugin is kept in the store (§5): its manifest as it was loaded and what was read from it, its script, the permissions granted, whether it is on, and what went wrong last. **The permissions granted** are all those it asked for, granted when the person said yes to loading it (D7). A plugin loaded again with an id that is loaded already takes the old one's place, with what it now asks for; what went wrong is forgotten, and the old one's runtime is dropped, with what it was running. Switched off or removed, a plugin's runtime is dropped too.

### 3.7 The shells

**Apple's systems** (step 3):

- **The page, "Plugins",** reached by the command bar ("Plugins"), and on a Mac from the app's menu: each plugin with its name, version and description; what it may do, in plain words; its commands; a switch; and Remove. "Load from Folder…" at its top.
- **"Load from Folder…"** opens the system's picker of folders. The shell reads the files from the address the picker gives (§3.1), asks the core to read them, and asks the person: "Load “Hello”?", with what it may do ("See your tabs’ titles and addresses"), or that it asks for nothing; "Load" or "Cancel". What the core refuses is said in words (`error.plugin.*`).
- **The question is the page's own** (step 3, 2026-12-14): the plugin as it would be listed, with what it may do, in the place of the list while it is asked, as the import page shows what a file holds before its Spaces are added (085). No dialog of the system's, so that it has its pictures as the page's other states do.
- **The shell reads no more than a plugin may have:** a folder with more files than that, or a file larger, is said to be too big (`plugin.too_big`, as the core would say) by the sizes the system gives, without being read. A folder the shell cannot read is `plugin.not_read`, a code of the shell's own, as the import page has `import.not_read`.
- **A plugin's command** among the address field's rows, as §3.5 says.
- **What a plugin shows** (`PluginToast`): a line at the foot of the window, with the plugin's name, for 4 seconds, which VoiceOver reads as it appears.
- **Fake mode** has no picker: no test puts a dialog of the system's on the screen. `WEBTIGER_FAKE_PLUGIN='{"manifest.json": "…", "main.js": "…"}'` is the folder chosen when "Load from Folder…" is pressed, as its files' names and text, in the picker's place, as `WEBTIGER_FAKE_IMPORT` is the import's file (085). Without it, fake mode has no folder to choose, and shows no picker. The suites' plugin is kept in `Fixtures/plugins/hello`.

**Android** (step 4): the same page and question; the system's picker of a document tree (`ACTION_OPEN_DOCUMENT_TREE`), and the files read through it; a Snackbar for what a plugin shows; `--es webtiger.fake.plugin '<the same JSON>'` in fake mode.

## 4. The contract (1.99)

Added; nothing is changed or removed.

```proto
message PluginFile {
  string name = 1;            // as in the folder: "manifest.json", "main.js"
  bytes content = 2;
}
message ReadPlugin { repeated PluginFile files = 1; }      // → PluginRead, or a plugin.* code
message InstallPlugin { repeated PluginFile files = 1; }   // → PluginInstalled, or a plugin.* code
message QueryPlugins {}                                    // → PluginsPage
message SetPluginOn { string id = 1; bool on = 2; }        // → PluginsPage; plugin.unknown
message RemovePlugin { string id = 1; }                    // → PluginsPage; plugin.unknown
message RunPluginCommand {                                 // → Ack once handed over; plugin.unknown,
  string plugin = 1;                                       //   plugin.off, plugin.command_unknown,
  string command = 2;                                      //   window.unknown, plugin.private,
  uint64 window_id = 3;                                    //   plugin.unavailable
}

message PluginEntry {
  string id = 1;
  string name = 2;
  string version = 3;
  string description = 4;
  repeated string permissions = 5;       // codes: "tabs"; the shells say them in words
  repeated PluginCommand commands = 6;
  bool on = 7;
  string went_wrong = 8;                 // a plugin.* code, or empty
}
message PluginCommand { string id = 1; string title = 2; }
message PluginRead { PluginEntry plugin = 1; }
message PluginInstalled { PluginEntry plugin = 1; }
message PluginsPage { repeated PluginEntry plugins = 1; }   // by name, then id

// The command bar (048):
message SuggestAddresses { … bool plugin_commands = 6; }
message AddressSuggestion { … PluginCommandRef plugin_command = 7; }   // set: a plugin's command, `title` its title
message PluginCommandRef { string plugin = 1; string command = 2; string plugin_name = 3; }

// An event, to the window the command was run for:
message PluginToast {
  uint64 window_id = 1;
  string plugin = 2;
  string plugin_name = 3;
  string text = 4 [(wt.redact) = true];   // may hold a page's title
}
```

In the envelope: the requests are 101 to 106, the answers 33 to 35, and `PluginToast` is the event 3.

The codes: `plugin.manifest` (none, not JSON, not an object, or a field of the wrong kind), `plugin.manifest_key`, `plugin.id`, `plugin.name`, `plugin.version`, `plugin.description`, `plugin.main`, `plugin.permission_unknown`, `plugin.command`, `plugin.too_big`; `plugin.not_kept` (the store would not keep it); and `plugin.unknown`, `plugin.command_unknown`, `plugin.off`, `plugin.private`, `plugin.unavailable` (the plugins' thread could not be started); and what went wrong as it ran: `plugin.script`, `plugin.memory`, `plugin.too_long`, `plugin.too_many_calls`. `plugin.permission` is what a refused call's promise says to the plugin, and is never said to a shell.

## 5. The store (26)

```sql
CREATE TABLE plugin (
    id TEXT PRIMARY KEY NOT NULL,
    name TEXT NOT NULL,
    version TEXT NOT NULL,
    description TEXT NOT NULL,
    manifest TEXT NOT NULL,             -- as it was loaded
    script TEXT NOT NULL,               -- what `main` names
    granted TEXT NOT NULL,              -- the permissions granted, by a space
    switched_on INTEGER NOT NULL CHECK (switched_on IN (0, 1)),
    loaded_at INTEGER NOT NULL,         -- by the core's clock
    went_wrong TEXT NOT NULL            -- a code, or ''
) STRICT;
CREATE TABLE plugin_command (
    plugin_id TEXT NOT NULL REFERENCES plugin (id) ON DELETE CASCADE,
    position INTEGER NOT NULL CHECK (position >= 0),
    id TEXT NOT NULL,
    title TEXT NOT NULL,
    PRIMARY KEY (plugin_id, id)
) STRICT, WITHOUT ROWID;
```

What was read from the manifest is kept beside it, so that the core reads no JSON as it starts. A plugin's script is read from the store only when one of its commands is run; the core keeps the rest in memory from its start.

## 6. Decisions

| # | Question | Recommended | Other choices |
|---|---|---|---|
| D1 | The engine | QuickJS-ng, through `rquickjs` (MIT both); the owner's word, 2026-12-14, as WT-D11 recommends | Boa, written in Rust: no C in the core, but larger and slower, with no ceiling of its own on memory |
| D2 | Where a plugin's code runs | A thread of the plugins' own, one for every plugin, started the first time one runs; a plugin's runtime dropped after 30 s without an event | The core's thread: the simplest, but a plugin's quarter second is a hundred times the core's budget for a round trip. A thread for each plugin: more threads, for no gain while plugins do so little |
| D3 | The limits | 16 MB and 256 KB of stack for a runtime; for an event, 250 ms at a stretch, 100 calls and 5 s in all; 1 s to run the script first | No limit on the calls, which lets a plugin keep two threads busy asking; a time limit on the whole event only, which lets a loop run that long |
| D4 | Who reads the folder | The shell, which hands the core the files | The core, by a path: on no system but a Mac outside its sandbox could it open a folder the person picked |
| D5 | What the core does not know in a manifest | Refused, whether a key or a permission | Passed over, as browsers' extensions pass over what they do not know |
| D6 | Private windows | No plugin runs for one, and no plugin's command is offered there | A switch for each plugin, as Firefox has for its extensions |
| D7 | Which permissions are granted | All a plugin asks for, when the person says yes to loading it | Some asked for only when first used: later in W8, if a plugin needs it |
| D8 | What a plugin shows | A line at the foot of its window, with the plugin's name, for 4 s; at most 3 to an event | The system's notifications, which need the system's permission and stay after |

## 7. Tests

- **The trial (step 1):** `rquickjs` built for every target the core is built for (`aarch64-apple-darwin`, `x86_64-apple-darwin`, `aarch64-apple-ios`, `aarch64-apple-ios-sim`, `aarch64-linux-android`, `x86_64-linux-android`, and Linux's `x86_64-unknown-linux-gnu`, as CI builds the core); a script run, and its limits seen to hold, on the Mac, the iPhone simulator and the Android emulator, by a test of the trial's own that is not kept; the bindings made for iOS and Android compared with those the crate has for the same processor; what the engine adds to the core's library, measured.
- **The host (step 2, `wt-plugins`):** a manifest read, and each refusal of §3.1 and §4 (twelve tests); and, of the runner and its thread (twenty-one): a command's handler run, its ask answered and what it shows then; a command with no handler, and one that ends at once; `tabs.active()` answered with a tab and with `null`, and refused, caught and not; a script that throws, as it is run and as it handles; the runtime kept between commands, and made again for a plugin loaded again; a runtime dropped after a quiet spell (a shorter one, in the test); an event that waits past 5 s stopped; an endless loop, one in a `try`, a regular expression that never ends, and a loop after an answer, each stopped near 250 ms; the first run's second; memory past the ceiling, by an array, by recursion and by a typed array; the 100th call answered and the 101st refused, caught or not; three things shown and the fourth dropped, and 200 characters kept of a longer one; nothing but the language there; the API that cannot be taken from the plugin; a plugin's events sharing its runtime and ending with it; answers to nobody passed over; and, on its thread, a command run, the thread ending with the host, and an event stopped by time with nothing said to the thread.
- **The core (step 2, through `FakeShell`, twelve tests):** a plugin read without being loaded, and what is wrong with one refused by its code; loaded, listed, switched off and on, loaded again in its own place, and removed; kept across a quit, with what went wrong, whether it is on and its script; its command offered for a word of its title and of its plugin's name, and not offered when the shell does not ask, in a private window, or while it is off; run, and what it shows said to its window with the title and address of the tab in front, for one window and for another; told only the page that committed, never an address on its way; refused without the permission; a command refused where it may not run; what went wrong kept and forgotten; the same command on the plugins' thread, as in the app. The store (four tests): a plugin kept, read, switched, marked and removed, its commands with it, and the migration from an older store.
- **Apple's systems (step 3):** the page's states and the question, against `ScriptedCore`, and their pictures on the three systems; a Mac and an iPhone UI test in fake mode: the suites' plugin loaded, its command found in the command bar and chosen, and what it shows seen with the test site's page's title.
- **Android (step 4):** the same on the JVM, in pictures, and on a device.

## 8. What is not verified

- **Whether Apple's App Review takes a plugin a person loads on an iPhone or iPad.** Its guidelines (as last updated on 16 October 2026) do not ask for WebKit's JavaScript to run software of this kind. Two of them bear on it. 2.5.2 says an app may not "download, install, or execute code which introduces or changes features or functionality of the app". 4.7 lets apps offer "plug-ins" not in the binary, and asks of software offered in an app an index with universal links, a way to report it, an age limit, and the person's consent each time data is shared with it (4.7.3). A plugin the person loads from their own files is not offered by the app; whether a reviewer reads 2.5.2 so is not known before a review. The public index, later in W8, would be software offered, under every rule of 4.7. The owner's to weigh before the iPhone's build is sent for review (000 §11.1).
- **Linux and an Intel Mac, run.** The engine was built for an Intel Mac and not run (this Mac has no Rosetta); Linux's build, from the crate's own bindings, is CI's.
- **Android's build on Linux.** CI builds Android's core on Linux, where Android's Gradle task names Clang's library in the NDK if it finds one, as the trial did on a Mac; not tried there.
- **A plugin in the app.** No shell runs a command yet (step 3): the host has run on its thread only in tests.
- **`cargo deny`** passes (step 2), with five warnings of a crate there in two versions (`itertools`, `shlex`, `syn`, `thiserror` and its derive), all brought by `bindgen`, which only iOS's and Android's builds of the engine use.

**Found in the trial (step 1, 2026-12-14).** In a program of the trial's own, outside the repository, built as the core is (release, fat LTO):

- **Built** for `aarch64-apple-darwin`, `x86_64-apple-darwin`, `aarch64-apple-ios`, `aarch64-apple-ios-sim`, `aarch64-linux-android` and `x86_64-linux-android`: `rquickjs` 0.15.0, with QuickJS-ng 0.18.0 (MIT both).
- **The bindings.** The crate has its own for the Macs, Linux and Windows, and none for iOS or Android: there they are made as it is built, from the engine's header, by `bindgen` and Clang's library, with the system's headers named for each target (`BINDGEN_EXTRA_CLANG_ARGS_<target>`: the iOS SDK's; the NDK's sysroot). Xcode's library made iOS's. For Android the NDK has a library of its own, for both of a Mac's processors, which `LIBCLANG_PATH` names, so that Android's build needs nothing outside the NDK; the bindings made with it were the same. The bindings made were line for line the crate's own for the same processor: iOS's those of the Mac's arm64, and Android's those of Linux, but for the numbers `bindgen` gives enums without names.
- **Run** on the Mac (arm64), in the iPhone 17 simulator (iOS 26) and on the Android emulator (arm64, Android 16), with the same twelve checks, which passed on each: a manifest read by `JSON.parse`, and one refused; a runtime made, and the script run in it, in 0.1 to 0.3 ms, using 110 to 117 KB by QuickJS's count; a command's handler run, its ask answered later, and what it showed then; an endless loop stopped at 250 ms, and nothing a script catches; memory past the ceiling refused, as a JavaScript error (`out of memory`); recursion past the stack refused; a command the manifest does not name refused; and every runtime freed.
- **What the engine adds** to a program built as the core is, against an empty one: 879 KB on a Mac, 854 KB on iOS, 1,078 KB on Android (symbols kept).
- **A function the host gives a plugin takes its context as a parameter, and never keeps one.** One of the trial's kept its context, which kept the context alive for ever; QuickJS's own check then stopped the program as the runtime was freed. The host is to be written so (step 2).
- **The jobs a promise leaves** are run by `rquickjs` 0.15 only through a promise (`Promise::finish`): the host runs them all by waiting on one that nothing settles, until the engine says there is nothing left to do.

## 9. Done checklist

- [ ] The owner's word on §6, but for D1 (put to them in 000 §11.1 on 2026-12-14).
- [x] The trial of the engine (step 1), on 2026-12-14: built for every target the core is built for, and run on a Mac, in the iPhone simulator and on Android's emulator (§8).
- [x] The dependency's reason in `Core/Cargo.toml`, and `cargo deny` passing (step 2).
- [x] The core, the store and the contract (step 2), on 2026-12-14: the host in a crate of its own (`wt-plugins`), and the core's side of it in `wt-app`.
- [x] The gate over steps 1 and 2: gate 156, on 2026-12-14: `lint`, `core` (1429, and the strings tool's 34), `unit` (779 on the Mac), `build`, the Mac's UI suite (127), `ios` (747 on the iPhone simulator), the iPhone's UI suite (93) and `android` (856 and 45 on the JVM, run, as the contract they are built from had changed), each on its first run; and `android-device` (322 on the emulator), on its second. On the first, two of its tests failed that touch no plugin: one of the adapter's, which said that a load begun at once after another had failed (`net.cancelled`), and one that waited for the WebView to say a Site's link to a screen reader. Each then passed alone three times, and the whole stage passed when it was run again on 2026-12-18, on the same code. Neither had been seen to fail before.
- [ ] Apple's systems (step 3), in two parts: (3a) the page, "Plugins", reached by the command bar and the Mac's app menu, with the question before loading, fake mode's folder, the suites' plugin, its pictures and a UI test that loads it; (3b) a plugin's commands among the command bar's rows, run when chosen, and what a plugin shows at the foot of its window, with their pictures and a UI test that runs the suites' plugin's command.
- [ ] Android (step 4).
- [ ] 000's W8 paragraph and §11.1, and 001.
- [ ] `Tools/test.sh all` green.
