# 085 — An imported file becomes Spaces (W2, after 002)

| | |
|---|---|
| **Status** | **The core's part is built; no shell asks for it yet.** The core reads a portable file handed over in parts, says what it holds and what it would leave out, and makes its Spaces when told, each with its Favourites, Groups, Sites and tabs, asleep: through the contract (1.74), tested with the scripted shell and, with a real portable file, through the C functions. No shell has a command or a page for it. This is the fourth of [002](002-arc-import.md)'s follow-ups, and the one with a date on it: Arc stops working on 22 December 2026, and what a person kept of it is of use only when something turns it into Spaces. The choices of §6 are recommendations, built on by the owner's word of 2026-11-24 (use what is suggested where something waits on a choice, and go on), and stay the owner's to change |
| **Phase** | W2 of [000](000-master-plan.md) §9, by 002 §9: "The import screen: read the portable file into Spaces, Groups, Sites, Favourites and link rules, with a preview and an undo" |
| **Contract** | **1.74** (§4): a file handed over in parts, what it holds said as counts, and made into Spaces when told |
| **Builds on** | [002](002-arc-import.md): the portable file. [024](024-several-spaces.md), [025](025-space-colours.md), [050](050-a-spaces-icon.md): Spaces, their logins, colours and icons. [039](039-sites.md), [041](041-groups.md), [042](042-favourites.md): Sites, Groups, Favourites. [009](009-session-restore.md): a Space's row as the store keeps it |
| **Last updated** | 2026-11-30 |

## 1. User story

I ran `webtiger import arc` before Arc went away, and have a file. In WebTiger I choose that file. It tells me what is in it: 4 Spaces, 212 Sites in 31 Groups, 9 Favourites, 40 tabs; and what it will leave out, and why. I say yes. My Spaces are in the list of Spaces, each with its Favourites, its Groups and its Sites, all asleep until I open one. What I had in WebTiger before is as it was.

## 2. What is in it, and what is not

**In:**

- **The core reads a portable file** (002 §6, version 1), handed over by a shell in parts, and says what it holds as counts: the Spaces it would make, their Groups, Sites, Favourites and tabs, and what it would leave out, each with a code and a count.
- **Told to, it makes the Spaces:** each Space of the file a new Space, after the ones there are, with its name, a colour, its icon where that is one a Space can have, its Favourites, its Groups and their Sites, and its tabs. Nothing is loaded: every tab of an imported Space is asleep, and the Space opens on an empty tab.
- **Logins:** Spaces that share a login set in the file share one here, a new one. No imported Space shares logins with a Space there was: nothing of a file can reach what a person is signed in to.
- **All of it or none:** the Spaces of one file are written together. What was there before is not changed.
- **A shell's part** (step 2): a command, the system's own picker for the file, a page that says what was found before anything is made, and a button.

**Not in, each with where it goes:**

