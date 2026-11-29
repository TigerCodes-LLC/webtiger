# 080 — What a rule hides (W4)

| | |
|---|---|
| **Status** | **Designed, and WebKit measured (step 0 of §5); nothing is built on it yet.** What WebKit does with a rule of a list that hides was measured on the Mac and on the iPhone simulator, which agree (§3.3), and is held by tests of WebKit itself. Guard's rules hold requests back, on every engine ([064](064-guards-request-engine.md), [076](076-guard-on-webkit.md)); a rule that hides part of a page, which fetches nothing a rule could refuse, is kept as it was written and does nothing ([066](066-a-persons-own-rules.md) §2), and the page of a person's rules counts it among the lines Guard cannot use ([079](079-the-page-of-your-rules.md)). This is the first of the plan's "page fixes": hiding, and nothing else. The choices of §6 are recommendations, to be built on by the owner's word of 2026-11-24 (use what is suggested where something waits on a choice, and go on), and stay the owner's to change |
| **Phase** | W4 of [000](000-master-plan.md) §9: "page fixes". 000 §5.8: on WebKit "CSS rules in the lists", on Android "scripts at document start" |
| **Contract** | Designed (§4): a function of the fast path's that answers, for a page, with what is hidden in it; and the list handed to a shell with WebKit says what is hidden as well as what is refused. No message is new |
| **Builds on** | [064](064-guards-request-engine.md): the blocker, and its §2, "rules that hide or mend a page's content are not taken in". [066](066-a-persons-own-rules.md): a person's rules, in force the moment they are set. [067](067-guards-switches.md): the switches, and which page is under which. [076](076-guard-on-webkit.md): the list WebKit holds, made by the core, with rules its form cannot say left out and counted. [071](071-a-third-partys-storage-on-android.md): a question a frame's script asks the core as its document starts, on Android. [079](079-the-page-of-your-rules.md): the counts a person is shown |
| **Last updated** | 2026-11-29 |

## 1. User story

A site I read every day has a box in the middle of its page that I never want to see. It is part of the page: nothing is fetched for it that a rule could refuse. I know how the lists name such things. I want to write a line that names the box, save it, and not see the box again; on that site alone, or on every site.

## 2. What is in it, and what is not

**In:**

- **Rules that hide,** in a person's rules and a suite's, in the lists' syntax: `##.box` (on every site), `news.example.com##.box` (on a site, and any name under it), `~news.example.com##.box` (on every site but that), and the exception `news.example.com#@#.box`, which takes a site out of a rule for every site.
- **What is named** is a plain CSS selector: what a style sheet could say.
- **On both engines,** each its own way (§3.2), with what is hidden never shown first.
- **Under Guard's switches** (067): where Guard is off for a page, nothing is hidden in it.
- **The counts** (079): a line that hides is in force, and no longer among the lines Guard cannot use.

**Not in, each with where it goes:**

- **Rules that do more than hide:** ones that look at a page's text or shape (`:has-text`, `:upward`), that change a style or remove an element, and scripts put into a page (`+js`). They are the rest of "page fixes", need the lists' own library of scripts, and are counted as unused until then.
- **Names for a company's every country** (`shop.*##`): the library reads them for the blocker and not for WebKit's form; left out on both until both can have them.
- **The public lists.** The owner's word first (064 D6). Their tens of thousands of rules for every site are not sent to a page whole: the blocker's library answers them by the classes and ids a page has, and that is built with them.
- **Pointing at a thing to hide it:** a rule written for the person. Its own feature.
- **Windows:** not started.

## 3. The rule

### 3.1 What hides what

**A rule is for pages of a site,** by the address of the page a tab shows: its site, or any name under it. What the rule names is hidden in that page **and in the frames within it,** whoever's they are: a frame is part of the page a person is looking at. (So are request rules read: by the page that asks, 064.)

