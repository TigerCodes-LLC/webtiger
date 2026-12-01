# 088 — Deleting a Space (W2, after 024)

| | |
|---|---|
| **Status** | **Built, on every system that is built here.** A person deletes the Space a window shows from the page that edits it, after a question that says what goes. The core deletes the Space with everything that is its own, shows each window that showed it another, closes its pages, and, where no other Space has its logins, deletes what the store keeps by them and asks the shell to delete the engine's store; a store an engine would not delete is asked for again at each start until it has gone (contract 1.78; the store's version 22). The WebKit adapter deletes a login set's store when asked. Android's removes what the login set's pages stored at once, and deletes its profile when the core asks again at the next start: the WebView lets no profile go in a run that has used it. Tested in the core with the scripted shell; in both adapters' suites; in each shell against a scripted core and in pictures; in the Mac's and the iPhone simulator's apps with the real core and the real engine; on Android through the real core on the JVM, and by hand on the emulator (§7). |
| **Phase** | W2 of [000](000-master-plan.md) §9; what [024](024-several-spaces.md) §2 put off ("Deleting a Space, with what becomes of its tabs and its logins"), and 000 §5.5's `LoginSets` host service, of which this builds the deleting |
| **Contract** | **1.78** (§4): a Space deleted; and the shell asked to delete an engine's store for a login set. The store is at version 22: the login sets whose stores the engines have still to delete |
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
4. **A store that would not go** (an engine that refuses, a shell that does not answer, a quit in between) stays on the list: at the next start, before any page is made, the core asks again, once in that run. A login set on the list is never given to a new Space, and no page is ever made in it.

So the Space is gone when the request is answered, whatever becomes of step 3, which the answer does not wait for; and what an engine kept is deleted then, or at a later start, and is reachable by nothing in between.

### 3.5 What is refused

`space.unknown`; `space.only` (it is the only one). Nothing has changed.

### 3.6 A Space's number

A Space's number is never another's, those that were deleted among them: a shell that still holds the number of a Space that went (a page left open, a request on its way) names nothing with it, and never a Space made since.

### 3.7 The command and the question (step 4)

**Where.** On the page that edits the Space the window shows (the list of Spaces, "Edit…"): "Delete Space…", under that page's own buttons. So a person deletes the Space they are looking at, and sees what goes before it does. It is not there for the only Space; and a private window has no such page.

**The question,** asked the way the app asks before history is forgotten and an Archive is cleared: "Delete “Work”?", and under it what goes. Where the Space's logins are its own: "Its tabs, Sites, Groups and Archive will be deleted, with its history and everything you are signed in to in it. This can’t be undone." Where another Space has them: "Its tabs, Sites, Groups and Archive will be deleted. Its history and logins are another Space’s too, and stay. This can’t be undone." The choices are "Delete Space" and "Cancel".

**After.** The list closes, and the window shows the Space the core says it shows now. Refused (the others went meanwhile, from another window), the page stays, with the core's reason in words.

## 4. The contract

**1.78, as built:**

- **`DeleteSpace { space_id }`** → `Ack`, or a code of §3.5. `QuerySpaces` then lists it no longer, and the snapshot of each window that showed it says the Space it shows now.
- **Host request `LoginSetDelete { login_set }`** → `Ack` when nothing of the engine's store is left, or there never was one; `login_set.kept` when it could not be deleted (a web view still uses it, or the engine would not); `login_set.unknown` for what names no login set, or a private window's, which is never asked for. The first of the `LoginSets` host service (000 §5.5).
- `SpacesPage` already says which Spaces share logins (`SpaceSummary.logins`): a shell knows from it what to say on the page that asks.

## 5. In what order

1. **The core:** the store's deleting; the list of stores to delete; the request; the host request, with the scripted engine; a start that asks again. *Built.*
2. **WebKit:** the host request, on the adapter's own deleting of a login set (which was there, and tested); the adapter suite. *Built, with step 1: the Apple shell answers every host request there is, by name, and does not build without an answer to a new one.*
3. **Android:** the same with the WebView's profiles; on a device. *Built.*
4. **The shells:** "Delete Space…" on a Space's page, and the page that asks. *Built.*
5. **The gate,** after each.

### 5.1 Steps 1 and 2, as built

