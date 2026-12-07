# 078 — The Guard mark and its panel (W4)

| | |
|---|---|
| **Status** | **Built, in the core and in both shells, on the recommendations of §6; the gate has passed.** On the Mac, on the iPhone simulator and on the Android emulator, with the real core and the real engine, the mark says Guard is on for a page; one press in its panel turns Guard off for the site and the page loads again as it was written (on WebKit what a rule named is asked for; on Android a frame of another site has what that site kept); and the way back puts the site under Guard again. Before this, Guard has three switches, kept and heeded on every engine ([067](067-guards-switches.md), [076](076-guard-on-webkit.md)), and no shell showed one or turned one: nobody could see that Guard is on for a page, or turn it off where it breaks one. This is the first place a person meets Guard. The choices of §6 are recommendations, to be built on by the owner's word of 2026-11-24 (use what is suggested where something waits on a choice, and go on), and stay the owner's to change |
| **Phase** | W4 of [000](000-master-plan.md) §9: "the Guard panel". 000 §5.8: "The Guard mark in the address field shows a count and opens a panel with the site and Space switches. 'Site broken? Turn Guard off here' is one click and a reload" |
| **Contract** | 1.65 (§4): what a window is told of Guard for the page in front says more, so that a panel can be drawn from it. No request is new: `SetGuard` (1.55) turns the switches |
| **Builds on** | [067](067-guards-switches.md): the three switches, the nearest that says anything winning; a site's switch that reloads its tab; `TabView.guard`. What is under the switches today: a suite's or a person's rules for requests ([064](064-guards-request-engine.md), [076](076-guard-on-webkit.md)), a third party's storage on Android ([071](071-a-third-partys-storage-on-android.md)), and a pressed link's cleaning ([074](074-a-pressed-link-cleaned.md)). [014](014-permissions.md), [029](029-the-mark-waits-for-the-page.md): a mark in the address row that says something of the page, only once that page is the one shown |
| **Last updated** | 2026-11-29 |

## 1. User story

A site I use every week stops working: its sign-in frame is empty, or a link from it arrives without the part that told the shop who sent me. I do not know which of the things WebTiger does for me is in its way, and I should not have to. I want to see, from the page, that Guard is on for it; turn Guard off for this site with one press; and have the page load again as the site wrote it. Later I want to see that it is off there, and turn it back on.

And where I have turned Guard off for a whole Space, or everywhere, I want a page to say so, so that I do not take a page that is not guarded for one that is.

## 2. What is in it, and what is not

**In:**

- **The mark:** in the address row, for a page of the web. It says whether Guard is on for the page that is shown.
- **The panel,** opened from the mark: what Guard is for this site and which switch says so; one press that turns it off for this site, or on again; and the Space's switch and everywhere's, a step further in.
- **The reload** that a site's switch brings is the core's already (067): the panel only asks.

**Not in, each with where it goes:**

- **A count of what was refused.** WebKit says nothing of what a rule list refused ([076](076-guard-on-webkit.md) §8), and with no lists in the app there is nothing to count on any system. With the lists. *Since:* [083](083-what-guard-refused.md): counted by the core and said by the panel on every system; on WebKit it is of what can be heard of, and lower than what was refused, said as the plain number by the owner's choice.
- **Kinds within a switch** (ads, trackers, cookie notices: 000 §5.8). There is one switch at each level today, over everything Guard does. With the lists, which are what the kinds are kinds of.
- **A person's own rules,** and the page they are written in ([066](066-a-persons-own-rules.md)). A page of its own, reached from this panel when it exists.
- **Windows:** not started.

## 3. The rule

**The mark** is a shield, in the address row beside the mark that says how the page came (the padlock, or the warning). It is there when the tab shows a page of a site: a page of the web that has arrived. Not for an empty tab, a page that failed, or while the field is being typed in (as the padlock is not, 029).

**When it is drawn** is read from what the core says already: the page has a site (`site_name`), and the address's own mark speaks of a page (029: for an address on its way, and for a load that failed, the core says nothing of how the page came). So the mark waits for the page as the padlock does, and a shell decides nothing: the core still names the site of the page that is there underneath, which is the one `SetGuard` would turn.

**It takes a glyph's room in the row** (20 points), and can be pressed as any control can (44 points on a phone, 28 with a pointer; 48 dp on Android): what can be pressed ends where that room ends, and reaches back over the mark before it, which is no control, and not over the address after it, which takes its own presses.

