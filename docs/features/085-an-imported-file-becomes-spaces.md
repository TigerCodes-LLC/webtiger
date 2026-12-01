# 085 — An imported file becomes Spaces (W2, after 002)

| | |
|---|---|
| **Status** | **Designed; nothing built.** The reader of Arc's folder and the file it writes are built ([002](002-arc-import.md)); nothing reads that file into a browser yet. This is the fourth of 002's follow-ups, and the one with a date on it: Arc stops working on 22 December 2026, and what a person kept of it is of use only when something turns it into Spaces. The choices of §6 are recommendations, built on by the owner's word of 2026-11-24 (use what is suggested where something waits on a choice, and go on), and stay the owner's to change |
| **Phase** | W2 of [000](000-master-plan.md) §9, by 002 §9: "The import screen: read the portable file into Spaces, Groups, Sites, Favourites and link rules, with a preview and an undo" |
| **Contract** | To be 1.74 (§4): a file handed over in parts, what it holds said as counts, and made into Spaces when told |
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
| A tab | A tab that is no Site, asleep, last shown when the file says it was last active (now, where it does not say, or says a time to come) |
| An address that is not of the web (`http`, `https`) | Left out: a Site or a tab of a file can be sent nowhere a typed address could not go, and not to a file, a script or another app |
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
- **`import.nothing_read`:** told to make Spaces, with no file read.
- **`import.no_room`:** told to make Spaces, and there are thirty-two already. (Read, such a file says so: every Space of it is over.)

A file that is read is kept until its Spaces are made, until another is read, or until the shell says it is done with. One is kept at a time.

## 4. The contract (designed)

**1.74** (within v1 it only adds):

- **`ReadImport { part, last }`:** some of a file, in order; and that this is the end of it. Answered `Ack` until the last, and then **`ImportRead`**: the source the file names (`arc`), the names the Spaces would have, the counts (Spaces, Groups, Sites, Favourites, tabs), and what would be left out (code and count). The first part after a last one begins another file.
- **`ApplyImport {}`** → **`ImportApplied { space_ids }`:** the Spaces are made, and are in the list every window has. The file is forgotten.
- **`ForgetImport {}`** → `Ack`: the file that was read, or is being gathered, is dropped.
- A part is redacted in logs, and so are the Spaces' names: they are a person's.

## 5. In what order

1. **The core:** the store writes a file's Spaces together; the rule of §3; the three requests. Tested with the scripted shell: nothing a shell draws.
2. **The Mac, the iPad and the iPhone:** the command ("Import…"), the picker, the page.
3. **Android:** the same.
4. **The gate.**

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

## 7. Tests

With each step.

## 8. What is not verified

- **A file from a real Arc folder:** 002 has never been run against one (002 §8), so neither has this.
- **Everything:** nothing is built.

## 9. Done checklist

- [ ] The owner's word on §6.
- [ ] The core (step 1).
- [ ] The Mac, the iPad and the iPhone (step 2).
- [ ] Android (step 3).
- [ ] The gate.