**The store** (`wt-store`, `space_gone.rs`; version 22). `delete_space` deletes, in one writing: the states the Space's saved tabs sleep on (and their pictures), its saved tabs, Groups, line of things to undo, Archive and link rules, the settings the core names (what it keeps of a Space by a setting: Guard's switch for it), and the Space. Where no other Space has its login set: everything kept by that login set (visits, with what the index of them had; the list of downloads; zoom, permissions and Guard's switches by site; icons), the login set, and a row in `login_set_gone`, the list of §3.4. It says what became of it: no such Space, the only Space, or gone, and with which login set. After it the store's files are made to hold no trace, as after a visit is forgotten. `login_sets_gone` reads the list; `login_set_deleted` takes one off it.

**A Space's number** (§3.6). The largest number any Space has had is kept in a setting when a Space is deleted, and a new Space, made by a person or of an imported file, has one more than the larger of that and the largest there is. (The table's own numbering would give the number of the last Space again once that one was deleted.)

**The model** (`wt-app`, `model.rs`). `deletable` says whether a Space may go, and whether its logins are its own. `delete_space` shows each window that shows it the Space before it (the one after, for the first), by the same path as a switch; takes its row out of every window and its tabs out of the model, saying which web views they had and which kept states are wanted no longer; and lets go of what is kept by Space (what the session has of it, its Groups, its count of closed tabs, its time, Guard's switch) and, where the logins are its own, by login set (Guard's switches by site, the certificates gone on past, the hosts gone on to in the clear, icons, the count of downloads). A window opened later opens with a Space there is.

**The request** (`wt-app`, `space_gone.rs`), in this order: the model says whether it may; a download still coming in logins that go is stopped, which asks the shell to cancel it; the store deletes, all or nothing, and what it refuses is refused with nothing changed; the model lets go; the states its tabs were kept by, which hold the pages each had gone back through, are forgotten for good, from the store's files too (the store deleted those the session named; a tab of another window's is named by none); the shell is asked to destroy each web view, and then, where the logins went, to delete the store (the shell has them in that order, and an engine deletes no store a web view still uses); the Space the windows now show is tidied and its tab in front woken, as after a switch; a download that waited, in a tab of the Space, for the person to say whether its site may download has nobody to ask, and is dropped. The answer waits for the web views and the waking, as closing a window and switching do, and **not** for the engine's store: when the shell says that is gone, the login set is taken off the list, by itself.

**A start** asks for what is still on the list as the first window is opened, before that window's page is made, and once in a run.

**The scripted engine** (`wt-testkit`) deletes a login set's store unless a web view of it is left, or a test says it keeps them; and says which it was asked for, in order.

**WebKit** (`WTWebKit`, `WebKitEngine.swift`). `LoginSetDelete` is answered by the adapter's own deleting of a login set: refused while a web view uses it; the store cleared while it is still held (WebKit gives what a released store had in memory to one made anew for the same login set, for a moment); and then removed. In memory, as fake mode keeps it, clearing is all there is. A private window's login set, and what names none, are refused.

### 5.2 Step 3, as built

**The platform's rule** was pinned before this (003 §5.2, and a test of the device suite): a WebView profile that a run has used, or so much as asked for, cannot be deleted until the process ends; and one is deleted only before any web view is made. A private window's login set already lives by it (037): cleared when its last page goes, deleted at the next start.