- **Guard on for the page:** the shield, quiet: the colour of the row's other quiet marks. A page that is guarded is the usual case, and is not shouted about.
- **Guard off for the page,** whichever switch says so: the shield struck through, in the colour the row uses for what a person should notice. It is not a warning: nothing is wrong. It says something the person chose is in force.

Its words, for someone who does not see it: "Guard is on for this site", "Guard is off for this site"; and that it opens Guard's panel.

**The panel** has, from the top:

1. **What Guard is here, in a sentence,** with the site's name: "Guard is on for example.com." Or off; and where it is off, why: "…because you turned it off for this site", "…because it is off in this Space", "…because it is off everywhere". Where it is on because the site's switch says so, that is said too ("…because you turned it on for this site"): it is then on whatever the Space says.
2. **The one press:** "Turn Off for This Site" where Guard is on for the page; "Turn On for This Site" where it is off. It sets the site's switch, the tab loads its page again, and the panel says the new state. Where the site's switch says something that only repeats what the level above says, it is still said: a person who pressed "off here" has it off here, whatever the Space is changed to later.
3. **Where the site's switch says anything: "Use This Space's Setting"**, which makes the site say nothing again.
4. **What turning it off does,** in one line, under the press: "Off, this site is loaded as it was written: nothing is refused, links are followed as written, and other sites in its pages keep what they stored."
5. **"More",** which opens the two switches above the site's: **this Space's** ("On", "Off", or "Same as Everywhere"), under the Space's name; and **everywhere's** ("On" or "Off"). Each is a choice of one, the one in force marked, and said to a screen reader as chosen. Neither reloads anything (067): the panel says so ("These hold from the next page that loads.").

**In a private window** the site's switch is the window's own, as its logins are (037, 067), and what is set goes with the window. A private window has no Space, and so no Space's switch (067): "More" has everywhere's switch alone there, and the press that makes the site say nothing again is "Use the Setting for Everywhere".

**A Space that shares its logins with another** shares a site's switch with it (067). The panel does not say so: the sentence is about this page.

**What the panel never does:** it does not list other sites, and it does not say what was refused. It is about the page in front.

## 4. The contract

**1.65, built.**

