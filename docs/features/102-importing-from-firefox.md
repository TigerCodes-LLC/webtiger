# 102 — Importing from Firefox: its bookmarks (W7)

| | |
|---|---|
| **Status** | **Designed; not built.** |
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

To be listed as the steps are built. The plan:

- **The core,** against made-up folders written by the test, never a real one: a `places.sqlite` made with Firefox's own tables (from its source, `nsPlacesTables.h`), with its roots by their identifiers, in write-ahead mode with rows not yet folded in, so that a copy without the write-ahead file would miss them; the toolbar, folders within folders and the three Groups, in order, each only where it has any; tags, separators, keywords, `place:` and other addresses that are not the web's; profiles in their order, named, relative and absolute; a relative path out of the folder; no `profiles.ini`, and a profile's own folder given; a file that is not SQLite, one without Firefox's tables, one too large; depth at its edge and beyond; times; and Firefox's folder byte for byte as it was, with no file added to it.
- **The command line,** run as a person runs it, with a home of the test's own: the file written, the counts said and never an address or a name, Firefox's folder as it was; the default folder on a Mac under that home, and the words where there is none.
- **The import page's words:** "From Firefox" for a file from Firefox, on Apple's systems and Android.

## 8. What is not verified

- **Never run against a real Firefox folder.** Every folder it reads is one a test wrote. Its shapes follow Firefox's source, read on 2026-12-06 (`toolkit/components/places/nsPlacesTables.h`, `Bookmarks.sys.mjs`, `Database.cpp`; `toolkit/profile/nsToolkitProfileService.cpp`; `toolkit/xre/nsXREDirProvider.cpp`), and no file Firefox wrote: a person's bookmarks are not this machine's tests' to read.
- **A copy taken while Firefox writes** may be of a moment between two of its writes. SQLite checks what it reads; a copy it cannot read is said, and reading again, or with Firefox quit, is the way.
- **Firefox's folder on each system** (a Mac's `~/Library/Application Support/Firefox`; Windows' `%APPDATA%\Mozilla\Firefox`; on Linux `~/.config/mozilla/firefox`, or `~/.mozilla/firefox` where that is there) is from Firefox's source. Only the Mac's is run, under a test's own home.

## 9. Done checklist

- [ ] The owner's word on §6.
- [ ] The core and the command line (step 1).
- [ ] The import page's words (step 2).
- [ ] The gate.
- [ ] 000's W7 paragraph and 001, as each step is built.
