# 079 — The page of your rules (W4)

| | |
|---|---|
| **Status** | **Built, in the core and in both shells, on the recommendations of §6; the gate has passed.** On the Mac, on the iPhone simulator and on the Android emulator, with the real core and the real engine, a rule a person writes on the page and saves holds a page's picture back from the next load, the page says how many of their lines are rules in force, and a rule that lets the picture by is in force as soon. Before this, the core keeps a person's own rules for Guard and holds every request against them, on every engine ([066](066-a-persons-own-rules.md), [076](076-guard-on-webkit.md)); and no shell had a place to write one, so nobody had any outside a test. Until the public lists are chosen (064 D6) a person's own rules are the only rules there are: this page is what makes Guard refuse anything for a person at all. The owner's word of 2026-11-29 is to build it, as it is designed here; the choices of §6 were not gone through one by one, are the recommendations, and stay the owner's to change |
| **Phase** | W4 of [000](000-master-plan.md) §9. 000 §5.8: "The user can add lists and write rules." |
| **Contract** | 1.66 (§4): what the core answers about a person's rules says how many of their lines are rules in force, and how many are lines it cannot use. No request is new: `SetGuardRules` and `QueryGuardRules` (1.54) set them and ask for them |
| **Builds on** | [066](066-a-persons-own-rules.md): the rules as one text, kept whole, in force from the moment they are set, with nothing reloaded; a limit of 256 KB; its §8, "which of a person's lines are rules: for the page where rules are written". [076](076-guard-on-webkit.md): on WebKit the rules are in force as a list WebKit holds, and some rules cannot be said in WebKit's form. [078](078-the-guard-mark-and-its-panel.md): Guard's panel, where this page is reached from. [048](048-the-command-bar.md): a shell's own commands, offered by name |
| **Last updated** | 2026-11-29 |

## 1. User story

A site I use shows me the same box every day, fetched from one address. I know the address. I want to open my browser's rules, write a line that names it, save, and have it not fetched again. Later I want to read what I wrote, change it, and take it away.

And when I write something Guard cannot use, I want to be told so, and not to wonder why nothing happened.

## 2. What is in it, and what is not

**In:**

- **A page, "Your Rules",** on each system: the person's rules as one text, as they wrote it, to read and to change; "Save", which puts the whole text in the old one's place; and what the core says of it: how many lines are rules in force, and how many lines it cannot use.
- **The ways to it:** from Guard's panel, behind "More"; and by the command bar ("Guard Rules"), which needs no page to be open.
- **Words for the one refusal there is** (`guard.rules_too_long`).

**Not in, each with where it goes:**

- **Pointing at a thing to block it** ("block this picture"): a rule written for the person. Its own feature.
- **The public lists,** and a page that turns them on and off: the owner's word first (064 D6).
- **Rules that hide or mend a page's content:** not taken in (064 §2). The page counts such a line among those it cannot use. (Since [080](080-what-a-rule-hides.md) a line that hides is a rule in force, and is counted as one; the page's words say so, with a second example line. A line that mends a page, or puts a script in it, is still one Guard cannot use: the apps' tests and the catalogue's sample use such a line where this document speaks of "a line that hides content".)
- **Which line is the one that cannot be used.** The count says there are some; marking each line in the text is an editor's work, and later.
- **Rules for one Space, or one site:** a rule says which sites it is for in its own syntax (066 D2).
- **Windows:** not started.

## 3. The rule

**The page** has, from the top:

1. **Its name,** "Your Rules", and a line that says what a rule is, with one: "One rule to a line, written as the public filter lists are. `||ads.example.com^` refuses everything from ads.example.com."
2. **The text,** in a field that takes many lines, in a font whose letters are all one width. Nothing in it is corrected, capitalised or completed: a rule is not prose. It holds what the core says the rules are when the page opens.
3. **What the core says of the rules that are in force:** "Rules in force: 3". And where there are lines it cannot use: "Lines that are not rules Guard can use: 1". (Said so, a number after its name, because the one file of words has no way yet to say "1 rule" and "3 rules" each rightly in every language.) Nothing while there are no rules. It speaks of what was saved, not of what is being typed.
4. **"Save",** which can be pressed once the text differs from what is saved. It sends the whole text. When the core has answered, the page asks what the rules are again, and says the counts.
5. **What saving does, in a line:** "Saved rules hold from the next thing a page asks for. Load a page again to see it without what you blocked."
6. **"Done",** or "Cancel" while the text differs from what is saved: either closes the page, and what was not saved is gone. Opened from Guard's panel, the page is over the panel, and closing it comes back there; opened by the command bar, it is by itself.

**The field** is as tall as a dozen rules, which scroll within it; the page scrolls around it, so that its buttons can be reached with a keyboard on the screen and with text at its largest. Where a page can be swiped away (a phone), it cannot be while something is not saved: "Cancel" says what it does.

