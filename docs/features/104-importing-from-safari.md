# 104 — Importing from Safari: its bookmarks and its Reading List (W7)

| | |
|---|---|
| **Status** | **Built, on the recommendations of §6,** which are put to the owner in 000 §11.1 and built on until they say otherwise: `webtiger import safari` writes a portable file of Safari's bookmarks and its Reading List (step 1), and the import page, on Apple's systems and Android, says that such a file is "From Safari" (step 2). Never run against a real Safari file (§8). |
| **Phase** | W7 of [000](000-master-plan.md) §9: "the importers for Chrome, Safari, Firefox and Edge". [102](102-importing-from-firefox.md) §2 left Safari to "a reader of its own, after this one" |
| **Builds on** | [098](098-importing-from-chromium-browsers.md): a reader of another browser's own data that writes WebTiger's portable file, with its rules (counts and never an address said; nothing of the other browser's written; no server asked). [102](102-importing-from-firefox.md): the places a browser keeps no names for, named by whoever runs the importer. [085](085-an-imported-file-becomes-spaces.md): the portable file made Spaces, Groups and Sites. [099](099-a-file-of-bookmarks.md): the file Safari exports is read by the import page already; this reads Safari's own file, with no export first |
| **Last updated** | 2026-12-07 |

## 1. User story

I have used Safari for years. I run one command, and it tells me it found 180 bookmarks in 14 folders, and writes a file. In WebTiger I choose that file: one Space, whose Sites are my favourites bar with its folders, and my Bookmarks Menu, my Reading List and my other folders a Group each.

## 2. What is in it, and what is not

**In:**

- **A command,** as 098's and 102's: `webtiger import safari`. It reads the file Safari keeps its bookmarks in, `Bookmarks.plist`, from Safari's own folder (or the file, or a folder with it in, given with `--from`), and writes a portable file (002 §6) that the import page (085) reads.
- **The bookmarks:** the favourites bar (Safari's "Favorites"), the Bookmarks Menu, each other folder at the top, and the bookmarks at the top that are in no folder, with their folders and their order.
- **The Reading List:** the pages in it, as their addresses and titles.
- **The import page says where the file came from:** "From Safari", on every shell that has the page.

**Not in, each with why:**

- **History, passwords and cookies:** as 098 §2. Safari's passwords are in the system's keychain, not in its folder.
- **Tab Groups and the open tabs:** Safari keeps them in its container (`~/Library/Containers/com.apple.Safari`), and macOS puts a question of its own to the person when another app reads an app's container. Later, if at all.
- **What the Reading List keeps beside a page:** its preview text, and the copy Safari saves for reading offline. The page comes as its address.
- **Icons:** Safari keeps them in a cache of its own. WebTiger fetches a Site's icon itself, as for 098's.
- **Safari's own entries,** which are nobody's bookmarks (`WebBookmarkTypeProxy`, such as History): skipped, and not counted, as Firefox's importer and Chromium's skip them.
- **A Reading List in a file of its own** (`ReadingList.plist`), which Firefox's importer also looks for: which Safari writes one was not found, and it is not read (§8).
- **A file of the other form property lists come in (XML):** Safari writes the binary form, and only that is read (D6).

## 3. What is read

| File | Becomes |
|---|---|
| `Bookmarks.plist` in Safari's folder: a property list in Apple's binary form | Read whole, at most 64 MiB (as Chromium's bookmarks, 098), by a reader of the core's own (D6), and of it only the tree of folders and bookmarks below. Nothing of Safari's folder is written, and no other file of it is opened |

**The file's form.** Apple's binary property list (it starts `bplist00`): objects (dictionaries, arrays, strings, numbers, dates), each found by its number in a table at the file's end. The reader reads an object only when the tree asks for it, and checks every place and count against the file before it uses it; a file that fails a check is refused (`safari.unreadable`), for a file meddled with may say anything. Objects may be shared: Apple's writer writes a string such as `Children` once, for every folder that has it. So a short file could make a long read (one long title shared by a million bookmarks), and the reader reads no more than eight times the file's bytes and a mebibyte more, every byte of an object it reads and every number of one it follows counted; past that the file is refused (`safari.unreadable`). An item is read once: one listed twice, or a folder that holds itself, is counted (`safari.item_repeated`) where it is met again.

**The tree.** The root is a dictionary whose `Children` are the items at the top. An item is a dictionary whose `WebBookmarkType` says what it is: `WebBookmarkTypeList`, a folder, with its `Title` and its `Children`; `WebBookmarkTypeLeaf`, a bookmark, its address in `URLString` and its title in `URIDictionary`'s `title`; `WebBookmarkTypeProxy`, one of Safari's own entries, skipped. The folders at the top are found by the titles Safari stores for them, which are not names: `BookmarksBar` is the favourites bar, `BookmarksMenu` the Bookmarks Menu, `com.apple.ReadingList` the Reading List. A folder at the top that Safari keeps out of sight (`ShouldOmitFromUI` true) is not read, unless it is one of those three, which are read wherever Safari keeps them. Items are taken in the order of their folder's `Children`. This is the shape that Firefox's importer and Chromium's read (their source, read on 2026-12-07).

**The rules it reads by,** as 098's and 102's: a bookmark's address is kept only if it is `http` or `https`, and anything else (scripts, local files, Safari's own pages) is counted; an address is made as the address field makes it; depth stops at 32; a bookmark with no address, a folder whose children are no list, and an item that is not a dictionary are counted; a file over 64 MiB is refused (`safari.too_large`), before it is read. Safari keeps no time at which a bookmark was made (Chromium's importer says so, and neither reads one): none is written.

**Names.** Safari keeps no names for the favourites bar, the Bookmarks Menu or the Reading List, only the titles above; none for the bookmarks at the top that are in no folder; and none for the Space. As 102 D3, the core makes no word of its own: the importer is given the names by whoever runs it. The command line gives its own words, in English: the Space "Safari", and "Bookmarks Menu", "Reading List" and "Other Bookmarks".

**One Space.** Safari has one set of bookmarks: it is one Space, with logins of its own. Its Sites are the favourites bar's tree, folders and all; then, in the file's order, a Group for the Bookmarks Menu, one for the Reading List, and one for each other folder at the top, by its title; then a Group of the bookmarks at the top that are in no folder. A Group with nothing kept is no Group. A file with no bookmark of the web is no Space, and an error (`safari.no_bookmarks`).

**Where it looks.** Unless `--from` names the file, or a folder with `Bookmarks.plist` in it, the command reads Safari's where Safari keeps it, on a Mac: `~/Library/Safari/Bookmarks.plist`, the place Firefox's importer and Chromium's read. It looks at nothing there before it reads the file, since macOS guards the folder: the read says what it found, and where there is no such file, the command says Safari's bookmarks were not found on this machine. Elsewhere it looks nowhere by itself: Safari is a Mac's.

**What macOS allows.** macOS guards Safari's folder: an app may read it where the person gave the app Full Disk Access (System Settings, Privacy & Security), and the command runs in an app of theirs, a terminal. Where the read is refused, the command says so (`safari.not_permitted`), with the two ways: Full Disk Access for the app the command is run in, or Safari's own export (File, Export, Bookmarks…), whose file the import page reads (099).

## 4. The portable file

Version 1 (002 §6), unchanged: one Space and one login set; its Sites the favourites bar's tree, then the Groups; no Favourites, tabs, link rules, tweaks or archive. `source.app` is `safari`. What was left out is in its notes, as codes (`safari.address_not_web`, `safari.item_unknown`, `safari.item_malformed`, `safari.item_repeated`, `safari.too_deep`), which the command line says in words.

## 5. In what order

1. **The core and the command line:** the reader of binary property lists; the reader of Safari's file, against files the tests write (never a real one); `webtiger import safari`, with its file and the counts.
2. **The import page's words**, "From Safari", on Apple's systems and Android.
3. **The gate.**

## 6. Decisions

**All of these are recommendations.** The first column is the recommendation.

| # | Recommendation | Why | Other ways |
|---|---|---|---|
| D1 | One Space with its own logins; the favourites bar its Sites, its folders Groups; the Bookmarks Menu, the Reading List and each other folder at the top a Group each; the bookmarks at the top that are in no folder a Group | As 098 D1 and 102 D1: what was always in sight is kept in sight, and the rest is kept, out of the way. Safari has one set of bookmarks | The Bookmarks Menu as the Sites; the bookmarks in no folder as Sites |
| D2 | The Reading List comes, as a Group | The person put those pages there to come back to; Firefox's importer brings them too | Left out, as a list to read once and not bookmarks; a Space of its own |
| D3 | The places Safari keeps no names for, and the Space, are named by whoever runs the importer: the command line in its words, in English | As 102 D3: the core makes no word of its own | Safari's own `BookmarksBar`, `BookmarksMenu` and `com.apple.ReadingList` |
| D4 | Bookmarks and the Reading List only: no history, passwords, cookies, Tab Groups, open tabs or icons | As 098 D4; Tab Groups and the open tabs are in Safari's container, which macOS guards with a question to the person | All of it |
| D5 | Where macOS refuses Safari's folder, the command says so, and names Full Disk Access and Safari's own export as the two ways | A command line cannot ask for the folder; the export is read by the page already (099) | A picker on the import page for Safari's folder, which macOS takes as the person's leave, as Firefox's importer does |
| D6 | A reader of Apple's binary property lists, written in the core, for what Safari writes | Its form is small, and only read here; the reader reads only what the tree asks for, and checks every place and count; no new dependency | The `plist` crate (a new dependency, which reads the XML form as well); Apple's own reader, in a shell (the command line has none) |

## 7. Tests

- **The reader of property lists** (`wt-import/src/plist.rs`, 10): a file that Apple's own tool, `plutil`, wrote on this Mac (macOS 27.2) from a list in words, checked in (`Fixtures/import/safari/kinds.plist`), read whole: each kind Safari's file uses (dictionaries, arrays, strings in ASCII and in UTF-16, with a character beyond the first 65,536; integers of each width, a negative one, and the largest, which Apple writes in sixteen bytes; a real, a date, true and false, data); a string shared; counts of fifteen and more; a key it has not, and an object that is no string. Files the tests write, as Apple's writer lays them out: a real of four bytes and a uid, which `plutil` does not write from words; three hundred objects, their numbers two bytes wide; a key found in either form of string, and only by its whole length; a dictionary's keys then its values, a key written twice found first. Refused, each by its reason, and never a panic: not a binary property list, or a header and a trailer with nothing between; a trailer that does not fit (each field, a table a byte late or a byte early, numbers that would wrap round, a table in the header); an object's place outside the objects, in the header or at the table; a number past the table's last; a count past the objects, or one that is no integer; a kind it does not read. The work a short file may make: a string shared by two thousand items read whole until a mebibyte and eight times the file are read, then refused, and every read after it refused, however small; every marker read and every number followed counted; a key told from a long one by its length alone, a thousand times over.
- **The reader of Safari's file** (`wt-import/src/safari.rs`, 9, against files the tests write in Safari's shape, never a real one): a file `plutil` wrote from `full.xml` (checked in beside it): one Space, the favourites bar's tree its Sites, the Bookmarks Menu, another folder and the Reading List a Group each in the file's order, the bookmarks in no folder a Group last, and a bookmarklet counted; the file named, or found in its folder, and left as it was. The places at the top found by Safari's titles wherever they are, and named as the importer is told; a Reading List Safari keeps out of sight read all the same. Counted: an address that is not of the web, a bookmark with no address, an item of a kind it does not know, a folder whose items are no list, an item that is no dictionary, a folder 33 deep, an item listed twice and a folder that holds itself (read once, and the walk ends). Skipped and not counted: Safari's own entries, and a folder at the top Safari keeps out of sight; one it says is not kept out of sight is read. A Group at the top with nothing kept is none. Refused, each with its code: the other form of property list, an export's page of links, a file cut short, a top object that is no dictionary, items at the top that are no list; no bookmark of the web, or none at all; a file over 64 MiB, before it is read, and one that never ends (`/dev/zero`), no further than the limit; a file not there, a folder without Safari's file, and a file the system will not let it read. A thousand bookmarks sharing one long title: refused, where a hundred are read.
- **The command line** (`wt-cli/tests/import_safari.rs`, 5 on a Mac, run as a person runs it, with a home of the test's own): the file written, the expected one (`Fixtures/import/safari/full.expected.json`); the counts said and what was left out, and never an address or a title; Safari's file as it was, and nothing written beside it; with no file named, Safari's under that home, and the words and the code where there is none; a file that is not there, or not Safari's (an export's page of links), with words and a code and no file written; a file it may not read, with the words for Full Disk Access and the export; an existing file kept unless `--force`.
- **The import page's words** (step 2): "From Safari" for a file whose `source.app` is `safari`, in the model's test on Apple's systems (`ImportModelTests`, on the Mac and the iPhone simulator) and on Android's JVM (`ImportModelTest`), beside the words for Arc, Chrome, Edge, Brave, Firefox and a file of bookmarks. The words are one line of `Localization/strings.json` (040).

**Broken a part at a time,** ninety-one changes to the two readers and the command, each against these tests. The reader of property lists, forty-one: each check of the header and the trailer, and each field read from another place; where an object starts, and the number of one it names; a count and the integer after it; each kind read another way (an integer's width and its end, a real, a date, a uid, true, a set, UTF-16's byte order, a big-endian number); a key's value taken from the keys, or the last of a key written twice; a string told by its bytes or its length alone; and the work counted (each charge, the budget's two parts, a read refused). Safari's reader, forty-two: the file found and read (its folder, the limit, the codes); the tree (each of Safari's titles and kinds, the bar first, the names given, what is out of sight, an empty Group, depth, an item read once, the notes); where it looks under the home. The command line, eight: its words, its file's name, its Space's name, an existing file kept. Eighty-nine were caught at the first run. One more was caught once a test was made stricter: a read refused but not counted, which left what remained of the budget to the next read; the test of a long read now stops at the first refusal and reads one small thing after it. One cannot be caught by its outcome: a file over the limit read before it is refused, where the size the system gives is not looked at first; the length of what was read refuses the same files, and the check saves the reading of 64 MiB.

**Measured:** the reading limit against a made-up file in Safari's shape, of 4.1 MB, with 10,000 bookmarks in folders three deep and a Reading List of 1,000 pages with their preview text, and the keys Safari keeps beside each item: it read 0.81 times its bytes, a tenth of what it may; the fixture, 1.19 times, against the mebibyte that any file may read.

## 8. What is not verified

- **Never run against a real Safari file.** Every file it reads is one a test wrote, in the shape Firefox's importer and Chromium's read (their source, read on 2026-12-07), and in the binary form Apple's `plutil` writes on this Mac (macOS 27.2). A person's bookmarks are not this machine's tests' to read.
- **Where Safari keeps the file,** on each version of macOS: the place both importers read. Not seen.
- **What macOS does when the command may not read Safari's folder.** Not seen here: no test reads that folder. The words say what to do either way.
- **The Reading List:** its place in the file, a folder titled `com.apple.ReadingList`, is from Firefox's importer; Chromium's does not mention it. Which Safari keeps it in a file of its own (`ReadingList.plist`), as Firefox's importer also looks for, was not found.
- **Safari's profiles:** the file is read as Safari's one set of bookmarks. How Safari's profiles show it was not checked.
- **A file read while Safari writes it** may be cut short. The reader refuses a file whose table does not fit, and reading again is the way.
- **The reading limit** (eight times the file's bytes, and a mebibyte more) was measured on one made-up file of Safari's shape (§7), not on a person's.
- **Elsewhere than on a Mac** the command looks nowhere by itself: its test of that is compiled on other systems only, and was not run on this one.

## 9. Done checklist

- [ ] The owner's word on §6.
- [x] The core and the command line (step 1).
- [x] The import page's words (step 2).
- [x] The gate over both steps: every stage of `Tools/test.sh all` green, and `android-device`, on 2026-12-07: `lint`, `core` (1289, and the strings tool's 30), `unit` (684 on the Mac), `build`, the Mac's UI suite (112), `ios` (658 on the iPhone simulator), the iPhone's UI suite (87), `android` (783 and 45 on the JVM) and `android-device` (288 on the emulator).
- [x] 000's W7 paragraph and 001, as each step is built.
