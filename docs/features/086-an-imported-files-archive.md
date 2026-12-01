# 086 — An imported file's archive (W2, after 085)

| | |
|---|---|
| **Status** | **Designed, not built.** |
| **Phase** | W2 of [000](000-master-plan.md) §9; the step [085](085-an-imported-file-becomes-spaces.md) §2 put off: "The file's archive: the Archive is a Space's; a later step of this" |
| **Contract** | **1.75** (§4), to come: one more count in what a file is said to hold |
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

**1.75, to come** (within v1 it only adds):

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

## 7. Tests

With each step.

## 8. What is not verified

Written as it is built.

## 9. Done checklist

- [ ] The owner's word on §6.
- [ ] The core (step 1).
- [ ] The shells (step 2).
- [ ] The gate.