**Refused.** A text over the limit is refused by the core and nothing changes (066): the page says so in words ("These rules are too long to save."), and keeps what was typed, to be cut down.

**Nothing is reloaded** by saving (066 D3): the page says so, and a person loads a page again when they wish.

**Everywhere.** The rules are for every Space and every window, a private one too (066 D6). The page is the same wherever it is opened, and is offered in a private window as elsewhere: what a person wrote there is their rules, kept as their rules are, and nothing of the window.

**Nothing of it is in a log or an error.** A rule names addresses a person cares about.

## 4. The contract

**1.66, built.**

- **`GuardRules` says more** (two fields added): `in_force`, how many of the text's lines are rules that are in force on this shell's engine; and `unused`, how many lines are neither blank, nor a comment, nor in force. Where the shell's engine is given the rules as a list (WebKit, 076), a rule its form cannot say is not in force there, and is counted as unused: the count is of what holds requests back on this device.
- **What is counted as what,** by the blocker's own reading of each line (`wt-guard`): a blank line, and a comment (a line that begins `!`, or `[Adblock`, or `#` and a space), are nothing. A line the blocker takes as a rule for requests is in force. Every other line is unused: a rule that hides or mends a page's content; a rule with an option the blocker does not know, or will not hold; a line of one character. On an engine that reads a list, the list's own count is the count: what it kept is in force, and what it left out is unused with the rest.
- **A rule that says another is no rule** (`$badfilter`), and the rule it takes away, are neither in force nor unused: they do what was written, which is nothing.
- **A line is a line:** the same rule written twice is two rules in force.
- **Who counts** is whoever has the blocker's reading of the rules (the side of the core that holds the blocker, as for the list of 076): the models' side is told nothing of the blocker, and asks. A core nobody counts for says 0 and 0.
- **Asking changes nothing:** no list is handed over, and nobody is told anything.
- **No new request.** `SetGuardRules` (1.54) sets the text and `QueryGuardRules` asks for it; the page asks again after it saves.
- **Words:** each shell's, from the one file ([040](040-one-catalogue-of-words.md)); the refusal's are keyed `error.guard.rules_too_long`.
- **The command** is a shell's own (048): offered by name, with its words, and done by the shell.

**Why counted by the core,** and not by the shell: which line is a rule is the blocker's to say, and the blocker is the core's. A shell that counted lines would count a comment, or a line that hides part of a page, as something Guard does.

## 5. In what order

1. **The core:** the counts, through `FakeShell`, on an engine that takes requests and on one that takes a list.
2. **The Apple shell:** the page, its ways in, its pictures; the app's UI test in fake mode, with no rules at the start: a page's picture is asked for; a rule that names it is written and saved; the page is loaded again and the picture is not asked for; the rule taken away, and it is asked for again.
3. **Android's shell:** the same.
4. **The gate.**

## 6. Decisions

**All of these are recommendations.** The first column is the recommendation.

| # | Recommendation | Why | Other ways |
|---|---|---|---|
| D1 | One text in one field, saved whole | It is what the core keeps (066 D1), and what a person who writes rules reads elsewhere: the lists' own syntax, comments and order kept | A row to a rule, each with a switch and a button to remove it: easier for one rule, and a second way of keeping rules that the core does not have |
| D2 | Reached from Guard's panel, behind "More", and from the command bar | The panel is where a person is when Guard is on their mind; the command bar needs no page to be open, which the panel does | A settings window: there is none yet, and this would be its only page |
| D3 | The page says how many lines are in force and how many cannot be used | 066 §8: a line that does nothing, silently, is the worst thing this page could do | Say nothing: the page is simpler, and a person cannot tell a mistyped rule from one that works |
| D4 | The count is of what is in force on this device's engine | It is what the person will see happen. On WebKit a rule that cannot be said in WebKit's form refuses nothing there | Count what the syntax accepts, the same on every system: a count that is the same everywhere, and wrong on some |
| D5 | Saving reloads nothing; the page says so | 066 D3. A page a person is reading is theirs to load again | Reload the tab in front: one fewer press, and a form half filled in is lost |
| D6 | "Cancel" throws away what was not saved without asking | The button says what it does, and rules are a few lines | Ask first: safer for a long text, and one more thing to answer |
| D7 | Offered in a private window too | The rules hold there (066 D6); hiding the page there would hide what is in force | Not there: nothing a person types in a private window is then kept anywhere |
| D8 | Nothing in the field is corrected or completed by the system | A rule is not prose: a quotation mark made curly, or two hyphens made a dash, is another rule | The system's usual help: for prose |

## 7. Tests

**The core** (step 1).