**Android's adapter** (`SystemWebViewEngine.kt`, `WebViewPage.kt`) answers `LoginSetDelete` so: kept, while a page still uses the login set. Otherwise the WebView is asked to delete the profile. Where it does, or there never was one, the answer is `Ack`. Where it will not, which is in any run that has used the login set, what its pages stored is removed at once (cookies, and everything a site stored, as far as this device's WebView removes it while it runs: 003 §5.2), and the answer is `login_set.kept`: so the core keeps the login set on its list, and asks again as the next run's first window is opened, before any web view is made, when the profile goes. A private window's login set, one this adapter made as a private window's, and what is not a login set's name (the WebView's own profile has a name too) are refused, and the device is asked nothing.

So on Android the list of §3.4 is not for failures only: every login set that goes is on it until the next start.

### 5.3 Step 4, as built

**The words** (`Localization/strings.json`): the press ("Delete Space…"), the question ("Delete “Work”?"), its two sentences of what goes, its two choices; and, for what the core refuses, `error.space.only` ("The only Space can’t be deleted.") and `error.space.delete_failed`.

**Apple's shell** (`WTUI`). `BrowserModel.deleteSpace()` asks the core to delete the Space the window shows: never before the core has said which that is, and never of a private window's row. `SpaceDeleting.swift` is the press and its question, asked as the app asks before history is forgotten (a `confirmationDialog`); and `offer(for:among:)`, which says from the Spaces the core listed whether the page offers it at all (not for the only Space, nor one the list has not) and whether another Space has the logins. The page that edits a Space (`Spaces.swift`) has the press under its own buttons; answered yes and done, the list closes, and the window shows what the core's snapshot says. On a phone the system draws the question with no "Cancel": it is put away by a press beside it.

**Android's shell** (`ui/SpaceDeleting.kt`, `BrowserModel.deleteSpace`, `Spaces.kt`): the same, the question an `AlertDialog` with both choices.

**A refusal** is said on the page, which stays: in the core's own words where the code is one the core says of a deleting (`space.only`, `space.unknown`), and otherwise as a Space that could not be deleted. (The page's words for a code it has none for are those of a Space that could not be changed, which is not what was asked.)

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
| D8 | A Space's number is never used again | A page left open, or a request on its way, that names a Space that went must name nothing: never a Space made since | Leave it to the table, which gives the last number again |
| D9 | The answer does not wait for the engine's store to be deleted | WebKit has been seen to take many seconds to clear a store; the Space is gone already | Wait: a person looking at a page that does not close |
| D10 | A store that would not go is asked for once at each start, not again in the same run | An engine that refused a moment ago refuses still | Try again every so often |
| D11 | "Delete Space…" is on the page that edits the Space the window shows | A person deletes what they are looking at, by its name, where its other settings are | A press on every row of the list: a Space deleted without being looked at; or a command of the command bar |
| D12 | The question is the app's usual one (a title, what goes, two choices), not a page of its own | It is how the app asks before history is forgotten; and one sentence says what goes | A page with the Space's tabs and Sites counted: more to read before the same two choices |
| D13 | The question says whether the logins go or stay, and names no other Space | That is what a person must know; which Space shares them is on the list they came from | Name the Spaces that share them |

## 7. Tests

**The store** (`wt-store`, 8): a Space goes with one of everything that is kept by Space and by login set, and another Space keeps its own, to the row; logins another Space has stay, with everything kept by them, until the last Space that has them goes; the only Space and one that is not there are not deleted, and the app's own Space can be while there is another; a login set that went is on the list until it is taken off, and taking off one that is not on it does nothing; a deleted Space's number is never another's, whether the last or one in the middle went, and a store told to show a Space that went shows none; the Spaces made of an imported file have numbers no Space has had; a Space made later is listed after the others still; and, with a store on disk, nothing of a Space that went is left in the store's files: a host that its tab, its Archive, its rule and its logins' visit, sites, icon and download all named is in none of them (which fails where the files are not gone over after the deleting).

**The core, through the contract** (`wt-app`, `tests/space_gone.rs`, 11, and 1 in `tests/put_away.rs`, against the scripted engine): a Space goes with its pages and its logins, and the window shows the one before it, as that one was left: its web views are destroyed, then the store deleted, in that order, and no other page is touched; the first of the list gone, the window shows the one after. The only Space, and one that is not there, are refused with nothing changed and nothing asked of the shell: a download that is coming in the only Space's logins comes still. Logins that another Space has stay, with their history and that Space's page, until the last Space that has them goes. Every window lets go of it: the one that showed it, and one that had only been shown it. A window opened after the Space the last window showed has gone opens with another. What is kept of a Space goes with it: its link rule is no rule, and an address it meant opens where the window is; whoever answers for Guard is told of neither its switch nor its logins' sites; and the Space made next has a number no Space has had. A download still coming in logins that go is stopped, before the store is deleted; one in logins that stay is not, and is on their list still; and one that waited for the person's answer in a tab of the Space is dropped with the tab. After a quit a deleted Space is gone with everything of its, nothing of it is loaded, and the setting the store kept Guard's switch for it by is gone. While the app still runs, the store's files name no page of the Space's: not its history, not its tabs, and not the pages a tab of a second window had gone back through (which is what first failed, and why its kept states are forgotten at once). The Space a window comes to show has its tab in front woken where it slept; and, where it was away with tabs past its time, shows with those tidied already (`put_away.rs`). A store an engine would not delete leaves the Space gone all the same, is asked for again at the next start before any page is made, once in that run, and after the start at which the engine deletes it, no more.

