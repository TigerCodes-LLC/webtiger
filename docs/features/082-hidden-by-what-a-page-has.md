# 082 — Hidden by what a page has (W4)

| | |
|---|---|
| **Status** | **Built, in the core and on Android: measured first (step 0, §5.1); the core (step 1, §5.2); Android (step 2, §5.3).** On Android a list's rules that hide for every site were not in force ([081](081-a-list-a-person-adds.md) D6): they are tens of thousands of selectors, of which a page has a handful, and putting them all in every document costs every document. Now a document says which classes and ids it has, as it comes to have them, and is answered with the rules that name one of those; what it has when a frame is drawn has been asked about first. A list a person adds does on Android what it does on WebKit, and the page of lists counts its lines so. The app's own test on an emulator adds the suite's list and sees the thing it hides on every site gone. The choices of §6 are recommendations, built on by the owner's word of 2026-11-24 (use what is suggested where something waits on a choice, and go on), and stay the owner's to change |
| **Phase** | W4 of [000](000-master-plan.md) §9: "page fixes". 000 §5.8: on Android "scripts at document start" |
| **Contract** | **1.70** (§4): `wt_guard_hides_having`, a function of the fast path's, which answers, for a page and the names it has, with what is hidden in it by those names. No message is new |
| **Builds on** | [080](080-what-a-rule-hides.md): what a rule hides, and on Android the script that asks as a document starts. [081](081-a-list-a-person-adds.md): a list a person adds, its §3.3 ("they wait for the blocker's own way with them") and its D6 |
| **Last updated** | 2026-11-30 |

## 1. User story

I added a filter list on my phone. On my Mac the same list hides the boxes it names on every site; on the phone those boxes are still there, and the page of lists says most of the list's lines are ones Guard "cannot use". I want the list to do on the phone what it does on the Mac.

## 2. What is in it, and what is not

**In:**

- **On Android, a list's rules that hide for every site are in force.** A rule that names a class or an id (`##.ad-banner`, `###sponsored`, `##.promo > a`) is given to a document that has an element of that class or id, when it comes to have one.
- **Rules with no class or id to find them by** (`##[data-ad-slot]`, `##a[href^="https://ads.example.com/"]`) are few in a list. They are given to every document, as a person's own rules for every site are (080), no more than two thousand of any one list (D3).
- **Exceptions and "not for these sites"** hold as they do for every rule that hides (080 §3.1).
- **The counts say so:** such a line is a rule in force on Android, and no longer one Guard cannot use there.

**Not in, each with where it goes:**

- **WebKit.** Nothing changes: the list WebKit holds has had these rules since 081.
- **A person's own rules.** They are few, are all given as the document starts, and are in the sheet before anything is drawn (080). That stays.
- **What is inside a shadow tree.** A document's sheet does not reach into one, and its classes are not asked about. (The same on WebKit, by another road: a list's selector does not cross into one either.)
- **Rules that read a page's text, change it, or run in it** (`:has-text(…)`, `+js(…)`): the rest of page fixes, and a decision of its own (081 D7).
- **A wall.** As in 080 §3.2: the sheet is the document's own, and a page that fights to show a thing shows it.

## 3. The rule

### 3.1 What a rule is found by

A selector that cannot match unless some element has a certain class, or a certain id, is **found by** that name. `.ad-banner` is found by the class `ad-banner`; so are `.ad-banner > img` and `.ad-banner:not(.kept)`; `div#sponsored.wide` by the id `sponsored`.

- The name is the first class or id in the selector that is outside every pair of brackets: not inside `:not(…)`, `:is(…)`, `:has(…)` or any other, where a name may be one the element must *not* have or one of several it may have; and not inside `[…]`, where it is no name at all.
- A selector that is several, with commas between (`.a, .b`), needs a name for each: it is found by any of them. If one of them has none, the whole is found by nothing.
- A name is read as CSS writes it: an escaped letter (`.ad\:top`) is the letter.
- **Capitals are not minded** in finding: a rule for `.Ad` is given to a page with an element of class `ad`. A page read in the old way ("quirks") matches such names without minding capitals, and one read in the new way does not; which it is, is the WebView's to know, and the WebView does the matching. So a rule may be given that matches nothing, and none is withheld that would match.
- **Found by nothing:** a selector with no such name. These are the rules given to every document (D3).

