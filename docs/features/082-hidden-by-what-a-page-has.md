# 082 — Hidden by what a page has (W4)

| | |
|---|---|
| **Status** | **Designed, and measured first (step 0, §5.1); nothing is built.** On Android a list's rules that hide for every site are not in force ([081](081-a-list-a-person-adds.md) D6): they are tens of thousands of selectors, of which a page has a handful, and putting them all in every document costs every document. This is the way they were left waiting for: a document says which classes and ids it has, as it comes to have them, and is answered with the rules that name one of those. The choices of §6 are recommendations, to be built on by the owner's word of 2026-11-24 (use what is suggested where something waits on a choice, and go on), and stay the owner's to change |
| **Phase** | W4 of [000](000-master-plan.md) §9: "page fixes". 000 §5.8: on Android "scripts at document start" |
| **Contract** | **1.70, to come** (§4): one function of the fast path's, which answers, for a page and the names it has, with what is hidden in it by those names. No message is new |
| **Builds on** | [080](080-what-a-rule-hides.md): what a rule hides, and on Android the script that asks as a document starts. [081](081-a-list-a-person-adds.md): a list a person adds, its §3.3 ("they wait for the blocker's own way with them") and its D6 |
| **Last updated** | 2026-11-30 |

## 1. User story

I added a filter list on my phone. On my Mac the same list hides the boxes it names on every site; on the phone those boxes are still there, and the page of lists says most of the list's lines are ones Guard "cannot use". I want the list to do on the phone what it does on the Mac.

## 2. What is in it, and what is not

**In:**

- **On Android, a list's rules that hide for every site are in force.** A rule that names a class or an id (`##.ad-banner`, `###sponsored`, `##.promo > a`) is given to a document that has an element of that class or id, when it comes to have one.
- **Rules with no class or id to find them by** (`##[data-ad-slot]`, `##a[href^="https://ads.example.com/"]`) are few in a list. They are given to every document, as a person's own rules for every site are (080), up to a bound (D3).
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
- **Bounded** (D5): a name longer than 256 letters is not asked about, a question is no longer than 64 KB, and a document asks about no more than 20,000 names. A page past that has what it was given until then.
- **In every frame,** each for itself, saying whose page it is in, as in 080.

**What is hidden this way is not drawn first, as far as a script can see to it.** The question is asked as a frame is about to be drawn, for everything that had arrived by then, and its answer is in the sheet before the drawing. What a page adds after that, in the same frame's own work, is drawn once and hidden in the next. And where nobody answers, nothing is hidden (080).

### 3.3 In the core

`wt-guard`'s rules that hide (080 §3.4, 081 §5.2) keep a list's rules for every site apart from those asked about for every page, and are to keep them by the name each is found by. A question with names finds the rules by name, takes away those not for this page's site and those excepted there, and answers each selector once. No rule is gone through that was not found.

**Nothing a page says is kept or written down.** The names of a page's classes and ids are what a person was looking at: they come to the core in a call of the fast path's, are looked up, and are forgotten. They are in no message of the contract, no log and no error.

## 4. The contract

**To come, as 1.70:** `wt_guard_hides_having(core, web_view_id, page_url, names, out…)`, a function of the fast path's beside `wt_guard_hides` (1.67): the names a line each, a class written `.name` and an id `#name`; the answer selectors, a line each. Asked from any thread, as the other is. On Android through JNI, and `CoreClient.hiddenHaving(pageUrl, names, webViewId)`.

`GuardList.in_force` and `unused` (1.68) say on Android what is so then: no field changes.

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

**Not measured:** what the core takes to answer (there is nothing to ask yet: step 1); how many of a list's rules are found by nothing (no public list is read: §8); a phone.

## 6. Decisions

**All of these are recommendations.** The first column is the recommendation.

| # | Recommendation | Why | Other ways |
|---|---|---|---|
| D1 | A list's rules for every site are given to a document by the classes and ids it has, asked for as it comes to have them | It is the way such lists are meant to be used: a page has a handful of the names a list knows | All of them in every document (081 measured ten milliseconds for fifteen thousand on the emulator, in each frame). Or none on Android, as now |
| D2 | A selector is found by the first class or id outside every bracket; with commas, by one for each part, or by nothing | A page with none of a rule's names cannot have what it names, so nothing is missed | The library's reading (the name a selector begins with): less to write, and wrong for a selector that is several |
| D3 | Rules found by nothing are given to every document, no more than two thousand of them; the rest are left out, and counted so | They are few in a list, and a document can take that many for about a millisecond here; a bound keeps a list of nothing but such rules from costing every page | No bound. Or none of them |
| D4 | A document gathers names as elements arrive, and asks once as each frame is about to be drawn, where there is anything new | What a page has when it is drawn has been asked about first; and a question is a tenth of a millisecond here, so one a frame is nothing | At once, as elements arrive: no sooner on the screen, and a question for every batch. Or once, when the page has been read: simpler, and every named thing shows first |
| D5 | A name is no longer than 256 letters, a question no longer than 64 KB, and a document asks about no more than 20,000 names | Pages made by machines have names without end; a list's names are short | No bounds |
| D6 | Nothing of a page's names is kept, logged, or in a message | They are what a person was looking at | — |

## 7. Tests

To be written with each step.

## 8. What is not verified

- **Everything but step 0:** nothing is built.
- **The public lists' own shapes.** How many of a real list's rules are found by nothing, and whether D2's reading finds every rule a real list has, cannot be seen until a list may be read (064 D6): step 0 is of made-up rules.
- **A phone.** As ever, this Mac's emulator is what there is.

## 9. Done checklist

- [ ] The owner's word on §6.
- [x] Measured first (step 0): §5.1.
- [ ] The core (step 1): contract 1.70.
- [ ] Android (step 2).
- [ ] The gate.
