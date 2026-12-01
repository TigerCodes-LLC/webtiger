# 086 — An imported file's archive (W2, after 085)

| | |
|---|---|
| **Status** | **Built: the core, and the line on every shell that is built here.** A file's archived tabs are in the Archives of the Spaces they came from, made with the Spaces in one writing; the page says how many would be kept, and how many would not for want of room in an Archive or of a Space. Tested in the core through the contract and through the C functions with a real portable file, in the store, and in the apps: on the Mac and the iPhone simulator a tab the file says was put away is found in its Space's Archive after the import. On Android the same is seen through the real core on the JVM; on the emulator the page says the count, and nothing is made (085 §8). |
| **Phase** | W2 of [000](000-master-plan.md) §9; the step [085](085-an-imported-file-becomes-spaces.md) §2 put off: "The file's archive: the Archive is a Space's; a later step of this" |
| **Contract** | **1.75** (§4): one more count in what a file is said to hold |
| **Builds on** | [085](085-an-imported-file-becomes-spaces.md): a file read and made into Spaces. [049](049-tidying-temporary-tabs.md): a Space's Archive. [002](002-arc-import.md) §6: the file's `archive` |
| **Last updated** | 2026-12-01 |

## 1. User story

Arc put my tabs away by itself, and I went back to its archive for them: there are hundreds. `webtiger import arc` wrote them into my file. When I import the file, the page tells me how many archived tabs it will keep; and afterwards each of my Spaces has them in its Archive, newest first, with the day each was put away. I bring one back as I bring back a tab WebTiger tidied.

## 2. What is in it, and what is not

**In:**

- **The file's archived tabs are kept,** each in the Archive of the Space it came from, when that Space is made. The Archive is the one a Space has already (049): the list in the Library, "Bring Back", "Forget".
- **The page says how many** would be kept, as one more line of a name and a number.
- **Made with the Spaces, or not at all:** they are written in the one writing that makes the file's Spaces.

**Not in:**

- **A place for archived tabs apart from a Space.** WebTiger has none, and this makes none (D1).
- **More than an Archive keeps.** A Space's Archive keeps its newest thousand (049 D6). Of a file with more for one Space, the newest thousand are kept (D2).
- **Tidying of what was imported.** A Space made of a file has no time, as any new Space (049): nothing of it is tidied until a person gives it one. Its Archive only holds what the file had.
- **Link rules and tweaks:** still counted and left out (085 §2).

## 3. The rule

| In the file's `archive` | Becomes |
|---|---|
| An entry that names a Space of the file | An entry in that Space's Archive, when the Space is made |
| An entry that names none, or one the file has not | An entry in the Archive of the first of the file's Spaces that is made (D1) |
| An entry of a Space that is not made, for want of room | Left out (D5): it is not put in the Archive of a Space it never was in. Counted: `import.archived_without_space` |
| Its address | Kept when it is of the web (`http`, `https`) and no longer than 8,192 bytes, as a tab's is (085 §3.1). Otherwise the entry is left out, and counted with the Sites and tabs so left out (`import.addresses_refused`) |
| Its title | Tidied as a tab's is: one line, three hundred characters. An entry with none has none; the list shows its address |
| When it was archived | The time the Archive says it was put away. With none, or one that is to come, the time of the import (D3) |
| Their order | Oldest first into the Archive, so that the newest is at the top of the list, as the Archive is read. Those given the time of the import are the newest, in the file's order |
| Entries past a Space's thousand | Left out: the newest thousand are kept (D2). Counted: `import.archived_over` |

A file with no Space that is made keeps none of its archive: there is nowhere for it, and every entry of it is counted as one whose Space is not made. Such a file has nothing to import (085 §3.4).

**What is said before anything is made** gains one count: how many archived tabs would be kept, in all the Spaces together. `import.archived`, which counted the whole archive as left out, is said no more. Two codes are said in its place: `import.archived_over`, for what is past a Space's thousand, and `import.archived_without_space`, for the entries of Spaces that are not made.

**Nothing is loaded,** and nothing a window shows changes: an Archive is read when its list is opened.

## 4. The contract

**1.75, as built** (within v1 it only adds):

- **`ImportRead.archived`:** how many archived tabs the Spaces that would be made would have in their Archives, between them.
- Two codes more among those of what is left out: `import.archived_over` and `import.archived_without_space`. `import.archived` is not said from 1.75, and the shells' words for it go.

Nothing else: the Archive is asked for as it is (`QueryArchive`), and an imported entry is brought back or forgotten as any other.

## 5. In what order

1. **The core:** the reader hands the archive over; the rule of §3; the store writes each Space's entries with it.
2. **The shells:** the line, and the words for the new code. The pictures of what a file holds are taken again.
3. **The gate.**

## 6. Decisions

**All of these are recommendations.** The first column is the recommendation.

| # | Recommendation | Why | Other ways |
|---|---|---|---|
| D1 | An archived tab that names no Space goes to the first of the file's Spaces that is made | Nothing is lost, and it can be found; the file does not say where it was | Left out, and counted. Or a Space of its own for them, which is a Space nobody asked for |
| D2 | A Space's Archive takes the newest thousand of the file's, and the rest are counted as left out | It is what an Archive keeps; an Archive that is longer for having been imported would shrink at the first tab tidied | A longer Archive for everybody |
| D3 | An entry keeps the time the file gives it | "Put away in March" is how a person finds it | The time of the import, for all: the list is then in the file's order, with one date |
| D4 | The page says "Archived tabs: N", among the counts | It is a count like the others, and nothing is made that was not said | Nothing said: an Archive is out of sight |
| D5 | The archive of a Space that is not made is not kept, and the page says how many that is | It would be in the Archive of a Space it never was in | Moved to the first Space made, as those with no Space are |

