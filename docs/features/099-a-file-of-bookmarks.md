# 099 — A file of bookmarks another browser exported (W7)

| | |
|---|---|
| **Status** | **Built, on every system that has the import page.** The page reads a file of bookmarks another browser exported as well as a portable file, says it is one, and makes it one Space. No file a browser wrote was read, and Safari's has not been seen (§8). |
| **Phase** | W7 of [000](000-master-plan.md) §9: "the importers for Chrome, Safari, Firefox and Edge". [098](098-importing-from-chromium-browsers.md) §2 left Safari and Firefox each to "a reader of its own, after this one" |
| **Contract** | 1.87: `ImportRead.source` says `bookmarks` for such a file (§4) |
| **Builds on** | [085](085-an-imported-file-becomes-spaces.md): the import page, which hands a file's bytes to the core and says what it holds before anything is made, and its rules for what each thing of a file becomes. [098](098-importing-from-chromium-browsers.md): a browser's bookmarks bar a Space's Sites, its folders Groups |
| **Last updated** | 2026-12-06 |

## 1. User story

I have used Firefox for years. There I choose "Export Bookmarks to HTML…", and in WebTiger I choose "Import…" and that file. The page says it is a file of bookmarks, and that it would add a Space with 14 Groups and 230 Sites. I press "Import": what was on my bookmarks toolbar is the Space's Sites, and the rest are its Groups. Nothing of Firefox's own folder was read.

## 2. What is in it, and what is not

**In:**

- **The import page reads a file of bookmarks** as well as a portable file (085): the file a browser writes when told to export its bookmarks, whose first line says `<!DOCTYPE NETSCAPE-Bookmark-file-1>`. Firefox's "Export Bookmarks to HTML…" and the "Export bookmarks" of Chrome, Edge and Brave each write one, and Safari's "Export Bookmarks…" is said to (§8). The core knows such a file by its first line; any other file is read as a portable file, as now.
- **What the file holds becomes one Space,** with logins of its own (§3).
- **The page says where it came from:** "From a file of bookmarks".
- **The system's picker offers such a file** (HTML) as well as a portable file, on every shell that has the page.

**Not in, each with why:**

- **A command for it:** the page reads the file itself, and a command would only write what the page reads. `webtiger import chrome` (098) reads a browser's own folder, which the page cannot.
- **Safari's and Firefox's own files:** macOS lets no app read Safari's folder unless it is given Full Disk Access, and Firefox holds its database while it runs. An export asks for neither, and takes a person a few clicks (D7).
- **Firefox's keywords and tags, and the icons a file carries:** WebTiger has no keywords or tags, and a Site's icon comes from its site, as any Site's does.
- **When each bookmark was added:** a Site keeps no such time, as a Site of a portable file keeps none (085).
- **Separators and descriptions:** nothing in WebTiger is either.
- **History, passwords and cookies:** no file of bookmarks has them.

## 3. The rule

**Knowing the file.** A file whose text begins, after a byte-order mark and white space, with `<!DOCTYPE NETSCAPE-Bookmark-file-1>`, in any case, is a file of bookmarks (D6). It is read as UTF-8, as the browsers write it; a file that is not UTF-8 is refused, as one that is not text is now (`portable.malformed`).

**Reading it,** as a browser reads it: a tag's name and its attributes' names in any case; an attribute's value in double quotes, single quotes or none; entities decoded (`&amp;`, `&lt;`, `&gt;`, `&quot;`, `&apos;`, and any by its number, as `&#39;`), and one not known kept as it is written; white space within a name or a title made one space; line breaks of no account (Firefox writes a separator and the next bookmark on one line). A folder is a heading (`<H3>`) and the list after it (`<DL>`); a bookmark is a link (`<A HREF>`). Everything else is skipped. A list never closed ends with the file, and a list closed that was never opened is skipped. A folder more than 32 lists deep is no folder of its own: what is in it is kept in the folder that holds it.

**What it becomes:**

