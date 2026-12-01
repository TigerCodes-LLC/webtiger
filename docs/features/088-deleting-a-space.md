# 088 — Deleting a Space (W2, after 024)

| | |
|---|---|
| **Status** | **Designed, not built.** |
| **Phase** | W2 of [000](000-master-plan.md) §9; what [024](024-several-spaces.md) §2 put off ("Deleting a Space, with what becomes of its tabs and its logins"), and 000 §5.5's `LoginSets` host service, of which this builds the deleting |
| **Contract** | To come (§4): a Space deleted; and the shell asked to delete an engine's store for a login set |
| **Builds on** | [024](024-several-spaces.md): Spaces and their logins. [037](037-private-windows.md): a login set an engine forgets. [049](049-tidying-temporary-tabs.md), [087](087-link-rules.md), [044](044-undo-for-the-tree.md): what a Space has besides its row. [085](085-an-imported-file-becomes-spaces.md) §2: "nothing removes a Space yet" |
| **Last updated** | 2026-12-01 |

## 1. User story

I made a Space to try something, or an import gave me one I do not want. I open its page, press "Delete Space…", and am told what goes with it: its tabs, its Sites and Groups, its Archive; and, because no other Space shares its logins, everything I was signed in to there, and its history. I say yes. The Space is gone from the list, the window shows another, and nothing of what its pages kept is left on this device.

## 2. What is in it, and what is not

**In:**

- **A Space is deleted,** with everything that is its own: its tabs (their pages are closed), its Sites, Groups and Favourites, its Archive, its line of things to undo, its link rules, its time and its colour.
- **Its logins go with it when no other Space shares them:** the history, the list of downloads, the zoom, the permissions, the icons and Guard's switches that are kept by login set; and the engine's own store of what its pages kept (cookies, storage, caches), on every engine. Where another Space shares the logins, they stay, for that Space.
- **A window that shows it** is shown another Space.
- **The person is asked first,** on a page that says what goes. It cannot be undone, and the page says so.

**Not in, each with where it goes:**

- **An undo.** What an engine kept cannot be brought back, so nothing is.
- **Keeping a deleted Space's logins.** The plan (000 §5.6) says deleting a Space *offers* to delete its logins where no other Space shares them. This deletes them, always, and says so on the page that asks (D1): logins that are kept would be logins no Space has, and nothing yet lets a person reach those. The offer belongs with whatever lets a new Space take up logins that were kept.
- **"Clear this Space's data"** (000 §5.6): a command of its own, on the same host service.
- **Undoing an import** ([085](085-an-imported-file-becomes-spaces.md) §2): it is deleting the Spaces a file made; possible after this, and not in it.
- **Files that were downloaded.** They are the person's files, wherever they put them: the list of them goes, the files stay.
- **Deleting the last Space.** There is always one.

## 3. The rule

### 3.1 Which Space

Any Space there is, but the only one: with one Space left, it is refused. The Space the app made at first can be deleted when there is another. A private window's row is no Space.

### 3.2 What goes

| What | Goes |
|---|---|
| The Space's row: tabs, Sites, Favourites, Groups | Yes. Every page of it that is alive is closed, as a closed tab's is; states and pictures kept for its sleeping tabs are dropped |
| Its Archive, its line of things to undo, its link rules, its time, colour, icon and Guard switch | Yes |
| Its login set, where another Space shares it | No: it is that Space's too |
| Its login set, where it is the Space's own | Yes: its history, its downloads' list, its zoom, permissions, icons and site switches; and the engines' stores for it |
| A download that is still coming, in a login set that goes | Stopped, and what had come of it is removed, as when a download is cancelled |
| Files that were downloaded | No |

### 3.3 The windows

Each window that shows the Space is shown the one before it in the list; the one after, where it was the first. This is done before anything of the Space is deleted, so that no window shows a row that is going.

### 3.4 In what order, and when something fails

1. The windows are shown another Space; the Space's pages are closed.
2. The store deletes the Space and everything that is its own, in one writing. Where its login set is its own, the login set's rows are deleted in the same writing, and the login set is **put on a list of stores to delete**.
3. The shell is asked to delete each engine's store for that login set. When it says it has, the login set is taken off the list.
4. **A store that would not go** (an engine that refuses, a shell that does not answer, a quit in between) stays on the list: at the next start, before any page is made, the core asks again. A login set on the list is never given to a new Space, and no page is ever made in it.

So the Space is gone when the request is answered, whatever becomes of step 3; and what an engine kept is deleted then, or at a later start, and is reachable by nothing in between.

### 3.5 What is refused

`space.unknown`; `space.last` (it is the only one).

## 4. The contract

To come, within v1:

- **`DeleteSpace { space_id }`** → `Ack`, or a code of §3.5. The list of Spaces every window has is then without it.
- **Host request `LoginSetDelete { login_set }`** → `Ack` when the engine's store is gone, an error when it is not. The first of the `LoginSets` host service (000 §5.5).
- `SpacesPage` already says which Spaces share logins (`SpaceSummary.logins`): a shell knows from it what to say on the page that asks.

## 5. In what order

1. **The core:** the store's deleting; the list of stores to delete; the request; the host request, with the scripted engine; a start that asks again.
2. **WebKit:** the host request, on the adapter's own deleting of a login set (which is there, and tested); the adapter suite.
3. **Android:** the same with the WebView's profiles; on a device.
4. **The shells:** "Delete Space…" on a Space's page, and the page that asks.
5. **The gate,** after each.

## 6. Decisions

**All of these are recommendations.** The first column is the recommendation.

| # | Recommendation | Why | Other ways |
|---|---|---|---|
| D1 | A Space's own logins go with it, always. **This is narrower than the plan,** which says the deleting is offered (000 §5.6) | Logins no Space has are data nobody can reach, kept for nobody; and a person who deletes a Space expects to be signed out of it | Offer to keep them, as the plan says: kept for a Space made later to share them, which nothing lets a person do today. The request can gain the choice later without changing what is built |
| D2 | No undo; the person is asked first, on a page that says what goes | What an engine kept cannot be put back | Undo for the Space's row and Sites alone, with its logins gone: half an undo |
| D3 | The only Space cannot be deleted | A window always shows one | Deleting it makes an empty one in its place: "delete" that leaves a Space |
| D4 | Downloaded files stay; the list of them goes with the logins | They are files in the person's own folders | Offer to delete the files: a browser deleting from Downloads |
| D5 | A window that shows the Space is shown the one before it | The nearest in the list | The first Space, always |
| D6 | An engine's store that would not go is asked for again at the next start, and is reachable by nothing meanwhile | The Space must not come back because an engine was slow; and its data must not be left for ever | Refuse to delete the Space until the engine has: a person waiting on WebKit |
| D7 | A download still coming in logins that go is stopped | Its store is going from under it | Wait for it |

## 7. Tests

With each step.

## 8. What is not verified

Written as it is built.

## 9. Done checklist

- [ ] The owner's word on §6.
- [ ] The core (step 1).
- [ ] WebKit (step 2).
- [ ] Android (step 3).
- [ ] The shells (step 4).
- [ ] The gate.
