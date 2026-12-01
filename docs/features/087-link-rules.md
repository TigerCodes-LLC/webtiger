# 087 — Link rules: a link from another app opens in the Space its rule names (W7)

| | |
|---|---|
| **Status** | **Built: the core, the page on every shell that is built here, and the import of a file's rules.** The core keeps the rules, says them, adds one and takes one away (contract 1.76; the store's version 21), and an address another app hands over opens in the Space of the first rule that means it, which the window then shows. The Mac, the iPad, the iPhone and Android have the command and the page: the rules as sentences, one added (what to look for, how, which Space), one taken away. A portable file's rules that name one of its Spaces are kept when its Spaces are made, and the import page says how many (contract 1.77). Tested in the core with the scripted shell; in each shell against a scripted core and in pictures; in the Mac's and the iPhone simulator's apps with the real core, where a rule made on the page sends an address that comes as one from another app does to its Space, and a file's rule is on the page of rules after the import; and on Android through the real core on the JVM, on the emulator for the page, and once by hand for a link handed over as another app hands one. A real link from another app has been tried on no Apple system (§8). |
| **Phase** | W7 of [000](000-master-plan.md) §9 ("link rules"), begun ahead of the rest of W7 for the same reason [085](085-an-imported-file-becomes-spaces.md) was: a file written from Arc has them, and until there are rules here the import can only count them |
| **Contract** | **1.76** (§4): the rules asked for, one added, one taken away. The store is at version 21: a table of rules. **1.77:** how many of a file's rules would be kept |
| **Builds on** | [031](031-links-from-other-apps.md): an address another app hands over. [024](024-several-spaces.md): Spaces, and a window that shows one. [085](085-an-imported-file-becomes-spaces.md): the file whose rules these are to become. 000 §4.5, §6.2: a rule is to choose an engine too, and the Quick window comes before a rule; neither is in this |
| **Last updated** | 2026-12-01 |

## 1. User story

I press a link in my mail and my chat all day. Links to the tracker at work should open in my Work Space, where I am signed in to it; a link to anything else opens where I am. I say so once: "an address that contains `tracker.example.com` opens in Work". From then on a link like that, pressed in another app, brings WebTiger forward showing Work, with the page in a new tab in front. I had such rules in Arc, and when this is built to its end the import brings them with my Spaces.

## 2. What is in it, and what is not

**In, in three steps:**

1. **The core:** rules are kept; an address another app hands over is held against them, and the first that matches names the Space it opens in; the rules are asked for, one is added, one is taken away.
2. **The shells:** a page that lists the rules in words, adds one (what to look for, how, and which Space), and takes one away; a command for it.
3. **The import:** the rules of a file that name one of its Spaces are made with the Spaces.

**Not in, each with where it goes:**

- **An engine chosen by a rule** (000 §4.5): W6, when there is a second engine.
- **The Quick window** (000 §6.2): W7. A file's rules that name it (Arc's small window) are counted and left out, as now.
- **Rules for links pressed in a page, for typed addresses, for a Site's home:** a rule is for what comes from outside (D2). A link in a page opens where the page is.
- **More than one thing to look for in a rule; a rule changed in place; rules put in another order.** A rule is taken away and added again (D8).
- **Sync** of rules: W9.

## 3. The rule

### 3.1 What a rule is

- **What to look for:** a piece of text, one line, of 1 to 2,048 characters once the space round it is taken off.
- **How:** the address **contains** it, or the address **is** it.
- **Where:** a Space.

A rule is not an address and is never loaded, searched for or mended. It is a person's, like a typed name: it is said to nobody, and is in no log.

### 3.2 When a rule is looked at

When the system hands a shell an address from another app (031), and for the addresses fake mode opens by itself as such (063). Nowhere else (D2).

The address is first held to what 031 holds it to: one of the web, whole, with a host. One that is not opens nothing, rule or no rule.

### 3.3 Which rule

The rules are tried in the order they were added, and the first that matches is the one (D3).

- **Contains:** the address, as the core writes it, has the text somewhere in it. Neither's capitals count (D4).
- **Is:** the address and the text are the same once each is written without its scheme (`http://`, `https://`), without `www.` before its host, and without a `/` at its end; capitals do not count. So `Example.com/board`, `https://example.com/board/` and `http://www.example.com/board` are one address to a rule (D4). The text is first written as the core writes an address, so that a host in another alphabet, or a path with a space in it, is compared as the address that comes is written; text that is no address of the web is no address that could come, and such a rule means none.