**Hidden** is not drawn and takes no room: `display: none`, said so that a page's own style does not undo it.

**An exception takes a site out** of a rule for every site, and is no rule itself: with no rule for it to take from, it does nothing anywhere.

**From the next load.** A rule that is saved hides from the next page that loads, as a request rule holds from the next request (066 D3): a page that is open is not reached into.

**Guard off for a page** (067): nothing is hidden there, and the page that is loaded again by a site's switch (078) is as it was written.

**A selector the core cannot vouch for is left out,** and counted as unused: one that a reader of CSS does not take for a selector, or that is one of the lists' own that is no CSS. What is put in a page is a selector and nothing more. The core is to be no looser than the engines: what it counts as in force must be something each engine takes (§3.3 has what WebKit takes), or the count a person is shown is wrong.

### 3.2 Each engine its own way

**WebKit** is given what is hidden with what is refused, in the list it holds (076): its form has a rule that hides what a selector names, for pages of the sites it is for. Nothing is asked as a page loads; a list is on a web view or off it by Guard's switch for the page, as now.

**The System WebView** has no such list. The adapter puts a script in every frame as its document starts, before any of the page's own (as 071 does): it asks the core what is hidden in this page, and is answered before it goes on; it puts those selectors in a style sheet of its own, one at a time, so that one the WebView will not take is left out alone. Where the WebView cannot be given such a script, nothing is hidden, and the count cannot know.

### 3.3 What WebKit does, measured

Measured on 2026-11-29, on the Mac and on the iPhone simulator, with lists of WebKit's own form in web views of a test's own, against the test site's page with a box in it (`/boxed`). The two systems said the same in all 74 lines.

- **What a rule names is hidden from the page's first script on:** never drawn. In the page; in a frame of another site within it; in a frame of the page's own site. What the rule does not name is drawn as it was.
- **A rule for some sites is for the page a tab shows.** `if-domain` and `unless-domain` are held against the top page's host, and so are `if-top-url` and `unless-top-url`: a rule for the page's site hides in another site's frame within that page, and a rule for the frame's own site hides nothing in that frame while it is in another site's page. As §3.1 has it (D2).
- **A selector WebKit will not take is left out alone.** A list with such a rule beside others compiles, and the others hold: those that hide, and those that refuse. (Alone, it leaves no list at all.) So one mistyped line does not take a person's rules with it; and how many of a list's rules WebKit really took is not something WebKit says.
- **What WebKit will not take:** what is no selector (a brace, markup, nothing at all, `div[`, two dots), a name of a kind of thing it does not know (`:nonsense`), what a style sheet would read as more than a selector (`@media`, a `;` and a declaration), and what the lists write that is no CSS (`:contains`, `:has-text`, `:upward`, `:matches-css`). **What it takes:** classes, ids, kinds, lists of them, the ways of combining them, attributes (with `i`), `:not`, `:has`, `:is`, `:where`, `:nth-child`, `:nth-of-type`, `:hover`, `:root`, `*`; and also a comment inside a selector, a name that is not ASCII, a part of an element (`::before`) and a name of WebKit's own (`:-webkit-any`).
- **A list taken off a web view** leaves the page that is open as it was drawn, and the next page loaded is as it was written; put on again, the same the other way. As for requests (076).
- **Many are no trouble:** five thousand such rules compile in about ten milliseconds, and one rule may name five thousand selectors.

## 4. The contract

**Designed.**

- **A function of the fast path's** (as the cleaned link is, 074): for a web view and the address of the page it shows, the selectors that are hidden there, as text, a selector to a line. Nothing where Guard is off for the page, where there are none, and on any error: a protection that fails must not break the page.
- **`GuardRuleList`** (1.63) is as it was: the list's text has rules that hide among those that refuse, and `kept` and `left_out` count both.
- **`GuardRules`** (1.66) is as it was: `in_force` and `unused` count lines that hide as they count the others, on the shell's engine.
- **No new message.**

