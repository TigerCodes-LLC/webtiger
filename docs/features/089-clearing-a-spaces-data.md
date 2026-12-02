# 089 — Clearing a Space's data (W2, after 088)

| | |
|---|---|
| **Status** | **Built, on every system that is built here.** A person clears the data of the Space a window shows from the page that edits it, after a question that says what goes and what stays. The core asks the shell to clear each engine's store for the Space's logins and then to load again every page that is alive in them (contract 1.79); both adapters clear under the pages that use the store, and answer once it is clear. Tested in the core with the scripted shell; in both adapters' suites, against real WebKit and the real WebView; in each shell against a scripted core; in the Mac's and the iPhone simulator's apps with the real core and real WebKit, where a page that knew who was signed in comes back knowing nobody; and on Android through the real core on the JVM. |
| **Phase** | W2 of [000](000-master-plan.md) §9; the last of what [024](024-several-spaces.md) §2 put off ("clearing a Space's data"), 000 §5.6's "Clear this Space's data is one command", and the second of 000 §5.5's `LoginSets` host service (clearing; deleting is [088](088-deleting-a-space.md)) |
| **Contract** | **1.79** (§4): a Space's data cleared; and the shell asked to clear an engine's store for a login set |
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

Every page that is alive in that login set, in whichever Space and window, is loaded again where it is, once the store is clear: the shell is asked for the clearing and then for each page, in that order and in one go (the core never asks the shell for one thing after waiting on another), and an adapter has cleared before it answers. A tab that sleeps is left asleep: it loads anew when it is woken.

A download that is coming in those logins goes on: it was asked for already.

### 3.4 When it fails

A shell that says it could not clear the store has the request refused, `space.data_kept`: the person is told that nothing was cleared, and not left guessing. (An engine may have cleared part: the page says the data could not be cleared, which is the safe thing to believe. The pages were asked to load again with the clearing, and do: a page loaded again has lost nothing.)

### 3.5 What is refused

`space.unknown`; `space.data_kept`.

### 3.6 The command and the question

On the page that edits the Space the window shows, above "Delete Space…": "Clear Data…". The question: "Clear data in “Work”?", and under it: "Everything sites in this Space kept on this device will be deleted, and you’ll be signed out of them. Its tabs, Sites and history stay. This can’t be undone." Where other Spaces share its logins: "Everything sites kept on this device in this Space, and in the Spaces that share its logins, will be deleted, …". The choices are "Clear Data" and "Cancel".

Unlike deleting, it is offered for the only Space too.

## 4. The contract

**1.79, as built.** (The request is called as the contract calls its like: `ForgetHistory`, `ForgetDownloads`.)

- **`ForgetSpaceData { space_id }`** → `Ack` once the shell has said the store is clear and has answered for each page; or a code of §3.5.
- **Host request `LoginSetClear { login_set }`** → `Ack` when the engine's store for the login set holds nothing; `login_set.kept` when it could not be cleared; `login_set.unknown` for what names no login set, or a private window's. Web views of the login set may be alive: they stay.

## 5. In what order

1. **The core:** the request; the host request, with the scripted engine; the pages loaded again. *Built.*
2. **WebKit and Android:** the host request, on what each adapter has already (WebKit clears a store before it removes it; Android clears a private window's when its last page goes), now with pages alive; the adapters' suites. *Built.*
3. **The shells:** "Clear Data…" on a Space's page, and its question. *Built.*
4. **The gate,** over the whole.

### 5.1 As built

**The core** (`wt-app`, `space_data.rs`). The model says the Space's login set (a private window's row is no Space, and has none) and which web views are alive in it, in whichever Space and window. The shell is asked for `LoginSetClear` and then for a reload of each of those web views, in that order and at once; the answer waits for all of them, and is `Ack` where the shell said the store is clear, `space.data_kept` where it did not. Nothing in the model or the store changes.