- **The count itself** (`wt-guard`, `rule_count`, 6), for an engine that asks about each request and for one that reads a list: blank lines and comments are nothing, however the lines end; a rule for requests is in force on either, and is what holds a request back; a line Guard cannot use (what hides content, an option that is unknown or not held, a line of one character) is counted, is not in force, and holds nothing back; a rule a list cannot say is in force where requests are asked about and unused as a list, as the list's own count says; a rule that is taken away and the rule that takes it are neither; every line is counted once as written, twice the same rule is two, and five hundred are five hundred.
- **Through the contract** (`wt-app`, `guard_rules_counted`, 4), with the fake shell's stand-in for a count: the rules are said with how many are in force on the shell's engine, for each kind of engine, and again when they change, and none is none; the count is of the rules that are kept, and not of a text that was refused; a suite's rules are counted where a person's would be; and asking asks the shell for nothing and changes nothing.
- **A core as an app runs it** (`wt-ffi`, `core`, +1), with the blocker's own count: on a shell with WebKit and on one without, the same text has the count that holds there; where the rules are a list, the list has as many; the blocker holds what is counted; counted again when the rules change; and asking hands no list over.

**The new lines broken a part at a time,** each tried against those tests: 24 parts (a blank line or a comment counted; a line not trimmed; an unusable line not counted, or a rule counted as one; the list's count never asked, or always; what a list left out not counted; an undone rule counted; each mark of a comment; the core asking for the wrong engine's count, or saying the counts exchanged, or of no text; the count not kept; the library counting for the wrong engine). **24 caught.**

**The Apple shell** (step 2).

`WTUITests/GuardRulesModelTests.swift`, 7, the model against a scripted core:

- the page holds the rules the core has, and what it says of them; until the core has answered nothing is said and nothing can be saved, and what was typed before that is not kept;
- with no rules, or only blank lines, nothing is said of any;
- saving sends the whole text, once, and then asks what the rules are; the counts are of what is saved and not of what is typed; nothing is sent when nothing changed; an empty text is saved like any other;
- what is typed while the rules are on their way is kept, unsaved, and one text is sent at a time;
- a refusal is said, whether the core throws it or answers with it, and what was typed stays; the core is not asked again for rules that did not change; cut down and sent again, it is taken;
- a refusal's words are its code's own, or that no more is known, and never the code's text;
- the page is asked for from the panel and from the command bar, which offers it by name and words with no page open, and is put away.

`GuardRulesFieldTests`, 2, the field as the system has it, on each system: it holds the rules as plain text in letters of one width; and it is told to correct, substitute and complete nothing (on the Mac nine of AppKit's settings, on the iPhone seven of UIKit's).

`CommandBarModelTests`: the command is among what the window offers, in every list those tests have.

**The catalogue's pictures** (004), on each system, light and dark: four states of the page (none; saved, with a line longer than the field is wide; changed and not saved; refused), 8 new pictures on each; and the panel's 8 on each drawn again, taller, with "Your Rules…" behind "More". All 32 were looked at. The page's are a phone's width on the iPhone.

**The app's UI suite,** in fake mode with no rules at the start, with the real core and the real engine, on the Mac and on the iPhone simulator, `GuardRulesTests`, 2:

- with no rules a page's picture is asked for. From the mark, "More" and "Your Rules…": an empty field, nothing to save, nothing said. A comment with a quotation and two hyphens in it, a rule that names the picture, and a line that hides content are typed: the field holds them as they were typed, "Save" can be pressed, and "Done" says "Cancel". Saved: "Rules in force: 1", "Lines that are not rules Guard can use: 1", and nothing was loaded again. "Done" comes back to the panel. The page is loaded again, and the picture is not asked for. The rules are there as saved; a rule that lets the picture by is added and saved ("Rules in force: 2"); loaded again, the picture is asked for. Apple's audit passes over the page, empty and saved;
- from the command bar, with no page open and so no mark: "Guard Rules" is offered by its words, and chosen, the page opens by itself; what is typed and not saved is thrown away by "Cancel", and nothing was saved.

**Broken a part at a time.** The model and the command, against `GuardRulesModelTests` and `CommandBarModelTests`: 27 parts. **27 caught.** The page as drawn and wired, through the app's UI tests: 17 parts. On the Mac, 15 (quotation marks made curly; two hyphens made a dash; typing not told to the model; the field not filled; "Save" saving nothing, or always to be pressed; "Done" and "Cancel" exchanged; the counts not drawn, or exchanged; the rules not asked for on opening; "Done" closing nothing; the panel's button opening nothing; the panel drawn in the page's place; the page needing the panel): **15 caught.** On the iPhone simulator, 2 (quotation marks made curly; two hyphens made a dash): **neither caught.** What a test types on the simulator is not substituted whatever the field says, so the app's test shows nothing of it there. `GuardRulesFieldTests` was written for that, and reads what the field is told: the same 2, and 3 more of the iPhone field's settings, tried against it on the simulator: **5 caught.**

