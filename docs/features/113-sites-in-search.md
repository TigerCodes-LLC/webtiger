# 113 — Sites in the system's search (W7)

| | |
|---|---|
| **Status** | **Designed, and built in the core and on Apple's systems (steps 1 and 2, 2026-12-14), gated (gate 155), and tried by hand on the iPhone simulator (step 3, 2026-12-14): the system's search found a Site kept, and the app showed it in front when it was picked (§8).** The recommendations of §6 are put to the owner in 000 §11.1, and built on until they say otherwise |
| **Phase** | W7 of [000](000-master-plan.md) §9: "Spotlight for Sites" |
| **Contract** | 1.98 (§4) |
| **Store** | 25: a Site's key (§5) |
| **Builds on** | [039](039-sites.md): Sites. [096](096-every-window-kept.md): every window kept, each with its own rows. [061](061-a-space-put-away.md): a Space no window shows is put away. [103](103-shortcuts-from-outside.md): asks from outside the app, the window that takes them, and App Intents in the package. [088](088-deleting-a-space.md) D8: a number of the core's that is never given twice |
| **Last updated** | 2026-12-14 |

## 1. User story

I keep my mail, my calendar and my team's board as Sites, in two Spaces. On my Mac I press ⌘Space and type "cal": among what Spotlight finds is my Calendar, from WebTiger, in my Work Space. I press Return, and WebTiger comes forward showing Work, with Calendar in front. On my iPhone I pull down the home screen and type the same, with the same result. A Site I stop keeping is no longer found.

## 2. What is in it, and what is not

**In:** each Site has a key of the core's that it keeps for as long as it is a Site; the core lists every Site, with its Space; the core shows a Site by its key, in the window whose row holds it; on Apple's systems the shell puts every Site in the system's search, and picking one there shows it; on the Shortcuts app, an "Open Site" action comes with it (§3.4).

**Not in, each with where it goes:**

- **Android** (D6): it has no system search that an app adds its things to, as Spotlight is. What a launcher's search finds of an app is its shortcuts, which are 103's four. Should a launcher be found that shows what an app gives the system's search (AppSearch's documents that the system may show), Sites could follow; none can be seen on the emulator.
- **Windows**: its search, and the jump list, with the rest of the Windows shell.
- **A Site's icon** in the system's results: the core keeps a site's icon as the bytes it came as (046), which may be of a kind the system does not draw. Later, as a picture the shell makes of it.
- **Tabs that are not Sites, history and bookmarks**: they come and go; a Site is what the person chose to keep.
- **A phrase for Siri** ("Open ‹a Site› in WebTiger"), an App Shortcut: 103's App Shortcuts are the app's few; a Site's could follow.
- **A setting of WebTiger's own** to keep its Sites out of the system's search (D5): the system's own settings do it.

## 3. The design

### 3.1 A Site's key

A Site's identity until now is its tab's, which is a number of the run: the next run gives the same Site another. Something kept outside the app, as the system's search keeps what it is given, needs a name for the Site that outlives a quit. So **a Site has a key** (D1):

- **Given when the tab becomes a Site**: kept (039), or brought in by an import (085). It is a number of the core's, the next of a count that only grows.
- **Kept with the Site**, across a quit, and as it moves: in its row, into and out of a Group, to another Space, to another window. Undoing a letting go (044) puts back the Site with the key it had.
- **Never given twice.** The store remembers the largest key there has been (as it remembers the largest number a Space has had, 088 D8), so a key that went with its Site is never another Site's: an entry the system's search kept a moment too long cannot show another Site.
- **Lost when the Site is let go**, and with its Space when that is deleted.

### 3.2 What the core offers

- **`QuerySites`** lists every Site: of every kept window (096), the windows that are open and those that wait for a window, of every Space they keep, those put away (061) among them. Each with its key, its name (what it is called while it is asleep, 039), its home, and the number of its Space. In the order of the windows, then of each window's Spaces as the person orders them, then of each row. A private window keeps nothing, and has no Site.
- **`OpenSite`**, with a key, shows that Site: the open window whose row holds it shows the Site's Space, as `SwitchSpace` shows one (a Space put away comes back), and the Site comes in front, as `ActivateTab` brings it (asleep, it wakes at its home, 039). The answer names that window, for the shell to bring forward. A key no Site has, or one of a kept window that has no window yet, is refused with `site.unknown`.

### 3.3 Which window

What comes from outside is asked of the window of 103 §3.2. A Site is the exception: it is in one window's row, and that window shows it. On the iPhone and the iPad there is one window, which is shown again where a private one is in its place, as for every ask. On a Mac the window that holds the Site comes forward.

**On a Mac, as the app starts:** a pick in Spotlight can start the app, and the window that holds the Site may be one of those the first window opens a moment after it opens itself (096 D3). An ask for a Site waits until no kept window waits any more, for as long as an ask waits for a window (103 §3.2), and is then asked.

### 3.4 Apple's systems: the system's search