**WebKit** (`WebKitEngine.swift`). The store the engine holds for the login set, or on disk the one an earlier run left, is cleared of every kind of data and of every age, with its web views alive; the adapter answers when WebKit has done, or says the store is kept where WebKit has not done in twenty seconds. In memory, a login set the engine holds no store for kept nothing.

**Android** (`WebViewPage.kt`, `SystemWebViewEngine.kt`). The profile's cookies and everything its sites stored are removed, and the adapter answers when the WebView has said both are done (it is given twenty seconds too). A login set with no profile kept nothing: the names the WebView lists say which there are, since asked for a profile by a name it has not, the WebView on the emulator throws. An old WebView clears cookies and stored values and leaves caches and workers ([003](003-android-shell.md) §5.2).

**The shells.** The two presses that cannot be undone are one piece of the page that edits a Space (`SpaceDeleting.swift`; `ui/SpaceDeleting.kt`): "Clear Data…" above "Delete Space…", each with its question, drawn by the same code. Clearing is offered for the only Space too. `BrowserModel.clearSpaceData` asks the core; done, the list closes, and the pages come back by the core's doing. A refusal is said on the page: that the Space is not there, where the core says so, and otherwise that the data could not be cleared.

## 6. Decisions

**All of these are recommendations.** The first column is the recommendation.

| # | Recommendation | Why | Other ways |
|---|---|---|---|
| D1 | It clears what sites kept, and nothing else: not history, the downloads' list, or what the person chose for a site | "Data" a site stored is one thing; where a person went, and what they allowed, are others, each with its own page | Everything kept by the login set, as deleting a Space does: a person who wanted to be signed out loses their history too |
| D2 | Spaces that share the logins are cleared with it, and the question says so | They are the same logins: there is no clearing one and not the other | Refuse where logins are shared: the command would be missing where it is most wanted (two projects, one account) |
| D3 | The pages that are open in those logins are loaded again | A page left as it was goes on showing a signed-in page, and may still act as one | Leave them, and say they must be loaded again; or put them to sleep |
| D4 | It is on the page that edits the Space, above "Delete Space…" | Where the other thing that cannot be undone is, for the Space a person is looking at | A command of the command bar; or History's page |
| D5 | A shell that could not clear has the request refused (its pages load again all the same) | "Cleared" must be true when it is said | Say it is done whatever the engine says |
| D6 | No list to try again from, as deleting has | The person sees it fail, and can press again; nothing is left believing itself cleared | Keep trying at each start |

## 7. Tests

**The core, through the contract** (`wt-app`, `tests/space_data.rs`, 5, against the scripted engine): the store of the Space's logins is asked to be cleared, and then each of its pages to be loaded again, in that order; a page in other logins is left; nothing of the Space has changed (it is listed, shown, with its tabs and its history, and no page was closed); the app's own Space, of which there may be no other, is cleared the same way. Spaces that share the logins are cleared with it: one store, once, and every page alive in it, in two Spaces and two windows. A Space with no page alive has its store cleared and nothing loaded again. A Space that is not there, and a private window's row by the number the core keeps it under, are refused with nothing asked of the shell. A store the shell could not clear is said not to be cleared (its pages were asked for again with the clearing), and asked again of an engine that clears, is.

**The WebKit adapter** (`WebKitWebDataTests`, 1 more; on the Mac and the iPhone simulator; in memory and on disk): signed in, in a web view that stays; cleared; the same web view, asked who is signed in, is told nobody; another login set's web view is signed in still; and the store is a store still: a web view made in it now signs in and is known. One that never had a store, what names no login set, and a private window's, as for deleting.

**Android's adapter** (`SystemWebViewEngineTest`, 2 more, on the JVM): the device is asked to clear that login set and no other, under the page that uses it, which stays; its answer is the answer; a login set no page uses is cleared too; what names no login set and a private window's are refused with the device asked nothing. **On the emulator** (`SystemWebViewIsolationTest`, 1 more, the real WebView): signed in with a cookie and a stored value; cleared; the jar is empty as soon as the adapter has answered, and the same web view finds no cookie and no stored value; another login set's is as it was; a login set with no profile is cleared, and is given no profile by it.