**The WebKit adapter** (`WebKitWebDataTests`, 1 more; on the Mac and the iPhone simulator): asked by the host request, with what pages keep in memory and on disk: not while a web view uses the login set, when the core is told it is kept and who was signed in still is; once the web view has gone, deleted, and a web view made in it afterwards finds nobody signed in; deleted again, and one that never had a store, are gone; what names no login set and a private window's are refused.

**Broken on purpose** (2026-12-01): 66 changes to the core's part, each of which fails a test. The store, 36: which Space may go (3); what goes with a Space, a table at a time, and what must not (10); its logins, a table at a time, when they go and when they stay, the list they are put on, and the files gone over (13); the list read and taken from (4); a Space's number, kept and used, for a Space a person makes and one made of a file (6). The model, 14: which Space may go and whose its logins are, which Space a window comes to show, every window letting go, the web views said, the kept states dropped, what Guard is told. The request and a start, 16: downloads stopped and left, the setting, the store asked, the kept states forgotten at once, the engine's store asked for and in its order, the Space shown now tidied and woken, and the list asked for once at a start and taken from only when the shell says so. (What no test can tell is in §8, and was not changed.) **Android's answer:** 13 changes to the adapter's part, each of which fails a test on the JVM: which login sets are not deleted so, the page that still uses one, the device asked, and its answer said. What the device then does (the WebView asked to delete the profile, and what the pages stored removed where it will not) was not changed and run on a device: the device test holds it as it is.

**Android's adapter** (`SystemWebViewEngineTest`, 2 more, on the JVM, against a device that is scripted): a login set's store is not deleted while a page uses it, and the device is not asked; with its last page gone the device is asked, for that login set, and its answer is the answer: gone, or kept. What names no login set (nothing, the WebView's own profile's name, a name in capitals), a login set the core says is a private window's, and one the adapter made as one, are refused with the device asked nothing. **On the emulator** (`SystemWebViewIsolationTest`, 1 more, the real WebView): signed in with a cookie and a stored value; not deleted while its web view is there, and still signed in; its web view gone, the core is told the store is kept, the jar empties, and a web view made in it afterwards finds no cookie, no stored value and no database; one no web view ever used is gone, and has no profile; a private window's and the WebView's own profile's name are refused, and that profile is there still.

**Apple's shell** (`SpaceDeletingTests`, 5, against a scripted core, on the Mac and the iPhone simulator): the Space the window shows is the one deleted; a refusal is said however the core says no (an error answered, an error thrown, an answer that is neither), with the core's code where it is one of a deleting's and as a deleting that failed otherwise, and a deleting that is then done says nothing of before; nothing is asked before the core has said which Space, nor of a private window; the page offers it for a Space that is not the only one (of two, of three; not of one, of none, nor of a Space the list has not) and says whether its logins stay; the question's two sentences, its title and the refusals' words. **In the apps** (`SpaceTests`, 1 more, on the Mac and the iPhone simulator, with the real core and real WebKit): a Space is made and given a page; its edit page offers "Delete Space…", and Apple's accessibility audit passes over it; asked and answered no, nothing has gone; asked and answered yes, the list closes and the window shows the Space before it, with its page as it was; the list has the Space no more; and the only Space that is left is not offered to be deleted. **Android's shell** (`SpaceDeletingTest`, 6, on the JVM, against a scripted core): the same in the page as it is drawn, with the question's words read from the screen for logins that stay and logins that go, "Cancel" asking nothing of the core, and a refusal said in words with the page left open. **Android through the real core** (`ThroughTheCoreTest`, 1 more, on the JVM): a Space deleted from the window's model is gone from the core's list, the window shows the one before it, its page is closed, and the adapter is asked, once, to delete its login set; the only Space that is left is refused by the core's code; and the Space made next has a larger number. **The pictures** of the page that edits a Space were taken again on the three systems, and looked at: the press is under the page's buttons, and fits a phone's page. (The pictures there were had not failed: so small a thing is inside what two pictures may differ by. They were taken again all the same.)