| In the file | Becomes |
|---|---|
| The file | One Space, after the ones there are, with logins of its own (D1), named as the file's title names it (`<TITLE>`: "Bookmarks", as Chrome and Firefox write it; none where there is none) (D2) |
| The folder the file marks as the toolbar's (`PERSONAL_TOOLBAR_FOLDER="true"`: the bookmarks bar of Chrome, Edge and Brave, Firefox's bookmarks toolbar) | Its bookmarks the Space's Sites, first, in order; its folders Groups, first (D3) |
| Any other folder | A Group, in the file's order, with its name; a folder in a folder as 085 imports a Group in a Group |
| A bookmark in no folder (Chrome's other and mobile bookmarks; Firefox's bookmarks menu) | A Site of one Group, last, named as the file's heading names it (`<H1>`: "Bookmarks" in Chrome's file, the name Firefox gives its bookmarks menu in Firefox's); a Site in no Group where the file has no heading (D4) |
| A bookmark's address and title | A Site's home and its name, by 085's rules: an address that is not the web's is left out, and counted on the page |

The rest is 085's: how many rows a Space may have, a Group in a Group, names tidied, addresses refused, each counted on the page.

**A file with no bookmark in it** adds no Space, and the page says there is none in it (085).

## 4. The contract

**1.87:** `ImportRead.source` is `bookmarks` for a file of bookmarks, where it names the app the file says it came from for a portable file. Nothing else changes: `ReadImport` takes such a file's bytes as it takes a portable file's, in parts, and a file that is neither is refused as now (`portable.malformed`). A shell with no words for `bookmarks` says nothing of where the file came from, as for any app it has no words for.

## 5. In what order

1. **The core:** the reader of a file of bookmarks (`wt-import`), and the core's reader of an imported file knowing one (`wt-ffi`); contract 1.87.
2. **The shells:** the picker offers HTML; the page's words, on Apple's systems and Android.
3. **The gate.**

## 6. Decisions

**All of these are recommendations.** The first column is the recommendation.

| # | Recommendation | Why | Other ways |
|---|---|---|---|
| D1 | The file one Space, with logins of its own | A file of bookmarks is one browser's, or one profile's, and no logins come with it | Its bookmarks added to a Space there is |
| D2 | The Space named by the file's title | The file's own word: the core makes none | Nameless (085), to be named |
| D3 | The toolbar's bookmarks the Space's Sites, its folders Groups | What was always in sight is kept in sight (098 D2) | The toolbar a Group |
| D4 | Bookmarks in no folder one Group, named by the file's heading, last | Firefox's bookmarks menu and Chrome's other bookmarks are kept together, out of the way, shut (085 D5), and the toolbar's are not lost among them | Sites in no Group, after the toolbar's |
| D5 | The page reads the file; no command | The page can read a file a person chooses, and a command would only write what the page reads | A command as 098's, `webtiger import html` |
| D6 | A file known by its first line, and no other | Every browser that exports writes it; a page of links that does not say it is a file of bookmarks is not guessed at | Any HTML with links in it |
| D7 | Exported files, not Safari's and Firefox's own | macOS lets no app read Safari's folder without Full Disk Access, and Firefox holds its database while it runs; an export asks for neither | A reader for each (later, if exports are not enough) |

## 7. Tests

- **The core** (`Core/crates/wt-import/src/bookmarks.rs`, fifteen, against files each test writes as Chromium's and Firefox's source writes one): a file as Chrome writes it (lines that end in a carriage return, its bar marked, the other and the mobile bookmarks in no folder, icons, `&quot;` and a bare `&` and `>` in an address, entities in a title): one Space named "Bookmarks", the bar's bookmarks its Sites and the bar's folders Groups, first, and the rest a Group named by the heading, last; a file as Firefox writes it (a second `<meta>`, its own heading, its menu's bookmarks in no folder, its toolbar and its other bookmarks as folders, a separator on the line of the next bookmark, keywords and tags, `%22` in an address, `&#39;` in a title); folders within folders, empty ones, a heading with no list after it, and a list with no heading within a folder; a file with no heading, one with no title, and a heading that is only white space; the toolbar the first folder of the top level marked as it, and no other (one marked "false" before it, its mark in capitals, one marked within it, and a second one marked); entities named and by number, and one not known; white space, and tags within a title; tags and attributes in any case, values in any quotes or none; a comment, an anchor with no address, a description, a separator and a script skipped, and a link with no address or a script's handed on, for 085's rules to leave out; a file known by its first line, after a byte-order mark and white space, in any case, and no other (one whose first line would end within a character among them); a list never closed, one closed never opened, and a link never closed; folders 32 lists deep and 35; a file meddled with (a title of a million `&` and no `;`, and in a folder a hundred thousand lists with no heading, each with a bookmark) read in under ten seconds, every bookmark kept; a file with no bookmark, no Space; and the portable file it makes read back as it was.
- **The core's reader of an imported file** (`Core/crates/wt-ffi/src/import.rs`, two): a file of bookmarks, with a byte-order mark, read as one, its source `bookmarks`, with its Space, its logins and its rows; a page of links that does not say it is a file of bookmarks refused, and a file that is not UTF-8; a portable file read as before.
- **Through the real core:** the app's UI test (`Apps/WebTiger/UITests/ImportTests.swift`, on the Mac and the iPhone, in fake mode, the file given by `WEBTIGER_FAKE_IMPORT`): a file of bookmarks shown ("From a file of bookmarks", the Space "Bookmarks", one Space, two Groups and three Sites, and its bookmark to a script left out, in words), its Space added, and shown on an empty tab, the bar's bookmark a Site, asleep, and both Groups shut, with nothing loaded; Android's JVM test (`ThroughTheCoreTest.kt`): the same, read, shown and made by the real core, one Space with logins of its own.
- **The page's words and the picker** (Apple's package, `ImportModelTests.swift`, on the Mac and on the iPhone simulator; Android's `ImportModelTest.kt` and `ImportTest.kt` on the JVM, and `AppImportTest.kt` on a device; in tests that were there): "From a file of bookmarks"; the kinds of file the picker offers (JSON, plain text and HTML on Apple's systems; `application/json`, `text/plain` and `text/html` on Android); and the page's words for a file that is neither.