- **Link rules:** there is no model for them yet (W7). They are counted, and left out.
- **Tweaks:** W8. Counted, and left out.
- **The file's archive:** the Archive is a Space's ([049](049-tidying-temporary-tabs.md)); a later step of this. Counted, and left out.
- **An undo.** Undoing an import is removing Spaces, and nothing removes a Space yet: that is a change of its own (what becomes of its logins, its history, its downloads). Until then the preview is the safeguard: nothing is made before a person has seen the counts.
- **The tree shown before it is made:** the preview is counts, and the Spaces' names.
- **Merging into a Space there is,** and noticing that a file was imported before: a second import of the same file makes its Spaces a second time. The preview says how many of its Spaces have the name of a Space there is.
- **Icons of Sites** (002's third follow-up): a Site gets its icon when it is first opened.
- **Reading another browser's own files in the app:** the app reads the portable file. `webtiger import arc` writes one; the other importers are W7.

## 3. The rule

### 3.1 What each thing becomes

| In the file | Becomes |
|---|---|
| A Space | A new Space, after the ones there are, in the file's order |
| Its name | The name, tidied as a typed name is (one line, sixty characters). A Space with none is nameless, as the Space the app made is until it is named |
| Its colour (`#RRGGBB`) | The nearest of the nine a Space can have, by hue; a colour with next to no hue is grey. A Space with none is given one as any new Space is: the first that no Space has (D4) |
| Its icon | An emoji that is one of those a Space can have is kept. Any other, and a name out of another app's own set, is none |
| Its login set | Spaces of the file that name the same one share logins: the first of them has a new login set, the others share with it |
| Its Favourites | Favourites, in order, as many as a row may have (twelve). Those past twelve are Sites in no Group: none is lost |
| A Group | A Group, shut (D5), with the name tidied as a typed name is. One with no name is none: its Sites are in the Group it was in, or in no Group |
| A Group in a Group | A Group of its own, after the one it was in, with its own name (D6): WebTiger's Groups do not nest |
| A Group past the sixty-fourth of a Space | None: its Sites are in no Group |
| A Site | A Site, asleep: its home the address, its name the title (the address's host where it has none) |
| A title | One line, with nothing in it that is not shown, and no more than three hundred characters |
| The order of a Space's rows | A row's own (041, 042): the Favourites; the Sites in no Group; each Group's Sites, Group by Group; the tabs. So a Site that stood between two Groups in the file stands before them here, among the Sites in no Group, in the file's order. The Favourites past twelve are the first of those |
| A tab | A tab that is no Site, asleep, last shown when the file says it was last active (now, where it does not say, or says a time to come) |
| An address that is not of the web (`http`, `https`), or is longer than 8,192 bytes | Left out: a Site or a tab of a file can be sent nowhere a typed address could not go, and not to a file, a script or another app |
| Rows past the five-thousandth of a Space | Left out (D7) |
| Spaces past the thirty-two there may be in all | Left out: the first of the file that fit are made |

A Space is made with an empty tab at its end, which is the one in front (D3): opening an imported Space loads nothing until a person chooses something in it.

### 3.2 What is said before anything is made

When the last part of a file has come, the core says what it would make and what it would leave out. Nothing is made by reading. What is said is counts, and the names the Spaces would have: no address, and no title.

Left out or changed, each as a code and a count:

| Code | Counts |
|---|---|
| `import.spaces_over` | Spaces left out for want of room among the thirty-two |
| `import.spaces_named_as_one_there_is` | Spaces whose name a Space already has (they are made all the same) |
| `import.addresses_refused` | Sites and tabs left out for an address that is not of the web |
| `import.rows_over` | Sites and tabs left out past a Space's five thousand |
| `import.favourites_over` | Favourites kept as Sites, past twelve |
| `import.groups_flattened` | Groups that were inside a Group |
| `import.groups_unnamed` | Groups with no name, whose Sites are kept without them |
| `import.groups_over` | Groups past a Space's sixty-four |
| `import.icons_not_kept` | Spaces whose icon is none a Space can have |
| `import.link_rules`, `import.tweaks`, `import.archived` | What the file has of each, none of which is read yet |

And what the file itself says was left out when it was written (its own notes), passed on as they are: codes and counts.

### 3.3 What is refused

- **`import.too_large`:** more than 32 MiB handed over. What was gathered is dropped.
- **`portable.malformed`, `portable.wrong_format`, `portable.newer`:** it is no portable file, or one from a later WebTiger (002 §6). Dropped.
- **`import.unavailable`:** the core was given no reader of the file's format. (The core's library gives itself one: §5.1.)
- **`import.nothing_read`:** told to make Spaces, with no file read to its end.
- **`import.no_room`:** told to make Spaces, and there are thirty-two already. (Read, such a file says so: every Space of it is over.)

A file that is read is kept until its Spaces are made, until another is read, or until the shell says it is done with. One is kept at a time.

### 3.4 What a shell does (step 2, designed; not built)

- **The command** is "Import…": in the command bar, by its words; and on the Mac in the File menu (D10). It opens a page over the window.
- **The page** first says what it is for, and has one button, "Choose File…", which opens the system's own picker for a file (D11). The file's bytes are handed to the core in parts of a megabyte, and the page says "Reading…" meanwhile. A file larger than the core takes is not read into memory to find that out: its size is asked first.
- **What was found** is then said, before anything is made: where the file came from, when the shell has words for that ("From Arc"); the names of the Spaces it would add; and a line for each count, as a name and a number ("Spaces: 4", "Groups: 31", "Sites: 212", "Favourites: 9", "Tabs: 40"), which needs no plural. Under them, what would be left out or changed, each a line in the shell's words with its number; what the file itself says was left out when it was written is one line, with the sum (D12). Two buttons: "Import" and "Cancel". A file with no Space in it says so, and has no "Import".
- **"Import"** asks the core to make the Spaces. The page then says how many were added, and "Done" closes it (D13). The window shows what it showed: the new Spaces are in the list of Spaces.
- **Refused,** the page says why in words (`error.portable.malformed` and the like), and "Choose File…" is there again.
- **Closed** at any time before "Import", the page tells the core it is done with the file.
- **No test puts the system's picker on the screen.** In fake mode the button takes the file from a knob of fake mode's instead, `WEBTIGER_FAKE_IMPORT`: the file's own text.

## 4. The contract

**1.74, as built** (within v1 it only adds):

- **`ReadImport { part, last }`:** some of a file, in order; and that this is the end of it. Answered `Ack` until the last, and then **`ImportRead`**: the app the file says it came from, when that is a plain word (`arc`); the names the Spaces would have; how many Groups, Sites that are no Favourites, Favourites and tabs they would have between them; and what would be left out, each a code and a count. What the file itself says was left out when it was written is passed on with `file.` before its code, when the code is a plain word. The first part after a last one begins another file.
- **`ApplyImport {}`** → **`ImportApplied { space_ids }`:** the Spaces are made, and are in the list every window has. The file is forgotten.
- **`ForgetImport {}`** → `Ack`: the file that was read, or is being gathered, is dropped.
- A part is redacted in logs, and so are the Spaces' names: they are a person's.

## 5. In what order

1. **The core:** the store writes a file's Spaces together; the rule of §3; the three requests. Tested with the scripted shell: nothing a shell draws.
2. **The Mac, the iPad and the iPhone:** the command ("Import…"), the picker, the page.
3. **Android:** the same.
4. **The gate.**

### 5.1 Step 1, as built

**The rule** (`wt-app`, `import.rs`). What a file says is handed to the app as plain rows (`ImportFile`), with nothing of it tidied or checked: every rule of §3 is the app's, applied to each Space in turn, and what would be left out is counted as it goes. The plan is made when the file is read, to say what it holds; and again when the Spaces are made, against the Spaces there are by then.

**The reader is given to the app** (`wt-ffi`, `import.rs`), as the blocker's readings are given to Guard: the portable file's JSON is read in the crate that makes the core's library, and nowhere else in it. The app crate knows nothing of the file's format, and a test stands in for the reader.

**The store** (`wt-store`, `import.rs`) makes a file's Spaces in one writing: each Space with its login set (its own, new; or that of an earlier Space of the file), its Groups and its row, as a session keeps them. One that cannot be written leaves none.

**The model** (`wt-app`, `model.rs`). A Space made of a file is after the others, and its row is what the session has of it, as the store does: it is made into tabs when a window first shows it, as a Space's row is at a start. Where no session is kept (fake mode), the row waits for the first window that shows the Space.

**A colour** (`wt-core`, `space.rs`): the nearest of the nine by hue; one with next to no hue, or all but black or white, is grey.

## 6. Decisions

**All of these are recommendations.** The first column is the recommendation.

| # | Recommendation | Why | Other ways |
|---|---|---|---|
| D1 | The app reads the portable file, and nothing else | One reader to keep safe; every importer writes the same file, and it can be looked at, kept and moved between machines | The app reads Arc's folder itself: one step fewer for a person, and a second reader of other people's files inside the app |
| D2 | A read says counts and names; a second request makes the Spaces | Nothing is made before a person has seen what would be | One request that makes them, and an undo: which needs Spaces to be removable |
| D3 | An imported Space opens on an empty tab | Opening a Space of two hundred Sites should load none of them until one is chosen | Its first Favourite in front, loaded when the Space is shown |
| D4 | A Space's colour is the nearest of WebTiger's nine by hue | "My blue Space" is still the blue one | Colours given in order, as to any new Space: simpler, and nobody's Spaces look as they did |
| D5 | Imported Groups are shut | A row of thirty Groups is read as thirty names; one press opens one | Open, as they may have been: the file does not say |
| D6 | A Group inside a Group becomes a Group after it, with its own name | Nothing is lost, and the order is kept | Its Sites join the outer Group. Or the name carries both ("Work / Clients"), which is long in a chip |
| D7 | At most five thousand rows a Space | It is the row the plan's budget is measured at | No limit: a file is then trusted to be of a size a row can be |
| D8 | Imported Spaces never share logins with a Space there was | A file must not be a way into what a person is signed in to | Offer to put a file's Spaces in the logins of one there is |
| D9 | The file's Spaces are made together or not at all | Half an import is harder to mend than none | Each Space by itself, and a report of which failed |
| D10 | The command is "Import…", in the command bar and the Mac's File menu | It is where a file is opened on a Mac, and the command bar is where every command is | A button in the list of Spaces, beside "New Space…"; or only at the first run (000 §6.3), which is not built |
| D11 | The file is chosen with the system's own picker | It is how a person gives an app a file, and the app then has that file and no other | A folder the app watches; or the file dropped on the window |
| D12 | Counts are lines of a name and a number; what was left out is in words, one line each | No sentence has to be right for one and for many, in every language | Sentences ("212 Sites in 31 Groups"): nicer to read, and a plural rule for each language |
| D13 | After "Import" the page says how many Spaces were added, and the window stays where it was | A person who has just added four Spaces chooses which to look at | The window shows the first of them |

## 7. Tests

With each step.

**The core** (`wt-app`, `tests/import.rs`, 9, with the scripted shell standing where the reader stands). A file is read in parts and says where it came from, the names its Spaces would have and the counts, with what would be left out in the core's order and then the file's own notes; nothing is made by it, and nothing asked of the shell. Told to, the core makes the Spaces after the one there was, which is as it was: each with its name, the colour nearest its own (and with none, the first no Space has), its icon where that is one a Space can have, and logins of its own; nothing is loaded, and the window shows what it showed. Shown, a Space opens on an empty tab with its Favourite, its Site and its tab asleep and its Groups shut, the Sites of shut Groups counted; a Group opened shows its Sites in the file's order, and the Group that was inside it is after it with its own; a Site chosen loads at the address the file gave. What is not of the web is left out (a script, a file, another app's address, none, words, one a byte too long, `about:` and `data:`) and one as long as may be is kept; names are tidied; a Site with no title is named by its host. Past what a row may have: twelve Favourites and the rest kept as Sites; sixty-four Groups, the Sites of those past them kept in none (one that was inside the sixty-fourth among them, and not in the Group it was inside); a nameless Group's Site in the Group it was in; five thousand rows, the tabs being the last. Spaces past the room there is are left out, a Space made meanwhile leaves room for fewer, with no room the core refuses and drops the file, and a file with no Space is made into nothing without a refusal. Spaces that share a login set in the file share one here, none with a Space there was; colours are given in order to those with none, the Spaces there were among them; an emoji that is none of a Space's is not kept, and a nameless Space is not "named as one there is". What a file says of itself is passed on only as plain words of no more than a length. A file that is none is refused by the reader's code and dropped; so is one that grows past 32 MiB, as it goes over; a file that was read goes when another is begun or the shell says it is done with; a core with no reader reads none. Over a store on disk: the Spaces are there after a quit, the one that was shown as it was and the one that never was with its row, each tab with when it was last used.

