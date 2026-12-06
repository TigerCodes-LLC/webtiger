# 098 — Importing from Chrome, Edge and Brave: their bookmarks (W7)

| | |
|---|---|
| **Status** | **Designed, not built.** |
| **Phase** | W7 of [000](000-master-plan.md) §9: "the importers for Chrome, Safari, Firefox and Edge". 002 §4 left what a Chromium profile keeps beyond Arc's own files to "the general Chromium importer's job in W7" |
| **Builds on** | [002](002-arc-import.md): an importer that reads another browser's own files and writes WebTiger's portable file, with its rules (counts and never an address said; nothing of the other browser's folder written; no server asked). [085](085-an-imported-file-becomes-spaces.md): the portable file made Spaces, Groups and Sites |
| **Last updated** | 2026-12-05 |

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
- **Safari and Firefox:** each keeps its bookmarks another way (a property list; a database). Each is a reader of its own, after this one.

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

- **The core** (`Core/crates/wt-import/src/chromium.rs`, against made-up folders written by the test): a profile's bookmarks bar, folders within folders, the other and the mobile bookmarks, in order, made a Space; several profiles in the order the browser's list has them, each its own logins, named as the browser shows them; with no list, the first profile, named by its preferences, and a profile's own folder given; the account's bookmarks after the profile's own; bookmarks kept encrypted not read and said, a plain copy read and said where it is older; an address that is not the web's and a row not known left out and counted; a file that is not JSON, one with no roots, one too large, one too deep, a list that is not JSON, each said and survived; no folder, and no bookmarks; times made milliseconds since 1970; a profile listed outside the browser's folder, or twice; the portable file written read back by 085's reader.
- **The command line** (`Core/crates/wt-cli/tests/import_chromium.rs`, run as a person runs it, with a home of the test's own): the file written, the counts said and never an address or a name, the browser's folder as it was; each browser's default folder on a Mac, under that home, and the words where there is none; the file its owner's alone; an existing file kept unless forced; no bookmarks, and bookmarks kept encrypted, refused with words and a code; what was left out said in words.
- **The import page's words** (Apple's package, against a scripted core; Android's JVM tests): "From Chrome", "From Edge" and "From Brave" for a file from each; none for an app it has no words for.

## 8. What is not verified

Written as it is built. Never run against a real profile here: a person's bookmarks are not this machine's tests' to read.

## 9. Done checklist

- [ ] The owner's word on §6.
- [ ] The core and the command line (step 1).
- [ ] The import page's words (step 2).
- [ ] The gate.