The blocker's library has such a reading of its own (the name a selector *begins* with), which this could have used. It is not used: it reads `.a, [data-ad]` as found by `a`, and so would miss the second half in a page with no `a`; and what Guard hides is already Guard's own to say (080 §3.4), with the library reading the line and no more.

### 3.2 What a document asks, and when

The script of 080 asks once, as the document starts: *what is hidden in this page?* It is answered, as now, with a person's own rules for the page, a list's rules for the page's site, and (new) a list's rules for every site that are found by nothing.

Then it watches the document being made. As elements arrive, or an element's class or id changes, it gathers the classes and ids it has not asked about before; and when a frame is next to be drawn it asks, before the frame is: *what is hidden in this page by these names?* The answer is selectors, which go into the same sheet, each by itself, as in 080.

- **A name is asked about once in a document.** The script keeps what it has asked; the core keeps nothing of any page.
- **Each element is looked at once,** as the document says it has arrived, wherever in the page it was put: of what arrives together, only the topmost is gone through, with all that is in it.
- **One question a frame, at most,** and none where nothing is new. What a page has when a frame is drawn has been asked about before that frame is drawn. A page nobody is looking at draws no frames, and asks when it is looked at.
- **Bounded** (D5): a name longer than 256 letters is not asked about, a question is no longer than sixteen thousand letters (a document with more to ask asks again at once), and a document asks about no more than 20,000 names. A page past that has what it was given until then, and is watched no more.
- **In every frame,** each for itself, saying whose page it is in, as in 080.
- **A document that draws no frames** (the app behind another, a page nobody is looking at) asks when it next draws one: until then nothing of it is seen. (A web view that is in no window draws frames all the same, as far as its page can tell: a tab out of sight asks as the tab in front does.)
- **The sheet is put back** where a page took the document's sheets away, with the next thing there is to hide. (It is still no wall: 080 §3.2.)

**What is hidden this way is not drawn first, as far as a script can see to it.** The question is asked as a frame is about to be drawn, for everything that had arrived by then, and its answer is in the sheet before the drawing. What a page adds after that, in the same frame's own work, is drawn once and hidden in the next. And where nobody answers, nothing is hidden (080).

### 3.3 In the core

`wt-guard`'s rules that hide (080 §3.4, 081 §5.2) keep a list's rules for every site apart from those asked about for every page, and are to keep them by the name each is found by. A question with names finds the rules by name, takes away those not for this page's site and those excepted there, and answers each selector once. No rule is gone through that was not found.

**Nothing a page says is kept or written down.** The names of a page's classes and ids are what a person was looking at: they come to the core in a call of the fast path's, are looked up, and are forgotten. They are in no message of the contract, no log and no error.

## 4. The contract

**1.70, as built:** `wt_guard_hides_having(core, web_view_id, page_url, page_url_len, names, names_len, out, out_cap, out_len)`, a function of the fast path's beside `wt_guard_hides` (1.67): the names a line each, a class written `.name` and an id `#name`, capitals not minded; the answer selectors, a line each, each once, in the order the rules were written; their length written whether they fitted or not, as the other's is. Nothing where Guard is off for the page, in a page that is nobody's, and on any error. Asked from any thread. On Android through JNI (`CoreLibrary.guardHidesHaving`), and `CoreClient.hiddenHaving(pageUrl, names, webViewId)`.

`wt_guard_hides` answers, besides what it did, with a list's rules for every site that are found by no name.

`GuardList.in_force` and `unused` (1.68) say on Android what is so now: no field changes.

## 5. In what order