**The store** (`wt-store`, 2): a file's Spaces are made after the ones there are, each with its Groups and its row, sharing logins as told; one that cannot be written whole leaves nothing. **A colour** (`wt-core`, 1): each part of the wheel, its edges, grey, every colour it gives being one a Space can have, and what is no colour. **Through the C functions** (`wt-ffi`, 1): a portable file as an importer writes it, handed over in two parts, read by the core's own reader and made into a Space; and bytes that are no text, text that is no such file, and a file from a later WebTiger, each refused by its code.

**Broken on purpose** (2026-11-30): 105 changes to the core's part, each of which fails a test. An address, a title and a name (10); the tree: what is refused, a Group inside a Group, one with no name, one too many, Groups shut, Favourites in a Group (11); a Space's row: its Favourites and those past twelve, its order, a tab's time, its length, what is counted of it, the empty tab in front, its icon, name and colour (23); the plan: the room there is, a name there is, what is not read yet (7); a file's own words (7); reading: a second file, the most that is gathered, parts, a refused file's bytes, what is said (10); making: the file forgotten, no room, the colours and the logins given (6); the model where no session is kept and where one is (5); the store's writing (4); the colour by its hue, each part of the wheel and grey (13); the reader of the portable file, and that the core has it (9). Two were missed at first and each has a test now: a Site with no title was not named by its host (the tests looked at what is drawn, which falls back to the host by itself), and a second window that showed an imported Space was handed its row again. One line was taken out before the run for changing nothing a test could see: telling the session's writer that the store had the rows already, which saved one writing of a row the first time its Space is shown.