## 5. In what order

0. **Measured first, on WebKit,** before anything is built on it: that a rule of a list hides what its selector names, in a page and in a frame of another site within it, before it is ever drawn; what a list does with a selector WebKit will not take (whether the whole list is refused, which decides how careful the core must be); and that taking a list off a web view shows what was hidden, from the next load.
1. **The core:** the blocker's reading of rules that hide; the selectors for a page; the list's rules; the counts; the fast path's function.
2. **The WebKit adapter and the Apple shell's test:** a page with a box; a rule written on the page of rules; loaded again, the box is not drawn.
3. **Android's adapter and its test:** the same.
4. **The gate.**

## 6. Decisions

**All of these are recommendations.** The first column is the recommendation.

| # | Recommendation | Why | Other ways |
|---|---|---|---|
| D1 | Hiding only, by a plain selector | It is the most of "page fixes" for the least: no script of anyone's runs in a page, and both engines can do it without one written by a list | All of it at once: scripts from the lists run in every page, which is a thing to decide with the lists |
| D2 | A rule is for pages of a site by the page's own address, frames within it included | It is what WebKit's lists mean, and what request rules mean; a person thinks of the page they are looking at | By each frame's own address, as some blockers read them: a rule for a site then hides nothing of that site where it is a frame in another's page, and WebKit cannot say it |
| D3 | Under Guard's switches, with everything else Guard does | "Site broken? Turn Guard off here" must put the page back as it was written | A switch of its own: with the kinds within a switch, and the lists |
| D4 | On Android the page waits for the answer as its document starts | What is hidden is never shown first. 071 asks the same way, and measured it | Hidden once the page has arrived: simpler, and the box flashes on every load |
| D5 | A selector the core cannot vouch for is left out, and counted | A page must be given a selector and nothing more; and the count a person is shown must be of what is in force. (Measured, §3.3: WebKit leaves out a selector it will not take and keeps the rest of the list, so nothing worse than a wrong count would come of passing everything on; and WebKit does not say what it left out) | Pass on whatever was written, and let each engine leave out what it will: simpler, and the page of rules says "in force" of lines that do nothing |
| D8 | The core reads selectors with the blocker's own reader of CSS, which is a part of the library that is not built in until asked for | It is the reader the blocker's makers use, built on the selector reader a browser engine has; writing another here would be a second opinion of what CSS is. It brings two more libraries into the core (a CSS tokeniser and a selector reader, both the same engine's), which is a decision (CLAUDE.md), recorded in `Core/Cargo.toml` when it is made | A reader written here, of the plain selectors only: no new library, and narrower than what a person may write |
| D6 | An exception with no rule to take from does nothing | It is what the line says. (The blocker's library, converting for WebKit, makes of such a line a rule that hides everywhere else: not taken from it) | As the library has it |
| D7 | No limit beyond the rules' own length, for now | A person's rules are a few thousand lines at most (066 D5), and all of them fit in a page's style sheet | A limit now: for the lists, which are answered another way (§2) |

## 7. Tests

To be written with each step.

## 8. What is not verified

- **Everything but WebKit's part of §3.3.** Nothing is built.
- **WebKit on a phone, and older WebKits.** What was measured is this Mac's WebKit and the simulator's, of one version each.
- **Whether the blocker's reader of CSS and WebKit agree** on every selector: to be held by a test that gives WebKit what the core kept, when the core's part is built.
- **Whether a frame's script on Android is always answered before the page draws,** on a slow phone: 071 measured its own question on the emulator.

## 9. Done checklist

- [ ] The owner's word on §6.
- [x] Measured on WebKit (step 0): §3.3; `WebKitHidingListTests`, 5, on the Mac and on the iPhone simulator.
- [ ] The core.
- [ ] The WebKit adapter and the Apple shell's test.
- [ ] Android's adapter and its test.
- [ ] The gate.