### 5.1 As built

**The rule** (`wt-app`, `import.rs`). The reader hands over each archived tab as the file says it: its title, its address, when it was put away and which of the file's Spaces it came from, where the file says. When the plan of a file is made, to say what it holds and again to make it, each is put in the Archive of the Space it came from; the address and the title are held to what a tab's are, by the same two functions. An Archive's entries are then put in the order of their times, those of one time keeping the file's order, and the oldest past a thousand are counted and dropped.

**The store** (`wt-store`, `import.rs`) writes a Space's entries after its row, in the writing that makes the file's Spaces: in the order given, so that the last is the newest the Archive shows. It keeps of more than an Archive holds the last thousand, whoever asks.

**The reader** (`wt-ffi`, `import.rs`) hands the file's `archive` over as it is.

**The shells** gain a line among the counts ("Archived tabs: 120"), and words for the two new codes; the words for `import.archived` are gone. Nothing else of a shell changes: an imported Space's Archive is the Library's list as it was.

## 7. Tests

**The core, through the contract** (`wt-app`, `tests/import.rs`, 2 more, and others carry an archive now). What a file says was put away is in the Archive of the Space it came from: read, the file says how many would be kept, and nothing is in any Archive; made, nothing is loaded, and the Space there was has none of it. The first Space's Archive lists its own, the one that says no Space and the one that says a Space the file has not, the newest first: those with no time, a time of nought or a time to come have the time of the import, one time for all, later than any the file gave; the others the file's, two of one time in the file's order. An address that is not of the web is left out and counted with the Sites and tabs so left out; a title is tidied, and one with none has none. One is brought back as a tidied tab is, and is listed no longer. Of a thousand and three for one Space, in no order of time, the newest thousand are kept, page by page in the order of their times, and three are counted; the other Space has its own. With room for two Spaces of three, what was put away from the third is counted and kept nowhere; when only one is made after all, its Archive has its own and what said no Space, and nothing of the Space that was not made; with no room, and in a file with no Space, every entry is counted and none kept. After a quit each Space's Archive is in the store.

**The store** (`wt-store`, 2 more): each Space's entries are in its own Archive, the last given first, with their times; one is taken out, and a tab tidied afterwards is above them; of a thousand and two the last thousand are written. A file that cannot be written whole leaves nothing of an Archive either. **The reader** (`wt-ffi`, 1 more): three entries, with and without a Space and a time, are handed over as the file says them. **Through the C functions** (`wt-ffi`, the test of 085): a portable file with two archived tabs says two, and the Space made of it lists them, the one with no time above the one with the file's.

**The shells.** The models' tests hold the new line and each code's words (Swift and Kotlin, the tests there were). The pictures of what a file holds were taken again on the Mac, at a phone's width and on Android (6), and looked at. **The app, on the Mac and the iPhone simulator** (`ImportTests`, the test there was): the page says "Archived tabs: 1"; after "Import", with the Space shown, the Library's Archive lists the one tab, by its name, and opening the Archive loads nothing. **Android, through the real core on the JVM** (`ThroughTheCoreTest`): the file says one archived tab, and the imported Space's Archive lists it with the file's time. **Android, on the emulator** (`AppImportTest`): the page says "Archived tabs: 1".

**Broken on purpose** (2026-12-01): 33 changes, each of which fails a test. Which Space's Archive an entry goes to, and what is counted when its Space is not made (4); an address, a title and a time (5); the order, the thousand, and what is counted past it (7); what is said and what is made (6); the store's writing (6); the reader (5).

## 8. What is not verified

- **A real Arc archive.** The importer has never been run against a real Arc folder (002 §8): what Arc's archive looks like in a person's own file, how many entries name no Space, and in what order they are, is not known here.
- **How long a large archive takes.** Thirty-two Spaces of a thousand each are written in one writing; a thousand and three for one Space are made in a test; the time was not measured.
- **On a device, the Archive after an import:** the device suite makes no Spaces (085 §8). It is seen in the Mac's and the iPhone simulator's apps, and through the real core on the JVM.
- **What says no Space, in the first Space's Archive (D1):** built as recommended, and the owner has not said.

## 9. Done checklist

- [ ] The owner's word on §6.
- [x] The core (step 1): contract 1.75.
- [x] The shells (step 2): the line, the words, the pictures.
- [x] The gate: every stage of `Tools/test.sh all` green, and `android-device`, on 2026-12-01: `lint`, `core` (1067, and the strings tool's 24), `unit` (583 on the Mac), `build`, the Mac's UI suite (87), `ios` (560 on the iPhone simulator), the iPhone's UI suite (76), `android` (677 and 43 on the JVM) and `android-device` (270 on the emulator). The `ios` stage was run twice: the first time one test of the WebKit adapter's, which nothing here touches, failed (a name that never resolves was said to be a device with no network, a few minutes after the simulator had been erased and started for the first time; the Mac's run of the same test had passed). Alone it passed three times, and the stages from `ios` on were run again on the same commit and passed.