## 8. What is not verified

- **A file from a real Arc folder:** 002 has never been run against one (002 §8), so neither has this. The file read through the C functions is one this repository's importer types wrote.
- **Any shell:** none asks for an import. Nothing has put a file in front of the core but a test.
- **A large file:** five thousand rows in one Space are made in a test; how long thirty-two Spaces of five thousand take to read and to write is not measured.
- **The store refusing part way:** the writing is one transaction, and is tested with a file that is refused by its own contents; a disk that fills is not.
- **Two imports of one file:** the second makes its Spaces again, and says how many have a name there is. Nothing notices that it is the same file.

## 9. Done checklist

- [ ] The owner's word on §6.
- [x] The core (step 1): contract 1.74.
- [ ] The Mac, the iPad and the iPhone (step 2).
- [ ] Android (step 3).
- [ ] The gate, over the whole.
- [x] The gate over the core: every stage of `Tools/test.sh all` green, and `android-device`, on 2026-11-30: `lint`, `core` (1062, and the strings tool's 24), `unit` (572 on the Mac), `build`, the Mac's UI suite (84), `ios` (549 on the iPhone simulator), the iPhone's UI suite (73), `android` (651 and 43 on the JVM) and `android-device` (268 on the emulator). The device suite was run three times: the first ended part of the way through when the suite's own site was closed while a slow page waited, which nothing of this change touches ([003](003-android-shell.md) §8.1); with the site put right it passed, and passed again with the test that holds that.