**The shells** (`SpaceDeletingTests`, 5 more on Apple's systems; `SpaceDeletingTest`, 5 more on Android's JVM; each against a scripted core): the Space the window shows is the one cleared, and is not deleted; data that was not cleared is said not to be, however the core says no, and a Space that is not there is said as that; nothing is asked before the core has said which Space, nor of a private window; the page offers it for the only Space too, and says whether others are cleared with it; the question's words. On Android the question is read from the screen for logins of its own and for shared ones, "Cancel" asks nothing of the core, and a refusal leaves the page open with the question put away.

**In the apps** (`SpaceTests`, 1 more, on the Mac and the iPhone simulator, with the real core and real WebKit): the site is signed in and says who; the page that edits the only Space offers "Clear Data…" and not "Delete Space…", and Apple's audit passes over it; answered yes, the list closes and the page comes back, by itself, saying nobody is signed in; the Space and its tab are where they were.

**Android through the real core** (`ThroughTheCoreTest`, 1 more, on the JVM): clearing from the window's model has the adapter asked to clear the Space's login set and the Space's page told to load again; another Space's logins and page are left; the Space is as it was; and a device that cannot clear has that said by the core's code.

**The pictures** of the page that edits a Space were taken again on the three systems, with its two presses, and looked at; the phone's picture is taller for them.

**Broken on purpose** (2026-12-01): 65 changes, each of which fails a test. **The core,** 13: whose Space a row is, which pages are loaded again, what the shell is asked and in what order, and what each of its answers is said as. One was missed at first: a private window's row taken for a Space. The test had asked with the number a private window reports, which is nought; it now asks with the numbers the core keeps those rows under. **Android's adapter,** 7: which login sets are not cleared so, the device asked, and its answer said. **Apple's shell,** 24: 16 against the package's tests (what is asked, how a no is said, the piece of the model that clearing and deleting share, what the page offers and what its question says) and 8 against the Mac app's tests of both presses (the page not offering it, either press doing the other's work, the question not asked, "yes" doing nothing, "no" doing it, the list staying, the press not passed on). **Android's shell,** 21, on the JVM: the model, what the page offers, and the question both presses share. (The WebKit adapter's part is held by its suite, and was not changed on purpose.)

## 8. What is not verified

- **What a page already loaded goes on doing** between the clearing and its being loaded again: a moment, in which it is the page it was.
- **A download coming in those logins:** it goes on (§3.3); what a server makes of a download whose cookie has gone was not tried.
- **An old WebView,** which clears cookies and stored values and leaves caches and workers until a profile is deleted: on such a device "cleared" is less than it says. The emulator's WebView clears all of it.
- **A real WebKit that takes long to clear:** the adapter gives it twenty seconds, and the core's own wait for a shell may be shorter; either way the page is told the data could not be cleared. Tried with the scripted engine only.
- **The question itself** is in no picture: the system draws it. Its words are read from the screen on Android's JVM.
- **A phone in the hand,** and an iPad.

## 9. Done checklist

- [ ] The owner's word on §6.
- [x] The core (step 1): contract 1.79.
- [x] WebKit and Android (step 2).
- [x] The shells (step 3).
- [x] The gate: every stage of `Tools/test.sh all` green, and `android-device`, on 2026-12-01: `lint`, `core` (1111, and the strings tool's 24), `unit` (605 on the Mac), `build`, the Mac's UI suite (90), `ios` (582 on the iPhone simulator), the iPhone's UI suite (79), `android` (712 and 43 on the JVM) and `android-device` (273 on the emulator). (Two runs, each stage once. The first passed every stage but the last: in the device suite one test that this change does not touch failed, a press on a tab of which only a sliver was in sight, [073](073-the-frame-a-link-is-in.md) §7. That test, and two like it, were made to scroll to a tab before pressing it; `lint`, `android` and `android-device` were then run on the commit with that put right, which differs from the one before in those three device tests alone, and passed.)