**Android's shell** (step 3). The same page: a page over the window, as the app's other pages are there, over Guard's panel when it was opened from it.

`GuardRulesTest`, 11, on the JVM. The window drawn against a scripted core, 8: the page holds the rules the core has and what it says of them; with no rules, or only blank lines, nothing is said of any, and with nothing unusable only the one count; saving sends the whole text and then asks what the rules are; a refusal is said in words, with what was typed kept, and one the shell has no words for is said as "could not be saved"; "Cancel" throws away what was not saved and sends nothing; the page is reached from Guard's panel behind "More", and "Done" comes back to the panel; the command bar offers it with no page open, by itself; and the field asks the keyboard for text of many lines, to correct nothing and to capitalise nothing. The model by itself, 3, for what the drawn page cannot be made to show: before the core has answered nothing is said and nothing can be saved; nothing is sent while nothing changed; and what the core says later does not take away what is being typed.

`CommandBarTest`: the command is among what the window offers, in every list those tests have. The catalogue's pictures: the page's four states, 8 new, and the panel's 8 drawn again, taller, with "Your Rules…" behind "More". All 16 were looked at, at 411 dp.

**On the emulator,** in fake mode with the real core and the real WebView, `AppGuardRulesTest`, 1: with no rules a page's picture is asked for; from the mark, "More" and "Your Rules…", an empty field; a comment, a rule that names the picture and a line that hides content are written and saved; "Rules in force: 1", "Lines that are not rules Guard can use: 1"; "Done" comes back to the panel; the page loaded again, the picture is not asked for; a rule that lets it by is added and saved, and loaded again it is asked for. Android's accessibility checks pass over the page, empty and saved. It leaves the app's core, which every test of the process shares, with no rules. It passed 5 runs of 5 alone.

**Broken a part at a time,** each tried against `GuardRulesTest`, `GuardTest` and `CommandBarTest`: 42 parts (those of the Apple model, in Kotlin; each of the page's buttons doing nothing or the wrong thing; a count not drawn, or the counts exchanged; the refusal not drawn, or said in a Space's words; typing not told to the model; the rules not asked for on opening; the keyboard asked to correct, or to capitalise; the panel's button doing nothing, or not behind "More"; the window's wiring of the page; the command not offered, doing nothing, or by other words). **42 caught.**

## 8. What is not verified

- **That an iPhone substitutes nothing as a person types.** The field is told so, and a test reads that it is; what the system then does with a person's own keyboard was not seen: a test's typing is not substituted on the simulator either way (§7). On the Mac it was seen: with either setting turned back on, the app's test fails.
- **A phone in the hand,** and a keyboard other than the system's. What ran on the iPhone simulator and on the Android emulator is not thereby tested on a phone; and on Android the keyboard is asked to correct nothing, which a keyboard is free not to heed.
- **The system's Back on Android,** which is the page's "Done": written, and not pressed by any test.
- **One text sent at a time, on Android:** a second "Save" while the first is on its way cannot be made on the JVM, where the scripted core answers at once. The same lines are tested on Apple's systems.
- **Android's shell, broken on the device.** The parts were broken against the JVM's tests; the device test was not run against them.
- **The page over a failed save of the store** (066 §8): the rules hold for the run and the page says they are saved; that they are gone at the next start is not said.
- **A rule that holds nothing and is counted as in force.** The count is of what the blocker takes as a rule, not of what a rule can ever match: a rule for a host with a port, which the blocker holds for no request (076), is counted in force where requests are asked about.
- **How long counting takes** for a text at the limit, on the core's own thread: each line is read once more than the blocker reads it, and on a shell with WebKit the list is made once more. Not measured; 066 §8 reckons a few milliseconds for the blocker itself.
- **Pointer and key in the field on a Mac:** undo, find, and the services menu are AppKit's own and were not tried.

## 9. Done checklist

- [x] The owner's word: to build the page as designed (2026-11-29). §6's choices were not gone through one by one.
- [x] The core: 1.66; `wt-guard` 6 more, `wt-app` 4, `wt-ffi` 1 (947 in all).
- [x] The Apple shell: the package's suites 503 on the Mac and 484 on the iPhone simulator (10 more on each); the app's UI tests 2 more on each.
- [x] Android's shell: 13 more on the JVM (597 in the app), 1 more on the emulator.
- [x] The gate: every stage of `Tools/test.sh all` green, and `android-device`, on 2026-11-29: `lint`, `core` (947, and the strings tool's 24), `unit` (503 on the Mac), `build`, the Mac's UI suite (80), `ios` (484 on the iPhone simulator), the iPhone's UI suite (69), `android` (597 and 41 on the JVM) and `android-device` (251 on the emulator).
