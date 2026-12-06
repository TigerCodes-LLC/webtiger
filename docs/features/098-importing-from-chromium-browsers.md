# 098 — Importing from Chrome, Edge and Brave: their bookmarks (W7)

| | |
|---|---|
| **Status** | **Built: the core and the command line, and the import page's words.** `webtiger import chrome`, `edge` and `brave` write a portable file of each profile's bookmarks, and the import page says where it came from. Never run against a real browser's folder (§8). |
| **Phase** | W7 of [000](000-master-plan.md) §9: "the importers for Chrome, Safari, Firefox and Edge". 002 §4 left what a Chromium profile keeps beyond Arc's own files to "the general Chromium importer's job in W7" |
| **Builds on** | [002](002-arc-import.md): an importer that reads another browser's own files and writes WebTiger's portable file, with its rules (counts and never an address said; nothing of the other browser's folder written; no server asked). [085](085-an-imported-file-becomes-spaces.md): the portable file made Spaces, Groups and Sites |
| **Last updated** | 2026-12-06 |

## 1. User story

I have used Chrome for years, and my bookmarks are where I keep what matters. I run one command, and it tells me it found 2 profiles with 340 bookmarks in 28 folders, and writes a file. Chrome's folder is untouched. In WebTiger I choose that file: each profile is a Space, its bookmarks bar its Sites, its folders their Groups.

## 2. What is in it, and what is not

**In:**

- **A command,** as 002's: `webtiger import chrome`, `webtiger import edge`, `webtiger import brave`. Each reads the browser's profiles from its own folder (or one given with `--from`), and writes a portable file (002 §6) that the import page (085) reads.
- **Each profile's bookmarks:** the bookmarks bar, the other bookmarks and the mobile bookmarks, with their folders and their order; and those the profile keeps in the browser's account apart from its own (Chrome keeps them so for a person signed in who does not sync), after its own (D7).
- **The import page says where the file came from** (085 says "From Arc"): "From Chrome", "From Edge", "From Brave", on every shell that has the page.

**Not in, each with why:**

- **Passwords and cookies:** a Chromium browser keeps them encrypted, with a key the system keeps for the person (on a Mac, in the keychain). An importer that asks a Mac's keychain for it puts a dialog of the system's in front of the person, for the most sensitive things a browser has. Not without the owner's word.
- **Bookmarks the browser keeps encrypted:** newer Chromium can keep a profile's bookmarks encrypted, with the same key. They are not read, for the same reason, and the summary says so (D8). Where the browser keeps a plain copy as well, the plain copy is read, and the summary says when it is older than the encrypted file.
- **History:** a person's history is what they visited; moving it from one browser to another is a decision of its own (what of it, how far back, under which Space's logins).
- **The open tabs:** kept in Chromium's session files, a binary format that changes between versions. Later, with a reader of their own.
- **Extensions and their data:** WebTiger's plugins are W8.
- **Safari and Firefox:** each keeps its bookmarks another way (a property list; a database). Each is a reader of its own, after this one. A file of bookmarks either exports is designed to be read by the import page itself: [099](099-a-file-of-bookmarks.md).

## 3. What is read

| File | Becomes |
|---|---|
| `Local State` (the browser's, beside its profiles) | Which folders are profiles, in the order the browser lists them (`profile.profiles_order`, then the rest of `profile.info_cache`, by their folders' names); and each profile's name |
| A profile's `Bookmarks` | The profile's Space: the bookmarks bar its Sites, in order, each folder a Group (a folder within a folder as 085 imports a Group within a Group); the other bookmarks a Group, and the mobile bookmarks a Group, each only where it has any |
| A profile's `AccountBookmarks` | The same, after the profile's own in each part: the bar's after the bar's, the other bookmarks in the same Group, the mobile ones in the same Group |
| A profile's `EncryptedBookmarks2`, `EncryptedAccountBookmarks2` (and their older names) | Not read. Said where there is no plain copy beside it, and where the plain copy is older |
| A profile's `Preferences` | The profile's name, where `Local State` gives none |

