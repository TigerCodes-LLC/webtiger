# 102 — Importing from Firefox: its bookmarks (W7)

| | |
|---|---|
| **Status** | **Built, on the recommendations of §6:** `webtiger import firefox` writes a portable file of every profile's bookmarks (step 1), and the import page, on Apple's systems and Android, says that such a file is "From Firefox" (step 2). |
| **Phase** | W7 of [000](000-master-plan.md) §9: "the importers for Chrome, Safari, Firefox and Edge". [098](098-importing-from-chromium-browsers.md) §2 left Safari and Firefox each to "a reader of its own, after this one" |
| **Builds on** | [098](098-importing-from-chromium-browsers.md): a reader of another browser's own folder that writes WebTiger's portable file, with its rules (counts and never an address said; nothing of the other browser's folder written; no server asked). [085](085-an-imported-file-becomes-spaces.md): the portable file made Spaces, Groups and Sites. [099](099-a-file-of-bookmarks.md): a file of bookmarks Firefox exports is read by the import page already; this reads Firefox's own folder, every profile at once, with no export first |
| **Last updated** | 2026-12-07 |

## 1. User story

I have used Firefox for years. I run one command, and it tells me it found 2 profiles with 420 bookmarks in 31 folders, and writes a file. Firefox's folder is untouched, though Firefox was running. In WebTiger I choose that file: each profile is a Space, its bookmarks toolbar its Sites, its folders their Groups, and the bookmarks menu, the other bookmarks and the mobile bookmarks a Group each.

## 2. What is in it, and what is not

**In:**

- **A command,** as 098's: `webtiger import firefox`. It reads Firefox's profiles from Firefox's own folder (or one given with `--from`), and writes a portable file (002 §6) that the import page (085) reads.
- **Each profile's bookmarks:** the bookmarks toolbar, the bookmarks menu, the other bookmarks and the mobile bookmarks, with their folders and their order.
- **The import page says where the file came from:** "From Firefox", on every shell that has the page.

**Not in, each with why:**

- **Passwords:** Firefox keeps them encrypted with a key of the profile's own, which a primary password may guard. Not without the owner's word, as 098's.
- **Cookies and history:** what a person most keeps private; moving them is a decision of its own (098 §2).
- **The open tabs:** kept in a compressed file of Firefox's own (`sessionstore.jsonlz4`). Later, with a reader of their own.
- **Tags and keywords:** a tag is a second way to the same bookmarks, and a keyword a shortcut typed in Firefox's address bar; WebTiger has neither. Each bookmark comes once, where it is in the tree; a keyword it had is counted.
- **Separators:** a line between rows holds nothing to keep. Counted, so that a person missing them is told why.
- **Extensions and their data:** WebTiger's plugins are W8.
- **Safari:** a reader of its own, after this one; its exported file is the import page's already (099).

## 3. What is read

| File | Becomes |
|---|---|
| `profiles.ini` (in Firefox's folder) | Which folders are profiles, in the order the file numbers them (`[Profile0]`, `[Profile1]`, …), and each profile's name (`Name=`). A profile's `Path=` is inside Firefox's folder where `IsRelative=1`, and wherever it says where `IsRelative=0` |
| A profile's `places.sqlite`, with `places.sqlite-wal` where it is there | Copied, the two, into a folder of the importer's own that only the person can read, and the copy opened and read: the tree of bookmarks from `moz_bookmarks`, their addresses from `moz_places`. The copy is removed when it has been read, whatever happens |

**Why a copy.** Firefox keeps `places.sqlite` in SQLite's write-ahead mode: what it changed lately may still be in `places.sqlite-wal`, beside the file, until it is folded in. A copy of the file alone could miss it. Opening Firefox's own file, even only to read, has SQLite write beside it (the `-shm` file in which readers say what they are reading), and nothing of Firefox's folder is written (098's rule). So the two files are copied, and the copy is opened where SQLite may write.

**The tree.** The roots are found by the identifiers Firefox gives them (`toolbar_____`, `menu________`, `unfiled_____`, `mobile______`), not by their titles; the tags' root (`tags________`) is not read. Rows are taken in the order of their `position` under their `parent`. A row of type 1 is a bookmark: its title is the row's own, and its address its place's `url`; type 2 is a folder, made a Group; type 3 is a separator, counted. Anything else is counted.

**The rules it reads by,** as 098's: a bookmark's address is kept only if it is `http` or `https`, and anything else (Firefox's own `place:` queries, its `about:` pages, local files, scripts) is counted; an address is made as the address field makes it; a time is microseconds since 1970 (Firefox's `dateAdded`), made milliseconds; depth stops at 32; a `places.sqlite` over 1 GiB is refused (it holds the history as well as the bookmarks, and is far smaller than that in use); a profile listed as a relative path out of Firefox's folder is not read.

**Names.** A profile's Space and its logins are named as `profiles.ini` names the profile, else by its folder's name. The Groups of the bookmarks menu, the other bookmarks and the mobile bookmarks have no names in Firefox's file: Firefox stores `menu`, `unfiled` and `mobile`, and puts words on them only as it shows them. The core makes no word of its own (D3): the importer is given the three names by whoever runs it. The command line gives its own words, in English, as it says everything else.

**Which profiles.** Each profile with a bookmark of the web is a Space with its own logins (098 D1): a Firefox profile's cookies are its own, as a Space's are, though nothing of them comes. A profile with none is no Space, and the summary counts it. Where the folder has no `profiles.ini`, and is itself a profile's (it has a `places.sqlite`), that profile alone is read.

**Where it looks.** Unless `--from` names a folder, the command reads Firefox's where Firefox keeps it: on a Mac `~/Library/Application Support/Firefox`, on Windows `%APPDATA%\Mozilla\Firefox`. Elsewhere it looks nowhere by itself, as 098's does not, and `--from` names the folder.

## 4. The portable file

Version 1 (002 §6), unchanged: each profile one Space and one login set; its Sites the bookmarks toolbar's tree, then the Groups of the others; no Favourites, tabs, link rules, tweaks or archive. `source.app` is `firefox`. What was left out is in its notes, as codes (`firefox.address_not_web`, `firefox.separator`, `firefox.keyword`, `firefox.places_unreadable`, …), which the command line says in words.

## 5. In what order

1. **The core and the command line:** the reader of Firefox's folder, against made-up folders (never a real one); `webtiger import firefox`, with its folder and the counts.
2. **The import page's words**, "From Firefox", on Apple's systems and Android.
3. **The gate.**

## 6. Decisions

**All of these are recommendations.** The first column is the recommendation.

| # | Recommendation | Why | Other ways |
|---|---|---|---|
| D1 | Each profile a Space with its own logins; the bookmarks toolbar its Sites, its folders Groups; the bookmarks menu, the other bookmarks and the mobile bookmarks a Group each | As 098 D1 to D3: what was always in sight is kept in sight, and the rest is kept, out of the way | The bookmarks menu as the Sites (Firefox's oldest place for bookmarks); one Space for every profile |
| D2 | `places.sqlite` and its write-ahead file copied, and the copy read | What Firefox changed lately is read; nothing of Firefox's folder is written, though SQLite writes beside any file it opens | Open Firefox's file read-only (SQLite writes its `-shm` beside it); the file alone, ignoring the write-ahead file (misses what changed lately); ask that Firefox be quit first |
| D3 | The three Groups Firefox does not name are named by whoever runs the importer: the command line in its words, in English | The core makes no word of its own; the command line already speaks English, and its file stands alone | A role in the portable file that the import page names in the person's language as it imports (a change to the contract, and words passed to the core); Firefox's own `menu`, `unfiled`, `mobile` |
| D4 | Bookmarks only: no passwords, cookies, history or open tabs; tags and keywords not, and keywords and separators counted | As 098 D4; WebTiger has no tags or keywords | All of a profile |
| D5 | Profiles in the order `profiles.ini` numbers them | It is the file's own order, and the same on every system | The default profile first; by name |
| D6 | The command line first, as 098 did | The command can be run now, and its file read by the page there is | The page first |

## 7. Tests

- **The core** (`wt-import/src/firefox.rs`, 17, against Firefox folders the tests write, never a real one): a `places.sqlite` with Firefox's own tables (from its source, `nsPlacesTables.h`) and its roots by their identifiers. A profile's bookmarks are a Space: its toolbar its Sites, with folders within folders, and the bookmarks menu, the other bookmarks and the mobile bookmarks a Group each, by the names the importer is given; rows in Firefox's order, not the order they were written. `place:` queries, scripts, local files and Firefox's own pages, separators, keywords and rows of a kind it does not know are counted, and a root with nothing kept is no Group; the tags are not read. A database in write-ahead mode, its writer still open, with a row in the file beside it alone: the row is read, the database alone has it not, and Firefox's folder is byte for byte as it was, with nothing added. Profiles in the order the list numbers them, among the other sections Firefox writes, to the first not there, at relative and absolute paths; a relative path out of the folder, or one rooted, not read; no list, and a profile's own folder given; a profile with no database, or with no bookmarks, no Space, and counted; a file that is not SQLite, a database without Firefox's tables, and one too large (not opened), said and survived; folders 32 deep and no deeper; times; a profile named by its folder where the list names it not, and one with no path counted; the list read as Firefox writes it (a byte-order mark, comments, a carriage return at each line's end), and what follows a section's name written wrongly given to no profile; the copy in a folder of its own, which only the person can read, and gone with it.
- **The command line** (`wt-cli/tests/import_firefox.rs`, 3, run as a person runs it, with a home and a folder for copies of the test's own): the file written from two profiles, the Groups Firefox does not name named in its words; the counts said, and what was left out, and never an address, a title or a profile's name; Firefox's folder as it was, and the copies gone; with no folder named, on a Mac, Firefox's under that home, and the words and the code where there is none; a folder with nothing to read an error, with its code, and no file written.
- **The import page's words** (step 2): "From Firefox" for a file whose `source.app` is `firefox`, in the model's test on Apple's systems (`ImportModelTests`, on the Mac and the iPhone simulator) and on Android's JVM (`ImportModelTest`), beside the words for Arc, Chrome, Edge, Brave and a file of bookmarks. The words are one line of `Localization/strings.json` (040).

**Broken a part at a time,** forty-nine changes to the reader and the command, each against these tests: forty-eight caught at the first run. The list of profiles (a gap read past; a profile that does not say whether its path is relative read all the same; a relative path taken as it is, and an absolute one as relative; a path out of the folder followed, or a rooted one taken as relative; a path of nothing taken as the folder itself; a profile the list names not named nothing, and one with no path ending the list; with no list, no profile read); reading the list (a key written twice taking its last value; comments read; the byte-order mark kept; a section's name written wrongly keeping the section before it; keys, or values, not trimmed); a profile's database (one too large said to be unreadable; the write-ahead file not weighed, or not copied; the copy left behind, or open to all; Firefox's own file opened; rows in the order they were written; the place's title taken for the bookmark's); the tree (the menu given the other bookmarks' name; the mobile bookmarks not read; the tags read; a root with nothing kept made a Group; folders read a level deeper; a keyword, a separator and a row of a kind it does not know not counted; an address not of the web kept; folders flattened); times (microseconds kept as milliseconds; a time before 1970 kept); the file (the logins' keys counted from nought; a profile with nothing made a Space; no notes; the source another word); where it looks (a folder of another name; a folder that is not there taken); and the command (Firefox read as Chrome; the menu in other words; the file named for another; a file there replaced; what is not read said as for Chromium; a separator said by its code; a missing folder said otherwise). The one that survived read past a gap in the list: the test's list held only its profiles, and the reader asks for no more numbers than the list has sections, so it stopped at the gap either way. That list now has the sections Firefox writes beside the profiles, `[General]` and one for an installation, and the change is caught.

## 8. What is not verified

- **Never run against a real Firefox folder.** Every folder it reads is one a test wrote. Its shapes follow Firefox's source, read on 2026-12-06 (`toolkit/components/places/nsPlacesTables.h`, `Bookmarks.sys.mjs`, `Database.cpp`; `toolkit/profile/nsToolkitProfileService.cpp`; `toolkit/xre/nsXREDirProvider.cpp`), and no file Firefox wrote: a person's bookmarks are not this machine's tests' to read.
- **A copy taken while Firefox writes** may be of a moment between two of its writes. SQLite checks what it reads; a copy it cannot read is said, and reading again, or with Firefox quit, is the way.
- **Firefox's folder on each system** (a Mac's `~/Library/Application Support/Firefox`; Windows' `%APPDATA%\Mozilla\Firefox`) is from Firefox's source. Only the Mac's is run, under a test's own home. On Linux, where WebTiger has no shell, the command looks nowhere by itself (§3), and Firefox's folder there (`~/.config/mozilla/firefox`, or `~/.mozilla/firefox`) is named with `--from`.

## 9. Done checklist

- [ ] The owner's word on §6.
- [x] The core and the command line (step 1).
- [x] The import page's words (step 2).
- [x] The gate over steps 1 and 2: every stage of `Tools/test.sh all` green, and `android-device`, on 2026-12-07: `lint`, `core` (1265, and the strings tool's 24), `unit` (667 on the Mac), `build`, the Mac's UI suite (108), `ios` (641 on the iPhone simulator), the iPhone's UI suite (86), `android` (769 and 45 on the JVM) and `android-device` (282 on the emulator).
- [x] 000's W7 paragraph and 001, as each step is built.
