# 089 — Clearing a Space's data (W2, after 088)

| | |
|---|---|
| **Status** | **Designed, not built.** |
| **Phase** | W2 of [000](000-master-plan.md) §9; the last of what [024](024-several-spaces.md) §2 put off ("clearing a Space's data"), 000 §5.6's "Clear this Space's data is one command", and the second of 000 §5.5's `LoginSets` host service (clearing; deleting is [088](088-deleting-a-space.md)) |
| **Contract** | To come (§4): a Space's data cleared; and the shell asked to clear an engine's store for a login set |
| **Builds on** | [088](088-deleting-a-space.md): the page it is asked from, the question, and the adapters' clearing of a login set. [024](024-several-spaces.md): Spaces that share logins. [037](037-private-windows.md): what Android's adapter does when a private window's last page goes |
| **Last updated** | 2026-12-01 |

## 1. User story

I am signed in to a dozen sites in "Work" and want to be signed out of all of them at once, and to have what they stored on this device gone: without losing my tabs, my Sites or my history, and without touching "Home". I open Work's page, press "Clear Data…", and am told what goes. I say yes. The pages I have open load again, and none of them knows me.

## 2. What is in it, and what is not

**In:**

- **What a Space's pages kept is deleted,** on every engine: cookies, what sites stored, caches, service workers. The Space is signed out of every site.
- **Its pages that are open are loaded again,** so that none goes on as it was, signed in.
- **Where other Spaces share its logins, theirs go too:** they are the same logins. The question says so before anything goes.
- **The person is asked first.** It cannot be undone.

**Not in, each with why:**

- **History, and the list of downloads.** Each has its own way of being forgotten, on its own page. This is about what sites kept, not about where a person has been.
- **What a person chose for a site:** its zoom, what it may use (the camera, downloads), Guard's switch for it. Those are the person's, not the site's.
- **The Space's tabs, Sites, Groups and Archive.** Nothing of the Space itself changes.
- **A private window,** which keeps nothing, and whose row is no Space.
- **Clearing one site's data.** That is a site's page's, when there is one.

## 3. The rule

### 3.1 What is cleared

The engines' stores for the Space's login set: all of it, whatever its age. Nothing in the core's own store.

### 3.2 Whose

A login set's, and so every Space's that has it. A Space with logins of its own is cleared alone.

### 3.3 The pages

Once the shell says the store is clear, every page that is alive in that login set, in whichever Space and window, is loaded again where it is. A tab that sleeps is left asleep: it loads anew when it is woken.

A download that is coming in those logins goes on: it was asked for already.

### 3.4 When it fails

A shell that says it could not clear the store has the request refused, `space.data_kept`, and no page is loaded again: the person is told that nothing was cleared, and not left guessing. (An engine may have cleared part: the page says the data could not be cleared, which is the safe thing to believe.)

### 3.5 What is refused

`space.unknown`; `space.data_kept`.

### 3.6 The command and the question

On the page that edits the Space the window shows, above "Delete Space…": "Clear Data…". The question: "Clear “Work”’s data?", and under it: "Everything sites in this Space kept on this device will be deleted, and you’ll be signed out of them. Its tabs, Sites and history stay. This can’t be undone." Where other Spaces share its logins: "… in this Space, and in the Spaces that share its logins, …". The choices are "Clear Data" and "Cancel".

Unlike deleting, it is offered for the only Space too.

## 4. The contract

To come, within v1:

- **`ClearSpaceData { space_id }`** → `Ack` once the store is clear and the pages have been asked to load again; or a code of §3.5.
- **Host request `LoginSetClear { login_set }`** → `Ack` when the engine's store for the login set holds nothing; `login_set.kept` when it could not be cleared; `login_set.unknown` for what names no login set, or a private window's. Web views of the login set may be alive: they stay.

## 5. In what order

1. **The core:** the request; the host request, with the scripted engine; the pages loaded again.
2. **WebKit and Android:** the host request, on what each adapter has already (WebKit clears a store before it removes it; Android clears a private window's when its last page goes), now with pages alive; the adapters' suites.
3. **The shells:** "Clear Data…" on a Space's page, and its question.
4. **The gate,** after each.

## 6. Decisions

**All of these are recommendations.** The first column is the recommendation.

| # | Recommendation | Why | Other ways |
|---|---|---|---|
| D1 | It clears what sites kept, and nothing else: not history, the downloads' list, or what the person chose for a site | "Data" a site stored is one thing; where a person went, and what they allowed, are others, each with its own page | Everything kept by the login set, as deleting a Space does: a person who wanted to be signed out loses their history too |
| D2 | Spaces that share the logins are cleared with it, and the question says so | They are the same logins: there is no clearing one and not the other | Refuse where logins are shared: the command would be missing where it is most wanted (two projects, one account) |
| D3 | The pages that are open in those logins are loaded again | A page left as it was goes on showing a signed-in page, and may still act as one | Leave them, and say they must be loaded again; or put them to sleep |
| D4 | It is on the page that edits the Space, above "Delete Space…" | Where the other thing that cannot be undone is, for the Space a person is looking at | A command of the command bar; or History's page |
| D5 | A shell that could not clear has the request refused, and nothing is loaded again | "Cleared" must be true when it is said | Say it is done whatever the engine says |
| D6 | No list to try again from, as deleting has | The person sees it fail, and can press again; nothing is left believing itself cleared | Keep trying at each start |

## 7. Tests

With each step.

## 8. What is not verified

Written as it is built.

## 9. Done checklist

- [ ] The owner's word on §6.
- [ ] The core (step 1).
- [ ] WebKit and Android (step 2).
- [ ] The shells (step 3).
- [ ] The gate.