- **A Site is an entity** (`SiteEntity`, App Intents' `IndexedEntity`): its identifier is its key; its title its name, or its home's host where it has none; its subtitle the name of its Space, as the app shows it ("Home" for the Space the app made itself, until the person names it).
- **The home's host is a word it is found by** (a keyword of its attributes), so that "mail" finds a Site named "Inbox" whose home is on `mail.example.com` (D2). Its address is not shown.
- **Picking one opens it**: the system runs the app's `OpenIntent` for a Site, whose target is the entity, as Apple's documentation says Spotlight does for an indexed entity whose app has one. The intent asks the session for the Site (`OutsideAsk.site`), and says the core's answer as 103's intents do: nothing where it was shown; "That Site isn't there any more." for `site.unknown`.
- **The Shortcuts app** offers that intent as an action, "Open Site", with every Site to choose from (the entity's query lists those of `QuerySites`).
- **When the system is told** (D3): once the core has started, and each time the app goes behind, every Site at once, in an index of the app's own (Apple's documentation says to use one of an app's own rather than the default), and what is no longer a Site taken out of it. A person changes their Sites in the app, which is in front while they do; the next time it goes behind, the system's search has them. A Mac's app goes behind each time another app comes in front: the Sites are told again only where they are not as they were told last in the run (a name, a Space's name, a Site kept or let go). Where the core does not answer, nothing is told, and what the system has is left as it was.
- **Where it is written:** in the package, with 103's intents (`WTUI`): the entity, its query, the intent, and the index the session tells, which is a protocol with the system's index and a stand-in (§3.5).

### 3.5 Fake mode and a profile

**Fake mode and a profile never tell the system's search anything** (D7): a stand-in keeps what it is given, for the suites to read. A test that put Sites in the system's index would leave them in the search of the machine it ran on. `WEBTIGER_FAKE_ASK` takes `site:<key>` (103 §3.4): the session asks for the Site as the intent asks, for a UI suite to see the window show it. Fake mode's keys are its own, counted from one, as its store is in memory.

### 3.6 Words

In `Localization/strings.json`, as every word is: `intents.site` ("Open Site"), `intents.site.parameter` ("Site"), `intents.site.kind` ("Site"), each written into the apps' String Catalog as 103's are; `error.site.unknown` ("That Site isn’t there any more.").

## 4. The contract

Contract 1.98, adding only:

| What | Kind | What it carries |
|---|---|---|
| `QuerySites` | Request | Nothing. Answered with `SitesPage` |
| `SitesPage` | Response | `sites`: each a `SiteEntry` |
| `SiteEntry` | Message | `site_key`; `name` and `home`, both redacted; `space_id` |
| `OpenSite` | Request | `site_key`. Answered with `SiteOpened`, or refused with `site.unknown` |
| `SiteOpened` | Response | `window_id`: the window that shows the Site |

## 5. The store

Version 25: a saved tab has a `site_key`, nought for a tab that is no Site. The migration gives each Site there is a key, from one, in the order of the windows, their Spaces and their rows, and the setting that remembers the largest key has the largest of them. The session's writing of a row keeps the largest key written there, should it be larger; at a start, the core counts on from the larger of that and of the keys in its rows.

## 6. Decisions

| # | Question | Recommended | Other choices |
|---|---|---|---|
| D1 | What names a Site outside the app | A key of the core's, given when it becomes a Site, kept with it, never given twice | Its Space and its home (a home changes as it sends the browser on, WT-D31, and two Sites may share one); its tab's number (another each run) |
| D2 | What the system's search is given of a Site | Its name, its Space's name, and its home's host as a word to find it by; not its address, nor its icon | Its name only; its whole address |
| D3 | When the system is told | Once the core has started, and each time the app goes behind; every Site at once | At every change, with the core telling the shells when the Sites change; at a quit only |
| D4 | Which window shows a picked Site | The one whose row holds it, which comes forward; a Site that is gone is said so, and nothing opens | Its home opened as a tab in the window 103 §3.2 chooses, Site or no Site |
| D5 | A setting of WebTiger's own | None: the system's own settings say whether an app's things are found in its search | A setting to keep Sites out |
| D6 | Android | Nothing in this feature; its launcher's shortcuts stay 103's four | Sites as dynamic shortcuts, which a launcher's search may find; AppSearch's documents the system may show |
| D7 | Fake mode, a profile and the suites | A stand-in, which keeps what it is given; nothing is put in the system's index by a test, nor by a trial on a Mac | The system's index on the simulators only |
| D8 | The Shortcuts app | The "Open Site" action, which the system needs for Spotlight, offered there too; no phrase for Siri | A phrase too: "Open ‹a Site› in WebTiger" |

## 7. Tests

- **The core** (through `FakeShell`): a Site kept has a key, and keeps it as it moves in its row, into a Group, to another Space and to another window, as it sleeps and wakes, and across a quit; a tab let go has none, and an undo of that gives back the one it had; a key is never given twice, a quit and a Space deleted between; an import's Sites have keys; `QuerySites` lists every kept window's Sites, those of a Space put away among them, and none of a private window; `OpenSite` shows the Site's Space in its window and brings the Site in front, awake, from a Space put away too, and names the window, another window's too; a key no Site has is refused with `site.unknown`.
- **The store:** the migration gives the Sites there are keys, one each, and remembers the largest; a row written keeps its keys, and the largest.
- **Apple's package:** the entity of a Site from the core's list (its title, subtitle and word), its query, the intent asking the session for the Site and saying its answer; the session telling the stand-in every Site as it starts and as the app goes behind, and that the stand-in is what fake mode and a profile tell; fake mode's `site:<key>`.
- **The Mac's UI suite:** in fake mode, the test site's page kept as a Site, an empty tab opened in front of it, and a second Space made and shown; fake mode then asks for the Site (`site:1`): the window shows the Site's Space again, with the Site in front. Not on the standard session: its Sites' homes are of the public web, and a Site shown wakes at its home.
- **Android's JVM:** the client names the new answers (`hasKind`), which its test checks.
- **By hand, on the iPhone simulator** (D7: not on a Mac): a Site kept, the system's search searched, the Site picked. Done in fake mode, with a change of the trial's own that had fake mode tell the system's index, and a test of the trial's own to type and press; neither was kept (§8).

## 8. What is not verified

- **That the system's search keeps the Sites, finds one, and runs the intent when one is picked: seen once, by hand, on the iPhone simulator, and nowhere else.** No test tells the system's search anything (D7): the suites see what the session tells a stand-in, and run the intent and its query as the system runs them. The trial (step 3), on 2026-12-14, on the iPhone 17 simulator (iOS 26): the test site's page kept as a Site, an empty tab opened in front of it, and the app sent to the home screen, the session told the system's search the Site; the system's search, given "Landed", listed it under "WebTiger", between the system's suggestions of the web and its dictionary; pressed, it brought the app forward with the Site in front of the empty tab. What is typed in the system's search there is sent to Apple, which answers with suggestions of the web's; the owner allowed it for this trial. On a Mac it is not to be seen without the owner's word (D7).
- **Found by the trial: the system's search takes nothing from an app that is not signed.** Built with signing off, as the gate builds the iPhone's UI suite, the app's Site reached the system's indexer under the name of the app's process ("WebTiger") instead of the app's identifier, the system refused what the app gave it (`CSIndexErrorDomain` −1000: "Failed to request donation", its connection to `com.apple.SetStoreUpdateService` invalidated), and its search showed nothing of WebTiger's. Signed to run locally, as Xcode signs the simulator's app when nothing says otherwise, the indexer had it under `com.tigercodes.webtiger`, took it, and the search showed it. An app a person runs is signed: this bears on the suites and on trials, and none of the suites looks at the system's search, signed or not (D7).
- **That the Shortcuts app offers "Open Site", with the Sites to choose from.** Not seen: the trial did not open the Shortcuts app, which the owner's word for it did not name. The action is the intent the package's tests run, and the one the system's search ran in the trial.
- **A Mac's app started by a Site picked in the system's search, with windows kept that wait for theirs.** The wait (§3.3) is tested in the package against a scripted core that says windows wait; the app has not been started that way.
- **A store of a person's from before, migrated.** The store's tests make a store of version 24 from one of this build, and see its Sites given keys, as for every migration; no store kept by a person has been migrated.
- **How long the system's search takes to be told two hundred Sites,** as the standard session has: not measured.
- **The iPad**: the iPhone's code, not tried by hand. **Android and Windows**: nothing of it (D6; the Windows shell).

**Found as it was built:**

- **A full build of the core's tests filled the disk** of the machine it was built on (it had 9 GB free): a build of them with neither incremental files nor debug information took 2.7 GB. Not the feature's; its gate built them without incremental files.
- **A Mac's app goes behind each time another app comes in front,** which would have told the system's search every Site at each: the session tells it again only where the Sites are not as it told them last in the run (§3.4).

## 9. Done checklist

- [ ] The owner's word on §6 (put to them in 000 §11.1 on 2026-12-14).
- [x] The core, the store and the contract (step 1): the key, `QuerySites` and `OpenSite`, the migration; through `FakeShell` (`wt-app/tests/site_keys.rs`, 8) and in the store (4); Android's client names the two answers.
- [x] Apple's systems (step 2): the entity, its query, the intent, the index and its stand-in, the session telling it, an ask for a Site and its wait; the package's tests (`SitesInSearchTests`, 8) and the Mac's UI suite (`AskedFromOutsideTests`, 1).
- [x] The trial by hand on the iPhone simulator (step 3), on 2026-12-14: the system's search found the Site, and the app showed it in front when it was picked, with the app signed to run locally (§8).
- [x] The gate over steps 1 and 2: gate 155, on 2026-12-14, every stage on its first run: `lint`, `core` (1380, and the strings tool's 34), `unit` (779 on the Mac, with no login set's store refused in the system's log and nothing asked of the person's contacts), `build`, the Mac's UI suite (127), `ios` (747 on the iPhone simulator), the iPhone's UI suite (93), `android` (856 and 45 on the JVM, run, as the contract they are built from had changed) and `android-device` (322 on the emulator). The core's builds in it were without incremental files (§8).
- [x] 000's W7 paragraph and §11.1, and 001.