- **`TabView.guard` says more** (four fields added to `GuardView`): what each of the three switches says now, and not only the nearest that says anything (`site` and `space`, each on, off or nothing said; `everywhere_on`), and the name the site goes by (`site_name`: what someone registered, or the host itself where nothing is registered; a person's, and marked so). With `on` and `said_by`, which are there since 1.55, a panel is drawn from what a window is told, and is right again when a switch is turned from another window.
- **A tab that shows no page of a site** (an empty one; one whose first load failed) has an empty `site_name` and a site's switch that says nothing: there is no site's switch to turn, and `SetGuard` for the tab is refused as before (`guard.no_site`). The Space's switch and everywhere's are said all the same. The site is that of the page that is shown: while the next page is on its way, and after a load that failed over a page, it is still the page's that is there.
- **In a private window** `space` says nothing, whatever any Space says: the window has none (067).
- **No new request.** `SetGuard` turns each switch (1.55), and answers when a site's switch has asked for its reload.
- **Words:** each shell's, from the one file ([040](040-one-catalogue-of-words.md)).

**Why in what a window is told,** and not asked for when the panel opens: a panel that is open while a switch is turned elsewhere would be wrong until closed; and a mark that says "off" needs no asking either. It is a few bytes in a snapshot that is sent anyway.

## 5. In what order

1. **The core:** `GuardView`'s new fields, through `FakeShell`.
2. **The Apple shell:** the mark and the panel; the catalogue's states and their pictures (004); the app's UI test in fake mode, with a suite's rule: a page's picture is refused; "Turn Off for This Site" is pressed; the page loads again and the picture is asked for; the mark says off; turned on, refused again.
3. **Android's shell:** the same.
4. **The gate.**

## 6. Decisions

**All of these are recommendations.** The first column is the recommendation.

| # | Recommendation | Why | Other ways |
|---|---|---|---|
| D1 | The mark is always there for a page of a site, quiet when Guard is on | A person looking for "why is this page broken" finds it where the page's other marks are; a mark that appears only when Guard is off gives nowhere to turn it off from | Only when off, with the switch in a menu: a quieter row, and the one press is two menus away. In the toolbar and not the field: further from the page it is about |
| D2 | One press for this site first; the Space's and everywhere's switches behind "More" | The plan's sentence is "Site broken? Turn Guard off here": that is the press nearly everyone wants, and the other two change every page | All three at once: honest about the levels, and three controls where one is wanted |
| D3 | The panel is a sheet, as the app's other pages are, on every system | One way of showing a page of the app's own, already drawn, tested and audited on each system | A popover from the mark on the Mac: nearer the mark, and a second way of showing things, with its own tests |
| D4 | No count | Nothing to count: no lists; and on WebKit no way to count (076 §8). A count that is always 0, or only on Android, says something false | A count on Android alone, now: the first number a person sees of Guard would differ by system |
| D5 | "Off" is said the same whichever switch says it; the sentence says which | The mark is about the page; who turned it off matters once the panel is open | Three marks: more in a row that has little room on a phone |
| D6 | A site's switch that repeats the level above is kept | It is what the person said, and outlives a change to the Space | Drop it when it repeats: fewer rows kept, and "off here" silently becomes "whatever the Space says" |
| D7 | The line that says what turning it off does names the three things Guard does today, in plain words | A person deciding should know it is not only "ads" | Say only "protections are off": shorter, and vaguer than what happens |
| D8 | The Space's switch and everywhere's are each a choice of one ("On", "Off", "Same as Everywhere"), and not a toggle | A Space's switch has three things to say, and a toggle has two; and everywhere's is drawn as the Space's is, so that the two read alike | A toggle for everywhere and a menu for the Space: shorter, and two kinds of control for one kind of thing |
| D9 | On a phone the mark takes its 20 points from the address, in a row that is short already | Measured on an iPhone 17 (§8): the field is 167 points wide, of which the address had 133 and has 109 with the mark; `example.com` fits. D1's reason holds on a phone as elsewhere | The mark only when Guard is off, on a phone alone: the address keeps its room, and a person with a broken page has nowhere to press. The mark in place of the padlock, the two said together: one glyph for two things |

## 7. Tests

**The core** (step 1). `wt-core`'s unit tests, 1 more: over the eighteen ways the three switches can stand, each is said as it stands whichever wins; another site with the same logins, the same site with other logins and a page of no site have a site's switch that says nothing; another Space with the same logins has the same site's switch and its own Space's. `wt-app/tests/guard_panel.rs`, 6, through the contract against the scripted engine:

- a window is told what each switch says and the site's name, as each is turned in turn; a site's switch that only repeats the level above is still said (D6), and is said no more once it says nothing;
- the name and the site's switch are those of the page in front: another host of the site, another site, a host with nothing registered (the host itself, whatever its port), another tab in front;
- a tab that shows no page of a site names none and still says the Space's and everywhere's; a first load that fails names none; a load that fails over a page leaves the page's;
- a switch turned from another window, or from none in particular, is told to this one;
- Spaces that share logins are told one site's switch, and each its own Space's;
- a private window is told no Space's switch, and its own site's.

**The new lines broken a part at a time**, each tried against `wt-core`'s Guard tests and `wt-app`'s `guard_panel` and `guard_switches`: 13 parts (a switch not said; one said as another; on and off exchanged; nothing said as off; everywhere's always on, or said as what Guard is for the page; no name; the nearest switch ignored). **13 caught.**

**The Apple shell** (step 2).

`WTUITests/GuardModelTests.swift`, 6, the model against a scripted core, and the mark as it is drawn:

- the mark says what Guard is for a page that has arrived, whoever says so and however the page came; there is none for an empty tab, for a page that is no site's, for an address on its way or a load that failed over a page (the core still names that page's site), or while the field holds what was typed;
- the panel says what Guard is and why, for each way the switches can stand, and offers the one press and, once the site says anything, the way back;
- each press asks the core for its switch (the site's by the tab in front, the Space's by the Space the window shows, everywhere's), and changes nothing by itself;
- with no page of a site nothing is asked for a site and the panel does not open, is not remembered as asked for, and is not shown once the page in front has no site;
- a private window has no Space's switch, and its way back says "everywhere";
- **the mark is drawn** quiet while Guard is on, in a colour and with more to it while it is off, and not at all with no site or while the page is on its way: counted in its pixels, because the pictures' own check lets a change as small as a mark by.

**The catalogue's pictures** (004), on each system, in the light and the dark appearance: a new state of the window (Guard off for the page) and four of the panel (on; off for the site; off in a Space with a name, a site's name longer than the panel is wide, and every switch shown; a private window's), 10 new pictures on each; and the 40 pictures of the window's states that have a page changed, each now with the quiet mark beside the address's own. All 100 were looked at. The panel's are a phone's width on the iPhone.

**The app's UI suite,** in fake mode with a rule of the suite's own, with the real core and the real engine, on the Mac and on the iPhone simulator, `GuardPanelTests`, 2:

- the suite's rule names a page's picture, which is not asked for; the mark says Guard is on, and what can be pressed of it ends where the address begins, or before; the panel names the site and offers "Turn Off for This Site"; pressed, the page is loaded again and its picture is asked for, and the panel says off, and why, and offers the way back; put away, the mark says off; the way back loads the page once more and the picture is not asked for again. Apple's accessibility audit passes over the window with its mark, on and off, and over the panel;
- behind "More", the Space's switch and everywhere's: each is turned, the one in force is said as chosen, the sentence says which switch has Guard off, and neither loads the page again. The audit passes with every switch shown.

**The panel moved under a press** (found 2026-12-01, and what this section said of it first was wrong). In a run of the whole suite on the Mac the second of these tests failed: it turned the Space's switch off and back, pressed everywhere's switch, and the panel went on saying Guard was on. It was first put down to the test, which pressed two switches in a row, and the test was made to wait for the panel's sentence between them. It failed again two runs later, with the sentence already saying "on" before the second press: the wait had been passed at once, and had mended nothing.

The cause was the panel's. The line that says what Guard refused ([083](083-what-guard-refused.md)) is asked for every second, and was drawn only once a count was known. With Guard off there is none; when Guard came on again the sentence changed at once, and the line came back up to a second later, by itself, and pushed every row under it down: a press that was on its way then came down where its button had been. Whether it did was a matter of the clock, which is why the test passed on most days. **Shown, not supposed:** with Guard kept off for a second and a half first, so that the panel is certain to have been told there is no count, the test alone failed 5 times in 6; with the panel changed, and the same wait, it passed 6 times in 6.

**The panel now keeps the line's place while Guard is on,** said or not yet said, on every system: nothing under it moves when the count comes. Held by: the app's test above, which keeps the second and a half; a test of the package's that draws the panel before and after a count comes and finds them the same but for the count's own line (and, with the change taken out, finds 1115 rows of pixels differing); and on Android a test that the one press is where it was when the count comes (without the change it had moved 48 dp). The catalogue's picture of the private window's panel now has a count, of nought, as a person sees it: a panel that says Guard is on has one but for the moment before the core's first answer.

**Broken a part at a time.** The model and the mark, each tried against `GuardModelTests`: 35 parts (the mark not waiting, or there with no site or over what was typed; on and off exchanged; each of the panel's values taken from another; each sentence said as another; the press setting the other way; the way back offered always, never, or by the wrong words; the panel opening unasked, or with no site, or not closing; a press asking with no site or no Space, or saying nothing; the mark's glyphs or colours exchanged, or not drawn). **35 caught,** one of them after a test was made to say what everywhere's switch is. The panel as it is drawn and wired, each tried against the Mac's `GuardPanelTests`: 10 parts (the mark opening nothing; the one press asking nothing; "Done" closing nothing; the way back not drawn; "More" opening nothing; the Space's choice asking for everywhere's; on and off exchanged in a choice; the choice in force not said; the Space's switch not drawn; the sentence always the plain one). **10 caught,** one of them after the test was made to wait until the panel had gone: the window's mark is there under an open panel too.

**What Apple's audit found,** on the iPhone: the panel's two lines of small print, in grey, were too faint to read. They are in the page's own colour.

**Android's shell** (step 3). The same mark and the same panel: a page over the window, as the app's other pages are there, put away by its button or the system's Back.

`GuardTest`, 8, on the JVM, the window drawn against a scripted core:

- the mark says what Guard is for a page that has arrived, and is not there otherwise (as on Apple's systems: no site, a page on its way, a load that failed, what was typed);
- the mark takes a glyph's room and can be pressed as any control can: it is 48 dp each way, reaching back over the padlock and not into the address, which begins after the padlock by a glyph's room and the row's space either side of it;
- one press asks the core to turn Guard off for the site, and the panel says what the core says next; the way back; "Done";
- the sentence says which switch has Guard off, and when the site's has it on; another site in front is the one spoken of, and asked for;
- the Space's switch and everywhere's are behind "More", each as it stands, each asking the core, and what is marked is what the core says next;
- a private window has no Space's switch, and its way back says "everywhere";
- with no page of a site nothing is asked for a site and the panel does not open;
- "More" says to a screen reader whether it is open.

`GuardMarkDrawnTest`, 3: the mark's pixels, counted in the catalogue's window (a quiet shield in a grey while on; filled and in the accent's colour while off; none while the page is on its way, failed, or typed over). The catalogue's pictures: the same five new states, 10 new pictures, and 52 changed (every state of the window with a page). All 62 were looked at, at 411 dp. The "off" shield was drawn again once: filled, its stroke in the fill's own colour could not be seen; it is now a clear band across the shield.

**On the emulator,** in fake mode with the real core and the real WebView, `AppGuardPanelTest`, 1: a site keeps a name in every store it has; in a page of another site its frame has none of it, and the mark says Guard is on; "Turn Off for This Site" is pressed, the core loads the tab's page again, and the frame has all the site kept; the panel says off and why, with the way back and, behind "More", each switch as it stands; put away, the mark says off; the way back loads the page once more and the frame is kept apart again. Android's accessibility checks pass over the window with its mark, on and off, and over the panel with every switch shown. It passed 5 runs of 5 alone. (There are no rules in the app on a device, so what is seen there of Guard being off is a third party's storage, 071.)

**Broken a part at a time,** each tried against `GuardTest` and `GuardMarkDrawnTest`: 58 parts (those of the Apple model and mark, in Kotlin; the mark taking a control's room, or pressed only in a glyph's; its words or its names exchanged; each of the panel's presses asking nothing or the wrong thing; "More" opening nothing or not saying its state; the Space's switch missing, or drawn in a private window; the choice in force not said; the window's own wiring of the panel: one switch asked for another, "Done" closing nothing, the panel shown unasked, no mark in the row). **58 caught,** one of them after a test was made to ask the model, and not only what is drawn, whether the panel is shown.

**What can be pressed of the mark reached into the address** (found 2026-12-06). It stood across the middle of the mark's room, as far after it as before: 10 dp of Android's 48 were over the address, and 8 points of a phone's 44 (none of the Mac's 28, which ended where the address begins). Android's accessibility checks found it on the emulator at a tablet's width (`wm density 200`), where they found the mark pressable over 38 dp; at the phone's width the overlap was the same, and they did not report it, for a reason not looked into. Apple's audits did not report it either. What can be pressed now ends where the room ends, and reaches back over the padlock instead, on every system. The glyph is where it was: the Mac's catalogue, recorded again, is the same to the byte, and Android's pictures pass as they were. Held by `GuardTest` on the JVM, which fails by 10 dp with the old placement, and by the app's `GuardPanelTests`, which fails on the iPhone by 8 points with it.

## 8. What is not verified

- **A phone in the hand.** What ran on the iPhone simulator and on the Android emulator is not thereby tested on a phone. **The room in a phone's row was measured** from pictures of the simulator's screen (an iPhone 17, 402 points wide): the address field is about 167 points wide, of which the address had about 133 and has about 109 with the mark; `example.com` fits, and an address in the clear at this device (`http://127.0.0.1:…`) is cut four characters sooner than before (D9). In Android's pictures, 411 dp wide, `example.com` fits and `http://example.com` is cut within its last letter.
- **Where the mark's reach and the address overlap** (the first points of the address field, on a phone): whose press it is there was not tried by hand. Neither answer loses anything: the field is as wide as before beside it.
- **A wide window on an iPad,** where the address field is in the sidebar: the mark is in the catalogue's picture of the sidebar, and was not seen in the app on an iPad.
- **By ear.** Apple's audit and Android's accessibility checks pass; nobody has listened to VoiceOver or TalkBack read the panel.
- **Guard's rules on a device.** The app has no rules there, and a device test cannot give the process's one core rules of its own: that one press on Android lets through a request a rule refused is shown by the adapter's suite (064) and by the core's (067), and not from the screen.
- **Android's adapter and shell, broken on the device.** The parts were broken against the JVM's tests; the device test was not run against them.
- **A page whose reload fails** after the one press (a site that has gone): the switch is set whatever becomes of the reload (067); what the panel then says over a failed page was not looked at.

## 9. Done checklist

- [ ] The owner's word on §6.
- [x] The core: 1.65; `wt-core` 77, `wt-app` 627.
- [x] The Apple shell: the package's suites 493 on the Mac and 474 on the iPhone simulator (7 more on each); the app's UI tests 2 more on each.
- [x] Android's shell: 13 more on the JVM (584 in the app), 1 more on the emulator.
- [x] The gate: every stage of `Tools/test.sh all` green, and `android-device`, on 2026-11-29: `lint`, `core` (936, and the strings tool's 24), `unit` (493 on the Mac), `build`, the Mac's UI suite (78), `ios` (474 on the iPhone simulator), the iPhone's UI suite (67), `android` (584 and 41 on the JVM) and `android-device` (250 on the emulator).
