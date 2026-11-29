# 078 — The Guard mark and its panel (W4)

| | |
|---|---|
| **Status** | **The core's part is built (step 1 of §5); no shell draws anything yet.** Guard has three switches, kept and heeded on every engine ([067](067-guards-switches.md), [076](076-guard-on-webkit.md)), and no shell shows one or turns one: nobody can see that Guard is on for a page, or turn it off where it breaks one. This is the first place a person meets Guard. The choices of §6 are recommendations, to be built on by the owner's word of 2026-11-24 (use what is suggested where something waits on a choice, and go on), and stay the owner's to change |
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

- **A count of what was refused.** WebKit says nothing of what a rule list refused ([076](076-guard-on-webkit.md) §8), and with no lists in the app there is nothing to count on any system. With the lists.
- **Kinds within a switch** (ads, trackers, cookie notices: 000 §5.8). There is one switch at each level today, over everything Guard does. With the lists, which are what the kinds are kinds of.
- **A person's own rules,** and the page they are written in ([066](066-a-persons-own-rules.md)). A page of its own, reached from this panel when it exists.
- **Windows:** not started.

## 3. The rule

**The mark** is a shield, in the address row beside the mark that says how the page came (the padlock, or the warning). It is there when the tab shows a page of a site: a page of the web that has arrived. Not for an empty tab, a page that failed, or while the field is being typed in (as the padlock is not, 029).

- **Guard on for the page:** the shield, quiet: the colour of the row's other quiet marks. A page that is guarded is the usual case, and is not shouted about.
- **Guard off for the page,** whichever switch says so: the shield struck through, in the colour the row uses for what a person should notice. It is not a warning: nothing is wrong. It says something the person chose is in force.

Its words, for someone who does not see it: "Guard is on for this site", "Guard is off for this site"; and that it opens Guard's panel.

**The panel** has, from the top:

1. **What Guard is here, in a sentence,** with the site's name: "Guard is on for example.com." Or off; and where it is off, why: "…because you turned it off for this site", "…because it is off in this Space", "…because it is off everywhere".
2. **The one press:** "Turn Off for This Site" where Guard is on for the page; "Turn On for This Site" where it is off. It sets the site's switch, the tab loads its page again, and the panel says the new state. Where the site's switch says something that only repeats what the level above says, it is still said: a person who pressed "off here" has it off here, whatever the Space is changed to later.
3. **Where the site's switch says anything: "Use This Space's Setting"**, which makes the site say nothing again.
4. **What turning it off does,** in one line, under the press: "Off, this site is loaded as it was written: nothing is refused, links are followed as written, and other sites in its pages keep what they stored."
5. **"More",** which opens the two switches above the site's: **this Space's** (on, off, or everywhere's setting), with the Space's name; and **everywhere's** (on or off). Neither reloads anything (067): the panel says that they hold from the next page.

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

## 7. Tests

**The core** (step 1). `wt-core`'s unit tests, 1 more: over the eighteen ways the three switches can stand, each is said as it stands whichever wins; another site with the same logins, the same site with other logins and a page of no site have a site's switch that says nothing; another Space with the same logins has the same site's switch and its own Space's. `wt-app/tests/guard_panel.rs`, 6, through the contract against the scripted engine:

- a window is told what each switch says and the site's name, as each is turned in turn; a site's switch that only repeats the level above is still said (D6), and is said no more once it says nothing;
- the name and the site's switch are those of the page in front: another host of the site, another site, a host with nothing registered (the host itself, whatever its port), another tab in front;
- a tab that shows no page of a site names none and still says the Space's and everywhere's; a first load that fails names none; a load that fails over a page leaves the page's;
- a switch turned from another window, or from none in particular, is told to this one;
- Spaces that share logins are told one site's switch, and each its own Space's;
- a private window is told no Space's switch, and its own site's.

**The new lines broken a part at a time**, each tried against `wt-core`'s Guard tests and `wt-app`'s `guard_panel` and `guard_switches`: 13 parts (a switch not said; one said as another; on and off exchanged; nothing said as off; everywhere's always on, or said as what Guard is for the page; no name; the nearest switch ignored). **13 caught.**

## 8. What is not verified

- **Every shell.** Only the core's part is built: nothing is drawn, and nothing of it has been seen on a screen.
- **Whether the mark fits a phone's address row** beside the padlock, the reload button and the Space's chip: to be looked at in the pictures at a phone's width before anything else is drawn.

## 9. Done checklist

- [ ] The owner's word on §6.
- [x] The core: 1.65; `wt-core` 77, `wt-app` 627.
- [ ] The Apple shell.
- [ ] Android's shell.
- [ ] The gate.