**The rules it reads by,** as 002's: the JSON is walked as a tree of values, so a key it does not know is skipped; a bookmark's address is kept only if it is `http` or `https`, and anything else (the browser's own pages, local files, scripts) is counted; a row that is neither a bookmark nor a folder is counted; a time is microseconds since 1 January 1601, written as a string, made milliseconds since 1970; depth stops at 32; a file over 64 MiB is refused; a profile listed under a name that is not a folder of the browser's own (`..`, a path) is not read. Chromium writes its bookmarks files atomically (`ImportantFileWriter`), so a file read while the browser runs is the one it last wrote.

**Names.** A profile's Space and its logins are named as the browser shows the profile, as near as its list says: the name of the account it is signed in to where the profile keeps the name it was first given, else its own name (or the label its organisation gave it); else the name in its preferences; else its folder's name. The Groups of the other and the mobile bookmarks are named as the browser named those folders in its file, in the language it last wrote it in: the core makes no word of its own.

**Which profiles.** Each profile with a bookmark of the web is a Space with its own logins (D1): a Chromium profile's cookies are its own, as a Space's are, though nothing of them comes (§2). A profile with none is no Space, and the summary counts it (D9). Where the folder has no list of profiles (a copy without its `Local State`), its first profile's folder, `Default`, is read; where the folder given is itself a profile's, that profile alone.

## 4. The portable file

Version 1 (002 §6), unchanged: each profile one Space and one login set; its Sites the bookmarks bar's tree, then the Groups of the others; no Favourites, tabs, link rules, tweaks or archive. `source.app` names the browser. What was left out is in its notes, as codes (`chromium.address_not_web`, `chromium.bookmarks_encrypted`, …), which the command line says in words.

## 5. In what order

1. **The core and the command line:** the reader of a browser's folder, against made-up folders (never a real one); `webtiger import chrome | edge | brave`, with its folder and the counts.
2. **The import page's words** for the three, on Apple's systems and Android.
3. **The gate.**

## 6. Decisions

**All of these are recommendations.** The first column is the recommendation.

| # | Recommendation | Why | Other ways |
|---|---|---|---|
| D1 | Each profile a Space with its own logins | A profile's cookies are its own, as a Space's are | One Space for every profile; a Space for each top folder of the bookmarks bar |
| D2 | The bookmarks bar the Space's Sites, its folders Groups | What was always in sight is kept in sight | The bookmarks bar the Favourites (only twelve fit, 042) |
| D3 | The other and the mobile bookmarks a Group each | Kept, and out of the way, shut (085 D5) | The Archive; left out |
| D4 | Bookmarks only: no passwords, cookies, history or open tabs | The first three are what a person most keeps private, and two need the key the system keeps; the tabs need a reader of their own | All of a profile |
| D5 | One reader for Chrome, Edge and Brave | They keep their bookmarks the same way, each in its own folder | A reader for each |
| D6 | The command line first, as 002 did; a page in the app later | The command can be run now, and its file read by the page there is (085) | The page first |
| D7 | A profile's bookmarks kept in the account after its own, in each part | Both are the profile's, and the browser shows both; nothing is lost, and one order is as good as another where it is not known which the browser shows first | A Group of their own; left out |
| D8 | Bookmarks the browser keeps encrypted are not read, and said | Their key is the passwords' key: on a Mac, asking the keychain for it puts a dialog of the system's in front of the person | Ask the keychain for the key |
| D9 | A profile with no bookmarks is no Space, and counted | An empty Space is one more to remove; the summary says why it is not there | A Space for every profile |

## 7. Tests

- **The core** (`Core/crates/wt-import/src/chromium.rs`, ten, against made-up folders written by the test, never a real one): a profile's bookmarks bar, folders within folders, the other and the mobile bookmarks, in order, made a Space, and the mobile ones no Group where there are none; several profiles in the order the browser's list has them, then the rest by their folders' names, each its own logins, named as the browser shows them (its own name, an account's where it keeps the name it was first given, an account's whole name where it gives no first name, an organisation's label, a profile signed in to nothing as the browser writes one, and its folder's name), and a profile in no list not read; with no list, the first profile, named by its preferences, and a profile's own folder given, named by its preferences, else by its folder; the account's bookmarks after the profile's own in each part, each Group named by the first file with bookmarks in it, in that file's language; bookmarks kept encrypted alone refused, and said beside a profile that can be read, a plain copy read, and said where it is older and not where it is newer; an address that is not the web's (the browser's own pages, a script, a local file) and a row not known left out and counted, and an address made as the address field makes it; a file that is not JSON, one with no roots, one too large, a list that is not JSON, each said and survived; a folder one level short of too deep read whole, and one too deep cut and said; no folder, a folder with no profile, and no bookmarks; times made milliseconds since 1970, and what is no time none; a profile listed as a path out of the browser's folder, as the folder above it or the folder itself, or twice, read once and only inside, with nothing said; the portable file written read back by 085's reader.
- **The command line** (`Core/crates/wt-cli/tests/import_chromium.rs`, six, run as a person runs it, with a home of the test's own): the file written, as `Fixtures/import/chromium/full.expected.json` has it, the counts said and never an address or a name, and the browser's folder as it was; each browser's default folder on a Mac, under that home, and the words where there is none; the file its owner's alone; an existing file kept unless forced; no bookmarks, and bookmarks kept encrypted, refused with words and a code, and nothing written; what was left out said in words, and one profile said as one.
- **The import page's words** (Apple's package, `Packages/Tests/WTUITests/ImportModelTests.swift`, on the Mac and on the iPhone simulator; Android's `ImportModelTest.kt`, on the JVM; in tests that were there): "From Chrome", "From Edge" and "From Brave" for a file from each; none for an app it has no words for.

**Changed on purpose:** forty-nine changes to the importer and the command line, against the core's and the command line's tests: all caught. Which profiles are read (a path out of the folder, the folder above, the folder itself by a dot or by nothing, one listed twice, a folder that is not there, the browser's order not heeded, none without a list, a profile's own folder not read); a profile's bookmarks (encrypted alone neither marked nor said, every missing file taken for encrypted, a plain copy that is newer said to be older, the account's first, each file renaming a Group or an empty part naming it, the mobile bookmarks not read, an empty Group kept, the bar not read, a file too large said unreadable, roots of any kind); rows (the depth not growing, or stopping a level later, any address kept, a row not known not counted, no time kept, the epoch a microsecond off, no time too late, microseconds kept); names (the browser's flag for a name first given read backwards, an account's name always taken, an organisation's label taken second, no account's whole name, the preferences naming nothing); Spaces (a profile with no bookmarks a Space, or not counted, every profile the same logins, encrypted alone refused as no bookmarks, Edge's file named Chrome's, the Mac's folders for Edge and Brave); and the command line (the file named otherwise, an existing file not kept, Edge called Chrome, the words for bookmarks kept encrypted saying nothing, folders and bookmarks swapped, one profile said as many, a profile with none said as its code, what is not read not said). Before they ran, four checks were added where a change would have gone unseen: a profile signed in with a name of its own, and one whose account gives no first name; the depth at its edge; a profile listed as the folder above or the folder itself, with bookmarks there; and one profile said as one.

## 8. What is not verified

- **Never run against a real browser's folder.** Every folder it has read is one a test wrote, or the fixture written by hand (`Fixtures/import/chromium/full`). Their shapes follow Chromium's source, read on 2026-12-05, and no file a browser wrote: a person's bookmarks are not this machine's tests' to read.
- **Edge and Brave** are taken to keep their bookmarks and their list of profiles as Chrome does, from the source they share; neither's own files were seen.
- **Which the browser shows first,** a profile's own bookmarks or those it keeps in the account, is not known; the account's come after (D7).
- **Bookmarks kept encrypted:** no encrypted file was seen. That one is there, by the names in Chromium's source, and when it was written, are all that is looked at.
- **A profile's name,** where it has a name of its own and an account as well, is its own here; the browser may show both. An organisation's label (`enterprise_label` in the list) is taken before the profile's own name, and was not seen in a real file.
- **Windows:** the default folder there (under `%LOCALAPPDATA%`, `User Data` of `Google\Chrome`, `Microsoft\Edge` and `BraveSoftware\Brave-Browser`) is type-checked for Windows on a Mac, and has never run there. `--from` names a folder on any system.

## 9. Done checklist

- [ ] The owner's word on §6.
- [x] The core and the command line (step 1).
- [x] The import page's words (step 2).
- [x] The gate: every stage of `Tools/test.sh all` green, and `android-device`, on 2026-12-05 and 2026-12-06: `lint`, `core` (1188, and the strings tool's 24), `unit` (641 on the Mac), `build`, the Mac's UI suite (100), `ios` (617 on the iPhone simulator), the iPhone's UI suite (83), `android` (754 and 43 on the JVM) and `android-device` (273 on the emulator).