### 3.4 What a rule does

The window the address was handed to shows the rule's Space, as when a person chooses that Space; and the address is opened there as 031 opens one: a new tab after that Space's tab in front, in front (D5). What Guard takes off an address that comes from outside (068) is taken off by the switch of the Space it opens in.

- **No rule matches:** as before: in the Space the window shows.
- **The Space the window shows is the rule's:** as before.
- **A private window** is never sent to a Space by a rule: it has none (D6). No shell hands it an address from outside (037).

### 3.5 How many, and what is refused

At most two hundred rules (D7). Adding is refused with a code: nothing to look for (`link_rule.pattern_empty`), too long (`link_rule.pattern_long`), no way of looking said (`link_rule.how`), a Space there is not (`space.unknown`), a rule that is there already, the same in all three things (`link_rule.exists`), as many rules as there may be (`link_rule.too_many`). Taking away one that is not there: `link_rule.unknown`.

Spaces are not removed (085 §2), so a rule's Space is always there. When Spaces can be removed, a rule goes with its Space.

### 3.6 The page (step 2)

- **The command** is "Link Rules", in the command bar, by its words (D9). It opens a page over the window. A private window has none (D12): a rule is kept, and sends a private window nowhere.
- **The page** says what a rule is for, in a sentence; then a rule to add; then the rules, in the order they are tried, each as a sentence in the shell's words: "Addresses that contain “tracker.example.com” open in Work", "The address “example.com/board” opens in Work" (D10). Under each, "Remove", which says to a screen reader which rule it is for. With none, the page says so.
- **Adding one:** a field for the text to look for; under "How to look", two rows of which one is chosen ("The address contains the text", "The address is exactly the text"); under "Opens in", a row for each Space there is, by its name (the shell's word for the Space the app made, until it is named), the one the window shows chosen at first (D11); and "Add Rule", which can be pressed once something is typed. The choices are rows with a mark, as a Space's time is chosen (049): the system's own pop-up button is faulted on a Mac by Apple's accessibility audit, for having no press. A rule the core refuses is said in words (`error.link_rule.exists` and the like), and what was typed stays in the field.
- **"Done"** puts the page away; on Android the system's Back does too.
- The page asks the core for the Spaces and for the rules when it opens, and for both again after each change. It decides nothing of a rule: what is typed is sent as it was typed.

### 3.7 A file's rules (step 3)

A portable file (002 §6) has rules: what to look for, "contains" or "equals", and where: a Space of the file, "the Space last used", or the small window. When a file's Spaces are made (085):

| In the file | Becomes |
|---|---|
| A rule for a Space of the file that is made | A rule for the Space made of it: "contains" as "contains", "equals" as "is"; its text kept as a rule's is (one line) |
| Their order | After the rules there are, in the file's order |
| A rule for a Space that is not made, or one the file has not | Left out |
| A rule for "the Space last used", or for the small window | Left out: the first is what happens with no rule, and there is no small window yet (D13) |
| A rule with nothing to look for, or more than a rule may have | Left out |
| A rule the same as one before it | Left out: one rule is never there twice |
| Rules past the two hundred there may be, with those there are | Left out: the first that fit are kept |

They are written with the Spaces, in the one writing: all of it or none.

**What is said before anything is made** gains a count, how many rules would be kept; `import.link_rules`, which counted every rule of a file as left out, counts those that would not be kept, for whichever of the reasons above.

## 4. The contract

**1.76, as built** (within v1 it only adds):

- **`QueryLinkRules {}`** → **`LinkRules { rules }`**: each rule's id, what it looks for, how, and its Space, in the order they are tried.
- **`AddLinkRule { pattern, how, space_id }`** → **`LinkRuleAdded { id }`**, or one of the codes of §3.5. `how` is `LinkRuleHow`: contains, or is.
- **`RemoveLinkRule { id }`** → `Ack`, or `link_rule.unknown`.
- `OpenAddress` is as it was to a shell: what changes is where the core opens it.

What a rule looks for is redacted in logs.

**1.77, as built:** `ImportRead.link_rules` (085 §4), how many of a file's rules would be kept. `import.link_rules`, among what is left out, counts from 1.77 the rules that would not be.

## 5. In what order

1. **The core:** the store keeps the rules (its version goes up by one); the matching; the three requests; an address from outside sent to its Space. Tested with the scripted shell.
2. **The shells:** the page and the command, on each.
3. **The import:** a file's rules, with its Spaces (085, 086).
4. **The gate,** after each.

### 5.1 Step 1, as built

**What a rule means** (`wt-core`, `link_rule.rs`): no I/O, as everything there. A rule's text is tidied to one line; "contains" looks in the address as the core writes it, both in small letters; "is" writes the rule's text as an address, and compares the two without scheme, `www.` and last `/`.

**The store** (`wt-store`, `link_rule.rs`; version 21): a table of rules, each with what it looks for, how, and its Space, numbered in the order they were added, a number never used twice. The same rule is not kept twice; a rule for a Space there is not is refused by the database.

**The requests** (`wt-app`, `link_rules.rs`). The rules are read from the store each time they are wanted: there are at most two hundred, and an address comes from outside when a person presses a link in another app. Nothing of them is held in the model.

**An address from outside** (`wt-app`, `app.rs`, `open_address`). Once it is known to be an address of the web, the first rule that means it is looked for; where its Space is not the one the window shows, the window is shown that Space as `SwitchSpace` shows it (the Space's tabs that are past its time are tidied first, 049, for it may have been away, 061), but its tab in front is not woken: the link's page is what comes in front. The address is then opened as before, after the tab in front of the Space it opens in, and what Guard takes off it is by that Space's switch. A private window is shown no Space by the model, and is refused the address as it was.

### 5.2 Step 2, as built

**The model** (Apple: `WTUI`, `LinkRulesModel.swift`; Android: `ui/LinkRules.kt`). The rules and the Spaces as the core said them; the text being typed, the way of looking and the Space that are chosen; and why a rule was refused. Nothing is said until the core has answered both questions: not that there are no rules. A rule is sent with its text as it was typed; taken, the field is emptied (unless something else has been typed meanwhile) and both are asked for again; refused, nothing changes. A rule taken away is gone from the page at once, and the rules are then what the core says. An answer to anything but the last question is not shown, nor one that comes for a page that has gone. A rule whose Space the page was not told of says nothing until it has been.

**The page** (Apple: `LinkRules.swift`; Android: the same file as its model). Drawn from the model. A rule's sentence and a Space's shown name are the model's and the app's own helper's, not the view's.

**The command** is in the command bar's commands (`links.rules`), not in a private window's, and opens the page over the window; the page is told which Space the window shows.

### 5.3 Step 3, as built

**The reader** (`wt-ffi`, `import.rs`) hands a file's rules over as the file says them: what each looks for, whether "equals", and the Space it names, where it is a rule for a Space; a rule for the Space last used, or for another app's small window, names none, whatever number the file has beside it.

**The rule** (`wt-app`, `import.rs`). When the plan of a file is made, to say what it holds and again to make it, the file's rules are gone through in its order: one is kept when it names a Space of the file that would be made, has text a rule may have (by `wt-core`'s own tidying), is not one already kept of this file, and there is still room beside the rules there are, counted then. The rest are counted under one code.

**The store** (`wt-store`, `import.rs`) writes the rules kept after the Spaces, in the one writing, each for the Space made of the one it names. A rule for a Space that is not among those made, or the same rule twice, is refused, and nothing of the file is then made.

**The shells** gain a line among the counts ("Link rules: 4"); the line for what is left out says "Link rules that could not be kept". Nothing else of a shell changes.

## 6. Decisions

**All of these are recommendations.** The first column is the recommendation.

| # | Recommendation | Why | Other ways |
|---|---|---|---|
| D1 | A rule names a Space, and nothing else yet | It is what there is to send a link to; an engine and the Quick window are not built | Wait for both, and build rules once |
| D2 | Rules are for an address that comes from another app | It is where a person cannot say where a link should go; inside WebTiger they are already somewhere | Every new tab: a link in a page that matches jumps to its Space, which moves a person without their asking |
| D3 | The first rule that matches, in the order they were added | It can be said in a sentence, and seen in the list | The longest match; or the newest rule first |
| D4 | "Contains" and "is", neither minding capitals; "is" does not mind the scheme, `www.` or a last `/` | A person writes `example.com/board`, and means the page | Exact text, to the letter: rules that do not match and nobody sees why. Or patterns with `*`: more to learn, and to get wrong |
| D5 | The window shows the rule's Space, with the new tab in front | The person pressed a link: they should see its page | The tab opens in its Space unseen, and the window stays: the link seems to have done nothing |
| D6 | A private window is not moved by a rule | It has no Space, and nothing of it is kept | — |
| D7 | Two hundred rules at most | A list a person can read; every one is tried for every link | No limit |
| D8 | A rule is added and taken away; not changed, and not moved | The least that is whole. The page can change one by taking it away and adding another | Editing and ordering now |
| D9 | The command is "Link Rules", in the command bar | It is where every command is; there is no window of settings yet | A menu's item on the Mac too; or a row in a settings window, when there is one |
| D10 | A rule is said as a sentence | "Addresses that contain “x” open in Work" needs no legend | Three columns: text, how, Space |
| D11 | The Space is chosen from the list of Spaces, the one the window shows first | A rule is most often made for where one is | No Space chosen until the person chooses |
| D12 | A private window has no page for rules | Nothing of a private window is kept, and no rule sends it anywhere | The page there too, as Guard's rules are: they hold in a private window, and these do not |
| D13 | A file's rule for the small window, or for "the Space last used", is left out and counted | Neither names a Space; the first is not built, and the second is what happens with no rule | Kept, to mean something when there is a small window |
| D14 | The page says one number for the rules not kept, whatever the reason | Five reasons, each rare, are five lines nobody reads | A code and a line for each |

## 7. Tests

**What a rule means** (`wt-core`, 4). A rule's text is one line with something in it, as long as may be in characters and no longer. "Contains" finds the text anywhere in the address whatever its capitals, and not what is not there. "Is" means the same address whatever its scheme, its `www.`, its last `/` and its capitals: not a part of it, not more than it, not another host; what follows a `?` is part of it. A host in another alphabet and a path with a space in it are compared as the core writes them, with a scheme typed or not; text that is no address means none.

**The store** (`wt-store`, 3): rules are kept in the order they were added, the same one never twice, one that differs in any of its three things being another; one taken away leaves the rest in their order, and a number is not used again. A rule with no text, or for a Space there is not, is refused and nothing is added. Rules are there when the store is opened again, and a store from before there were rules gains the table.

**Through the contract, with the scripted shell** (`wt-app`, `tests/link_rules.rs`, 7; and 1 in `tests/put_away.rs`). The rules are asked for, added and taken away, and said in the order they were added, each text kept as one line. A rule that cannot be is refused by its code and nothing is added: no text, too long, no way of looking or one never heard of, a Space there is not, a rule there already however it was typed; two hundred and no more, a rule that is there still said to be there, and room again when one is taken away. An address from another app opens in the Space its rule names, which the window then shows: in a new tab in front, after the tab that was in front of that Space, with that Space's logins; only the link's page is loaded; the Space the window showed has its row as it was; an address no rule means opens where the window is, and so does one whose rule names the Space the window shows. The first rule that means an address is the one, in the order they were added, and with it taken away the next. Nothing else is sent anywhere: not what is typed, not a tab a person opens, not what is no address of the web, and not a private window, which is refused as it was. What Guard takes off an address from outside is said by the Space it opens in. Rules are there after a quit, and send an address as they did. A Space that was away is tidied as a rule shows it: no tab shows and then goes.

**The page's model, against a core whose answers the test holds back** (Apple: `LinkRulesModelTests`, 8, on the Mac and the iPhone simulator; Android: `LinkRulesModelTest`, 7, on the JVM). The Spaces and the rules are asked for, and until both are answered nothing is said, not that there are no rules, and nothing can be added whatever is typed. Each rule is a sentence, the Space the app made by the shell's word for it; a new rule names the Space the window shows until another is chosen, and the first Space where the window's is not among them. With no rules the page says so; a rule for a Space nobody has said of says nothing, and the page does not then say there are none. A rule is sent as it was typed, with the way and the Space that were chosen, once and not twice; taken, the field is emptied and both are asked for again, and the choices stay as they were left. A refused rule is said by its code, with what was typed kept and nothing asked again; a core that answers with the error says the same; one that answers with something else, or that nothing reaches, could not add the rule; each code has its own words, and one never heard of those of a rule that could not be added. What is typed while a rule is on its way is not emptied away. A rule taken away is gone at once, an older answer is not shown over it, and whatever the core answers the rules are asked for and are what it says. A page that has gone shows nothing of what is answered after, and asks nothing more. The command opens the page in a window that keeps what it has; a private window, and one that is not open, have neither.

**The page in the window, against a scripted core** (Android: `LinkRulesTest`, 7, on the JVM). The command's row opens the page, which asks for the Spaces and the rules; the rules are said as sentences in their order; with nothing typed there is nothing to add; the first way of looking and the Space the window shows are marked as chosen. A rule is added with the way and the Space that were pressed, and is the last of the rules. Each refusal is said in its own words with what was typed kept. A rule is taken away by its "Remove", which says which rule it is for, and with none the page says so. "Done" and the system's Back put the page away and nothing else, and the page opened again is a new one. A page put away before the core has answered a rule taken away asks nothing more when the answer comes. A private window, and one not open, have no page. The command bar's tests on both shells hold the command among the others, by its words, and not in a private window.

**Pictures** (18, each looked at): no rules; three rules, one with text and a Space's name longer than the page is wide, and one for the Space with no name; and a rule refused, still in the field. Light and dark, on the Mac, at a phone's width, and on Android.

**The app, in fake mode, with the real core and the real engine** (`LinkRulesTests`, 1, on the Mac and the iPhone simulator). A Space is made, which the window shows; on the page of rules, opened by its command, there are none, and nothing to add until something is typed; a rule is added, and is said as a sentence that names the Space the window shows. The window is shown the first Space again. An address then comes as one from another app does (the core opens it by itself, as fake mode can, 063): the window shows the rule's Space, with the link's page, loaded once. On the page again the rule is there; the same rule is refused in words, and Apple's accessibility audit of the page passes; with the other way of looking and the other Space pressed, what is in the field is added as another rule, said as such; and each is taken away, until there are none.

**Android, through the real core on the JVM** (`ThroughTheCoreTest`, 1). The window's model makes a Space and shows the first again; the page's model, with the real core behind it, adds a rule for the Space that was made: the page says it as the core keeps it, and the same again is refused by the core's code. An address handed to the window's model as one from another app is: the window is told it shows the rule's Space, and the page is made there with that Space's logins. One no rule means, and the first once its rule is taken away, open where the window is.

**Android, on the emulator** (`AppLinkRulesTest`, 1; Android 16, in fake mode, the real core and the real WebView). The command, found by its words, opens the page; a rule is added for the Space the window shows, and said as a sentence; the same again is refused in words; it is taken away, and the core has none. Android's accessibility checks pass over the page in each state. The test leaves the core, which every test of the suite shares, with no rule. **By hand, on the emulator, once** (2026-12-01): a Space made, a rule made for it on the page, the first Space shown again, and a link handed to the app as another app hands one (`am start -a android.intent.action.VIEW`, to an address on this device that nothing serves): the window showed the rule's Space, with the address in a new tab in front; a link no rule means opened where the window was.

**A file's rules** (step 3). **The core, through the contract** (`wt-app`, `tests/import.rs`, 2 more; others carry rules now): a file's rules that name one of its Spaces are kept with them, in the file's order, after a rule there was: "equals" as "is", the text as one line; those for no Space, with nothing to look for, with more than a rule may have, the same as one before, or for a Space the file has not, are counted and not kept, and one that differs only by its capitals is another rule; reading makes none; and an address that then comes from another app is sent by a rule of the file to the Space made of the one it named. They are kept as far as there is room beside the rules there are, as it is when the Spaces are made and not when the file was read; with no room a file's Spaces are made all the same. With no room for a rule's Space the rule is not kept; after a quit the rule is in the store. **The store** (`wt-store`, 1 more): a file's rules are written with its Spaces after the rules there are, in their order, each for the Space made; and a file that cannot be written whole, a rule for a Space not among those made, and the same rule twice, each leave no Space and no rule. **The reader** (`wt-ffi`, 1 more): each rule with the Space it names, or none. **Through the C functions** (the test of 085): a portable file's rule for its Space is a rule for the Space made of it, and the one for a small window is counted. **The shells:** the models' tests hold the new line, and the 6 pictures of what a file holds were taken again and looked at. **The apps** (`ImportTests`, on the Mac and the iPhone simulator): the page says "Link rules: 1" and "Link rules that could not be kept: 1"; after "Import", the page of link rules says the file's rule, for the Space made of the one it named. **Android:** the same through the real core on the JVM (`ThroughTheCoreTest`), and the count on the emulator (`AppImportTest`).

**A file's rules, broken on purpose** (2026-12-01): 27 changes to the core's part, each of which fails a test: which rules are kept (12), what is said and what is made (4), the store's writing (5), the reader (6).

**The shells, broken on purpose** (2026-12-01). **Apple's:** 51 changes, each of which fails a test: 46 to the model and the command, against the model's tests (what can be done and what is said, 11; asking, 6; adding, 14; taking away, 6; words and the way to the page, 9); and 5 that only the app can see (the page not asking when it opens, the page told another Space is shown, each choice pressed and not chosen, "Remove" doing nothing), against the Mac's UI test. **Android's:** 64 changes, each of which fails a test on the JVM (what can be done and what is said, 9; asking, 6; adding, 14; taking away, 7; the page as drawn, 19; the window's model, the command and the window, 9). Four were missed at first. One showed a condition that could never matter, on both shells: nothing can be added before the core has said what the Spaces are, for there is then no Space to name, and asking as well whether it had answered changed nothing; it was taken out. Three have tests now: on Apple's side nothing checked that nothing can be added before the Spaces are known; on Android's the test of an answer out of date did not make one that was (the scripted core answered after the rule had gone), and nothing checked that the page tells its model it has gone. That last is tested on Android only: on Apple's shells the page's telling its model so is not held by any test.

**Broken on purpose** (2026-12-01): 48 changes to the core's part, each of which fails a test. What a rule looks for (6); whether a rule means an address: capitals, the scheme, `www.`, the last `/`, a typed scheme, "is" that is not "contains" (13); the store: the order, how, the same rule twice, taking away, what the table refuses, a number not used again (10); the requests: each refusal, two hundred, what is said (13); an address sent by a rule: the first that means it, how each rule is tried, the tab's place, and a Space that was away tidied (6). One was missed at first and has a test now: a rule's number was used again once the last rule had been taken away. Two lines were taken out before the run for changing nothing a test could see: a second asking whether the window is private, which the model answers by itself; and a rule's text that is no address kept as text to compare, where it could be compared with no address that comes.

## 8. What is not verified

- **A real link from another app, on a Mac, an iPad or an iPhone:** not tried. In the apps' tests the address comes as fake mode has the core open one, which is the core's own path for an address from outside and not the system's handing of one to the shell (031 tests that).
- **Android, the window moved to another Space by a rule, in a test on a device:** not done: the device suite makes no Space (085 §8). It is seen through the real core on the JVM, and was done once by hand on the emulator (§7). A phone has run none of it.
- **Many Spaces:** the page has a row for each; with thirty-two it is a long page, and was not looked at.
- **An iPad:** the page is the iPhone's and the Mac's; it was not run on the iPad simulator.
- **Several windows** (the Mac, an iPad): the window that is handed the address is the one that shows the rule's Space. Whether another window that shows that Space already should be the one is not decided, and not built.
- **A real link from another app** on any system, with a rule: not tried.

## 9. Done checklist

- [ ] The owner's word on §6.
- [x] The core (step 1): contract 1.76, the store's version 21.
- [x] The shells (step 2): the page and the command on the Mac, the iPad, the iPhone and Android, with the tests of §7.
- [x] The import (step 3): contract 1.77.
- [x] The gate, over the whole: every stage of `Tools/test.sh all` green, and `android-device`, on 2026-12-01: `lint`, `core` (1086, and the strings tool's 24), `unit` (592 on the Mac), `build`, the Mac's UI suite (88), `ios` (569 on the iPhone simulator), the iPhone's UI suite (77), `android` (694 and 43 on the JVM) and `android-device` (271 on the emulator). (A first run stopped at the Mac's UI suite, 87 of 88: in a test of Guard's panel a press was lost. It was put down to that test, which was made to wait, and the whole gate was run again on that head and is the one counted here. The cause was not the test's, as a later run showed: the panel moved by itself under a press, and has been mended, [078](078-the-guard-mark-and-its-panel.md) §7.)
- [x] The gate over the shells' page: every stage of `Tools/test.sh all` green, and `android-device`, on 2026-12-01: `lint`, `core` (1082, and the strings tool's 24), `unit` (592 on the Mac), `build`, the Mac's UI suite (88), `ios` (569 on the iPhone simulator), the iPhone's UI suite (77), `android` (694 and 43 on the JVM) and `android-device` (271 on the emulator).
- [x] The gate over the core: every stage of `Tools/test.sh all` green, and `android-device`, on 2026-12-01: `lint`, `core` (1082, and the strings tool's 24), `unit` (583 on the Mac), `build`, the Mac's UI suite (87), `ios` (560 on the iPhone simulator), the iPhone's UI suite (76), `android` (677 and 43 on the JVM) and `android-device` (270 on the emulator).