**Changed on purpose:** twenty-nine changes to the reader and to the core's reader of an imported file, against their tests: all caught. Knowing the file (a byte-order mark, or white space, before its first line not skipped; the line in one case only; a file of bookmarks read as a portable one; its source another word); what it becomes (any folder the toolbar; the last one marked the toolbar; a mark of any value; the mark in one case only; the other folders before the toolbar's; the bookmarks in no folder no Group, or first; a file of empty folders a Space; an empty folder taken to hold a bookmark; the Space nameless; an empty heading naming the Group); reading it (white space kept; an entity by name, or by number in hex, not decoded; a nought made a character; an entity looked for to the end of the text; the depth not heeded; a list of no folder closing its folder; a heading with no list lost; a link with no address a bookmark; a link never closed lost; values in one kind of quote; an attribute's name in capitals another; a comment read). The entity looked for to the end made the test of a file meddled with run past the run's limit of five minutes, where it asks for under ten seconds, and was stopped there. The first run missed a mark of any value: the folder marked "false" came after the toolbar, where no mark is looked at, and it now comes before it.

## 8. What is not verified

- **No file a browser wrote was read.** Every file the tests read is one a test wrote, as Chromium's and Firefox's source writes one, read on 2026-12-05: a person's bookmarks are not this machine's tests' to read, and no test runs a browser.
- **Safari's file has not been seen.** It is said to begin with the same first line; one that does not is refused, as any file is that is neither (`portable.malformed`).
- **The system's picker** was not seen to offer an HTML file: no test may put it, a dialog of the system's, on the screen. What the page asks of it is tested (§7).
- **A file that is not UTF-8,** such as an export written in another encoding, is refused. Chromium and Firefox write UTF-8.

## 9. Done checklist

- [ ] The owner's word on §6.
- [x] The core (step 1): the reader of a file of bookmarks, and the core's reader of an imported file knowing one; contract 1.87.
- [x] The shells (step 2): the picker offers HTML, and the page's words, on Apple's systems and Android.
- [x] The gate: every stage of `Tools/test.sh all` green, and `android-device`, on 2026-12-06, in two runs. The first, over this feature and its pictures: `lint`, `core` (1205, and the strings tool's 24), `unit` (641 on the Mac), `build` and the Mac's UI suite (101); `ios` failed at a test of the WebKit adapter's that 099 does not touch (083's page with nothing refused, looked at half a second after its load was asked for, where the iPhone's simulator committed it 3.4 seconds after in a run that timed it; alone, it failed three times more). That test was made to wait for the page to finish, in a commit of its own, and the second run, over it, passed every stage the change touches and every one the first had not reached: `lint`, `unit` (641 on the Mac again), `ios` (617 on the iPhone simulator), the iPhone's UI suite (84), `android` (755 and 43 on the JVM) and `android-device` (273 on the emulator). The core, `build` and the Mac's UI suite stand from the first: the change is to a test of the package alone.