**By hand on the emulator** (2026-12-01; the app on its own empty data, kept on disk as a person's is, and the emulator cut off from every network). A Space, "Work", was made, and given a page of an address on the device itself, which made the WebView a profile for it: a second folder beside the WebView's own. On the page that edits Work, "Delete Space…" asked "Delete “Work”?" with the sentence for logins that go, and "Cancel" and "Delete Space". Answered yes: the window showed Home, and the list had Home alone; the profile's folder was there still, as the WebView requires in a run that has used it. The app was ended and started again: **the profile's folder was gone**, with no page made. So what §5.2 says of Android was seen whole on a device: cleared at once, said to be kept, asked for again at the start, and deleted then.

**The shells, broken on purpose** (2026-12-01). **Apple's:** 25 changes, each of which fails a test: 19 against the package's tests (which Space is deleted and when nothing is asked; what each of the core's answers is taken for; which codes are said in their own words; what the page offers, and whose logins are said to stay; the question's two sentences) and 6 against the Mac app's test (the page not offering it, the question not asked, "yes" doing nothing, "no" deleting, the list staying, the press not passed on). Four of the 19 did not compile as first written, and were written again. **Android's:** 23 changes, each of which fails a test on the JVM, two of them only after the tests were added to: a refusal still held by the model after a later deleting was done, and the question left up after "yes" where the core then refuses.

## 8. What is not verified

- **The question itself** is in no picture: the system draws it. Its words are read from the screen on Android's JVM; on Apple's systems the app's test finds its "Delete Space" choice and presses it, and does not read its sentences.
- **An iPad,** and a Mac window with its tabs down the side: the list of Spaces is the same sheet there, and was not tried.
- **On Android, the profile going at the next start** is in no test that runs by itself: a device test cannot end the process and start it again, and may not make a Space (the suite's tests share one core, and one of them counts on the numbers its own Spaces have). It was seen by hand on the emulator (§7), once; and its parts are tested apart: that the adapter asks the WebView to delete the profile, and says gone where it has (on the JVM); that a profile no run has used goes (the device suite, of a private window's, 037); and that the core asks before any web view is made (the core's suite).
- **A phone in the hand.** What ran on the iPhone simulator and on the Android emulator is not thereby tested on a phone.
- **An old WebView,** which clears cookies and stored values while it runs and leaves caches and workers until the profile is deleted (003 §5.2): between the deleting of a Space and the next start, those are on the device still, in a profile no page is made in.
- **A real WebKit that takes long to clear a store.** The adapter gives WebKit twenty seconds; the core's wait for a shell is its own. A clear that outlasts either leaves the login set on the list, and the next start asks again: tried with the scripted engine, not with a slow WebKit.
- **What the model lets go of that nothing asks for again:** what the session has of the Space, its Groups, what an import left for it, its count of closed tabs and its time; and, of logins that went, the certificates gone on past, the hosts gone on to in the clear, the icons' numbers, the count of downloads, and which tab each web view was. No test can tell whether these were let go of, since nothing names a Space or a login set that went, and no number of either is used again. They are memory, and not what is kept.
- **Traces in the engine's files.** The store's own files are looked at (§7). What WebKit leaves on disk after it has removed a store was not: the adapter's suite asks a page of the site who is signed in, and does not read WebKit's folders.

## 9. Done checklist

- [ ] The owner's word on §6.
- [x] The core (step 1): contract 1.78, the store's version 22.
- [x] WebKit (step 2).
- [x] Android (step 3).
- [x] The shells (step 4).
- [x] The gate over the core and the adapters (steps 1 to 3): every stage of `Tools/test.sh all` green, and `android-device`, on 2026-12-01: `lint`, `core` (1106, and the strings tool's 24), `unit` (594 on the Mac), `build`, the Mac's UI suite (88), `ios` (571 on the iPhone simulator), the iPhone's UI suite (77), `android` (697 and 43 on the JVM) and `android-device` (272 on the emulator). (It took three runs, and each stop is accounted for. The first, on these three steps, stopped at the Mac's UI suite on a test of Guard's panel: the panel moved by itself under a press, which is mended, [078](078-the-guard-mark-and-its-panel.md) §7, and that test has passed since. The second, with that mended, passed `lint`, `core`, `unit` and `build` and stopped at the Mac's UI suite again, on another test: as it typed an address, a menu of another application's opened on the screen over the app's window and took the keyboard, [007](007-outside-links.md) §8. Nothing was changed; the gate was taken up from the Mac's UI suite on the same commit, and every stage from there passed. The counts are those two runs', each stage once.)
- [x] The gate, over the whole: every stage of `Tools/test.sh all` green, and `android-device`, on 2026-12-01: `lint`, `core` (1106, and the strings tool's 24), `unit` (599 on the Mac), `build`, the Mac's UI suite (89), `ios` (576 on the iPhone simulator), the iPhone's UI suite (78), `android` (704 and 43 on the JVM) and `android-device` (272 on the emulator).
