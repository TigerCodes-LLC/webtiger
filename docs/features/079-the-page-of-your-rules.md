# 079 — The page of your rules (W4)

| | |
|---|---|
| **Status** | **Designed; nothing built.** The core keeps a person's own rules for Guard and holds every request against them, on every engine ([066](066-a-persons-own-rules.md), [076](076-guard-on-webkit.md)); no shell has a place to write one, so nobody has any outside a test. Until the public lists are chosen (064 D6) a person's own rules are the only rules there are: this page is what makes Guard refuse anything for a person at all. The owner's word of 2026-11-29 is to build it, as it is designed here; the choices of §6 were not gone through one by one, are the recommendations, and stay the owner's to change |
| **Phase** | W4 of [000](000-master-plan.md) §9. 000 §5.8: "The user can add lists and write rules." |
| **Contract** | Designed (§4): what the core answers about a person's rules says how many of their lines are rules in force, and how many are lines it cannot use. No request is new: `SetGuardRules` and `QueryGuardRules` (1.54) set them and ask for them |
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
- **Rules that hide or mend a page's content:** not taken in (064 §2). The page counts such a line among those it cannot use.
- **Which line is the one that cannot be used.** The count says there are some; marking each line in the text is an editor's work, and later.
- **Rules for one Space, or one site:** a rule says which sites it is for in its own syntax (066 D2).
- **Windows:** not started.

## 3. The rule

**The page** has, from the top:

1. **Its name,** "Your Rules", and a line that says what a rule is, with one: "One rule to a line, written as the public filter lists are. `||ads.example.com^` refuses everything from ads.example.com."
2. **The text,** in a field that takes many lines, in a font whose letters are all one width. Nothing in it is corrected, capitalised or completed: a rule is not prose. It holds what the core says the rules are when the page opens.
3. **What the core says of the rules that are in force:** "3 rules in force." And where there are lines it cannot use: "1 line is not a rule Guard can use." Nothing while there are no rules. It speaks of what was saved, not of what is being typed.
4. **"Save",** which can be pressed once the text differs from what is saved. It sends the whole text. When the core has answered, the page asks what the rules are again, and says the counts.
5. **What saving does, in a line:** "Saved rules hold from the next thing a page asks for. Load a page again to see it without what you blocked."
6. **"Done",** or "Cancel" while the text differs from what is saved: either closes the page, and what was not saved is gone.

**Refused.** A text over the limit is refused by the core and nothing changes (066): the page says so in words ("These rules are too long to save."), and keeps what was typed, to be cut down.

**Nothing is reloaded** by saving (066 D3): the page says so, and a person loads a page again when they wish.

**Everywhere.** The rules are for every Space and every window, a private one too (066 D6). The page is the same wherever it is opened, and is offered in a private window as elsewhere: what a person wrote there is their rules, kept as their rules are, and nothing of the window.

**Nothing of it is in a log or an error.** A rule names addresses a person cares about.

## 4. The contract

**Designed.**

- **`GuardRules` says more** (fields added): `in_force`, how many of the text's lines are rules that are in force on this shell's engine; and `unused`, how many lines are neither blank, nor a comment, nor in force. Where the shell's engine is given the rules as a list (WebKit, 076), a rule its form cannot say is not in force there, and is counted as unused: the count is of what holds requests back on this device.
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

To be written with each step.

## 8. What is not verified

- **Everything.** Nothing is built.
- **Whether each system's many-line field can be told to correct nothing** (D8), on the Mac above all, where what is substituted while typing is a setting of the person's: to be measured before the page is trusted with a rule.

## 9. Done checklist

- [x] The owner's word: to build the page as designed (2026-11-29). §6's choices were not gone through one by one.
- [ ] The core.
- [ ] The Apple shell.
- [ ] Android's shell.
- [ ] The gate.