0. **Measured first,** on the emulator, with made-up rules of the public lists' shapes (no public list is fetched: 064 D6): what one question costs a document (a call from a page's script to the app and back); how many questions a long page asks while it is read, and what gathering names costs it; what the core takes to answer; and how many of a list's rules are found by nothing, of the shapes lists have. If a question costs too much to ask as a page is read, they are asked less often, and D4 says so.
1. **The core:** the name a selector is found by; the rules kept by name; the answer for names; the counts; the fast path's function, through the C ABI and JNI.
2. **Android:** the script watches and asks; the adapter suite, with a page that comes to have a named thing after it has loaded; the app's own test, with the suite's list, whose rule for every site hides there at last.
3. **The gate.**

### 5.1 Step 0, as measured (2026-11-30)

On this Mac's Android emulator (the System WebView of its Android 16), with a probe run by hand and not kept: a web view by itself, the app's part played by the probe (a map of fifteen thousand four hundred names, which knows one in ten of the page's classes), pages made up for it. Each figure is the middle of nine loads, from the load being asked for to the second frame drawn after the page was read, so that what is done as a frame is drawn is in it. Frames are 16.7 ms apart: less than that does not show.

**A question** (a call from a page's script to the app and back, with twenty names): 0.10 to 0.13 ms; one that carries nothing, 0.12 ms. The names are not what it costs.

| | nothing put in | every selector of the list put in (15,400) | asked by names, once a frame |
|---|---|---|---|
| A page of 3,000 elements, read at once (133 KB) | 72 ms | 71 ms | 71 ms, one question of 1,546 names |
| A page of 12,000 elements, read at once (546 KB) | 100 ms | 99 ms | 119 ms, one question of 5,046 names |
| A page that comes to have 3,000 elements in thirty batches | 186 ms | 201 ms | 187 ms, three questions |
| A frame's worth: 40 elements | 55 ms | 72 ms | 54 ms, one question of 75 names |

Timed instead to the end of reading the page (no frame waited for), which shows work a frame's wait hides: putting every selector in adds 8 to 10 ms to each of these; asking by names adds 7 to 10 ms to the page of 3,000, 26 to 30 ms to the page of 12,000, and 2 to 4 ms to the frame's worth.

(The script in the table went through some elements more than once: what arrived together was gone through whole for each of its parts. Going through each once, as §3.2 has it, was measured to the end of reading only: 38 ms where the other took 42 on the page of 3,000, and 72 for 76 on the page of 12,000. A little less; most of the cost is in being told of each element at all.)

**What follows.** Asking by names costs a page by its size and not by the list's: nothing that shows in a page of ordinary length, a page that grows, or a frame, and a frame's time more in a very long page read at once. Putting every selector in costs every document the same, the smallest frame included (a frame later, here), and more for every list added. A page has frames by the dozen and is seldom twelve thousand elements long. So D1 stands, and D4 is as §3.2 now says: one question as a frame is to be drawn.

**Two other ways were measured, and are not taken.** Asking at once as elements arrive, and not as a frame is to be drawn: no sooner on the screen, and thirteen questions for the page that grew where once a frame asked three. And not going through what was told of at all, but through the document's own list of its elements from where it was last left, which is in the order they are written: 107 ms on the long page, 7 ms more than nothing, which is what being told costs by itself (an observer that is told of everything and does nothing: 108 ms). It is cheaper, and it is wrong for a thing put in the place of another before the place the list was left at, which is how a page fills a space it kept for an advertisement; finding those needs what was told of after all.

**What the core takes to answer** (measured once it was built, on this Mac, an optimised build; fifteen thousand rules found by name, one in ten of the names asked being a rule's): 5 µs for 75 names, 87 µs for 1,546, and 257 µs for 5,046. The blocker is made of those fifteen thousand in 6 ms.

**Not measured:** how many of a list's rules are found by nothing (no public list is read: §8); a phone.

### 5.2 Step 1, as built

**The names a selector is found by** (`wt-guard`, `hiding.rs`: `found_by`), as §3.1 says, read by Guard itself. **The rules:** a list's rules for every site are kept by the number of each name they are found by, in the order of the numbers; those found by nothing are kept with what is asked about for every page, two thousand of a list at most (`MOST_FOUND_BY_NOTHING`), counted from nothing at each list. **The answer:** `Guard::hides_having(page, names)`; with `Guard::hides(page)`, all that is hidden in a document that has those names. **The counts** (`RuleCount::of_a_list`): where each page is asked, a list's rule for every site is in force, but for those found by nothing past the two thousandth. **The fast path:** `wt_guard_hides_having`, through the registry (Guard's switches are heeded as for `wt_guard_hides`), the C header, and JNI.

**What the tests hold** (`wt-guard`: `tests/having.rs`, 9, and one that measures and is not run; a table in `hiding.rs`, 1; `tests/lists.rs`, its claims brought up to date. `wt-ffi`: 1 more, and the test of a list in force asks by names too): a selector is found by the first class or id outside every bracket (twenty-one selectors: what must not be had, what is one of several, what is in quotes with a bracket, a name or an escaped quote in it, an escaped dot); one with no such name is found by nothing and is for every document (nine); a name is read as CSS writes it, and capitals are not minded, in the rule or in what a page says; only a list's rules for every site are found by what a page has (a person's own, and a list's for the page's site, are given whatever it has); exceptions and the sites a rule is not for hold, whoever's the exception is; what is found is said in the order written, each once, whatever order the names are asked in; what is no name, and what is no page, find nothing; no more of one list's rules found by nothing are given than two thousand, the next list has its own, and the count says so for each kind of engine; rules are found by name among fifty thousand without going through them. And the names as they are read whatever a selector is (thirty-one, with what is no selector at all). Through the C ABI: what a list hides by name is answered from the next question after it arrives, under a person's exception, with the list turned off and on, with Guard off everywhere, after a start, and when the list is taken away; and the question fails with nothing hidden (what is not text, no core, no room, nowhere to write).

**Broken on purpose** (2026-11-30): 55 changes; every one fails a test now. Three did not at first: single quotes not minded and square brackets not minded (the blocker's library writes a selector out again with double quotes, and what is in square brackets is quoted or is a name with no dot in it, so no rule of a list could show either: the table of what is read "whatever it is" holds them now), and two selectors run together in one answer through the C ABI (every answer a test asked for had one). Before that, two lines were taken out for doing nothing a test could see: a check that a rule found by a name's number is found by that name (two names with one number would give a page a rule that matches nothing in it), and a check that a line asked about begins like a name (one that does not is no rule's).

### 5.3 Step 2, as built

**The script** (`HiddenParts.kt`), as §3.2 says: the question as a document starts, as before; then it is told of what arrives and of a class or an id that changes, looks at each element once (of what arrives together only the topmost is gone through, with all that is in it; a class attribute seen before is not read again), and asks as a frame is about to be drawn. The adapter passes the question to the core (`Page.Host.hiddenHaving`, `CoreClient.hiddenHaving`). The test site has a page that comes to have things after it has loaded (`/grows`).

**What the tests hold.** On the JVM (`HiddenPartsTest`, 3 more: the question about names is answered with what is said of the page and the names; what is no question is not asked, to the letter of the longest that is; the script has its watching and its bounds in it, a suite's where it asks for them. `NativeCoreTest`, 1 more, the real core through JNI with a list that arrives as a shell would say: what a page's names hide, for more than the first room holds, in a page that is nobody's, with Guard off, from a core that has stopped). On the emulator, the adapter suite (`SystemWebViewHiddenPartsTest`, 5 more, the core's part played by the test): a document asks about every class and id it comes to have, each once, in the order they came, what was there when it was read and what a script added and renamed after, and what the core says they hide is hidden two frames on; a frame's document asks for the page the tab shows, another site's frame and the page's own; a document asks within the bounds a question has (a suite's own: names past the most, a name a letter too long, questions cut where they must be), in a web view that is in no window; what arrives between two frames is one question, however many times the document says something has; and a sheet a page took away is put back with the next thing to hide. In the app (`AppGuardListsTest`, the same 1): the suite's list, added on the page of lists, says three rules in force and none unused, and the box it hides on every site is gone from the page that comes to have things.


**Broken on purpose** (2026-11-30): 34 changes, 11 held by the JVM's tests and 23, to the script, by the adapter suite's on the emulator; every one fails a test now. Two did not at first, and one showed a line that was for nothing. A name one letter longer than a name may be was asked about (the suite's long name was long by far): a name of twelve letters and one of thirteen are both in the test now. A question asked at every change, and not once a frame, passed (no page of the suite's changed more than once between two frames): one does now. And the script asked "a moment later" in a document that draws no frames, which no test could make matter: a web view in no window draws frames as far as its page can tell, and a document that truly draws none is seen by nobody until it does; the line is taken out. Two lines of the script cannot fail a test, and are left: §8.

## 6. Decisions

**All of these are recommendations.** The first column is the recommendation.

| # | Recommendation | Why | Other ways |
|---|---|---|---|
| D1 | A list's rules for every site are given to a document by the classes and ids it has, asked for as it comes to have them | It is the way such lists are meant to be used: a page has a handful of the names a list knows | All of them in every document (081 measured ten milliseconds for fifteen thousand on the emulator, in each frame). Or none on Android, as now |
| D2 | A selector is found by the first class or id outside every bracket; with commas, by one for each part, or by nothing | A page with none of a rule's names cannot have what it names, so nothing is missed | The library's reading (the name a selector begins with): less to write, and wrong for a selector that is several |
| D3 | Rules found by nothing are given to every document, no more than two thousand of any one list; the rest are left out, and counted so | They are few in a list, and a document can take that many for about a millisecond here; a bound keeps a list of nothing but such rules from costing every page. Each list's own, so that what the page of lists says of a list is so whatever other lists there are | No bound. Or none of them. Or two thousand between all the lists: a tighter bound, and a list's count that depends on the lists before it |
| D4 | A document gathers names as elements arrive, and asks once as each frame is about to be drawn, where there is anything new | What a page has when it is drawn has been asked about first; and a question is a tenth of a millisecond here, so one a frame is nothing | At once, as elements arrive: no sooner on the screen, and a question for every batch. Or once, when the page has been read: simpler, and every named thing shows first |
| D5 | A name is no longer than 256 letters, a question no longer than sixteen thousand, and a document asks about no more than 20,000 names | Pages made by machines have names without end; a list's names are short | No bounds |
| D6 | Nothing of a page's names is kept, logged, or in a message | They are what a person was looking at | — |

## 7. Tests

With each step: §5.1 (what was measured), §5.2 (the core), §5.3 (Android). The counts of every suite, as the gate last ran them, are in [001](001-foundations.md).

## 8. What is not verified

- **A thing that arrives as a frame is drawn.** What a page adds in a frame's own work, after the question of that frame, is drawn once before it is hidden: said in §3.2, and seen by no test (the suite's page waits two frames before it looks).
- **A page that fights.** A sheet taken away is put back with the next answer, and that is tested; a page that takes it away at every frame, or that says more loudly that a thing is drawn, shows the thing.
- **Two lines of the script that no test can show:** a class attribute seen before is not read again, and of what arrives together only the topmost is gone through. Both are for what a page costs, which §5.1 measured, and neither changes what is asked.
- **The public lists' own shapes.** How many of a real list's rules are found by nothing, and whether D2's reading finds every rule a real list has, cannot be seen until a list may be read (064 D6): step 0 is of made-up rules.
- **A phone.** As ever, this Mac's emulator is what there is.

## 9. Done checklist

- [ ] The owner's word on §6.
- [x] Measured first (step 0): §5.1.
- [x] The core (step 1): contract 1.70.
- [x] Android (step 2): on the JVM and on an emulator.
- [x] The gate: every stage of `Tools/test.sh all` green, and `android-device`, on 2026-11-30: `lint`, `core` (1021, and the strings tool's 24), `unit` (548 on the Mac), `build`, the Mac's UI suite (83), `ios` (529 on the iPhone simulator), the iPhone's UI suite (72), `android` (633 and 43 on the JVM) and `android-device` (266 on the emulator).
