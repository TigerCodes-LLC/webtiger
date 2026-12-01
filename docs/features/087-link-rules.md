# 087 — Link rules: a link from another app opens in the Space its rule names (W7)

| | |
|---|---|
| **Status** | **The core's part is built; no shell has a page for rules yet, and the import does not read a file's.** The core keeps the rules, says them, adds one and takes one away (contract 1.76; the store's version 21), and an address another app hands over opens in the Space of the first rule that means it, which the window then shows. Tested with the scripted shell, through the contract. Until a shell has the page, a rule can be made only through the contract: nothing a person can press makes one. |
| **Phase** | W7 of [000](000-master-plan.md) §9 ("link rules"), begun ahead of the rest of W7 for the same reason [085](085-an-imported-file-becomes-spaces.md) was: a file written from Arc has them, and until there are rules here the import can only count them |
| **Contract** | **1.76** (§4): the rules asked for, one added, one taken away. The store is at version 21: a table of rules |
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

### 3.6 The page (step 2, designed; not built)

- **The command** is "Link Rules…", in the command bar, by its words (D9). It opens a page over the window. A private window has none (D12): a rule is kept, and sends a private window nowhere.
- **The page** says what a rule is for, in a sentence; then the rules, in the order they are tried, each as a sentence in the shell's words: "Addresses that contain “tracker.example.com” open in Work", "The address “example.com/board” opens in Work" (D10). Beside each, "Remove". With none, it says so.
- **Adding one:** a field for the text to look for; a choice of how ("The address contains it", "The address is exactly it"); a choice of the Space, from the Spaces there are, by their names, the one the window shows chosen at first (D11); and "Add Rule". A rule the core refuses is said in words (`error.link_rule.exists` and the like), and what was typed stays in the field.
- **"Done"** puts the page away.
- The page asks the core for the rules and for the Spaces when it opens, and for the rules again after each change. It decides nothing of a rule.

## 4. The contract

**1.76, as built** (within v1 it only adds):

- **`QueryLinkRules {}`** → **`LinkRules { rules }`**: each rule's id, what it looks for, how, and its Space, in the order they are tried.
- **`AddLinkRule { pattern, how, space_id }`** → **`LinkRuleAdded { id }`**, or one of the codes of §3.5. `how` is `LinkRuleHow`: contains, or is.
- **`RemoveLinkRule { id }`** → `Ack`, or `link_rule.unknown`.
- `OpenAddress` is as it was to a shell: what changes is where the core opens it.

What a rule looks for is redacted in logs.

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
| D9 | The command is "Link Rules…", in the command bar | It is where every command is; there is no window of settings yet | A menu's item on the Mac too; or a row in a settings window, when there is one |
| D10 | A rule is said as a sentence | "Addresses that contain “x” open in Work" needs no legend | Three columns: text, how, Space |
| D11 | The Space is chosen from the list of Spaces, the one the window shows first | A rule is most often made for where one is | No Space chosen until the person chooses |
| D12 | A private window has no page for rules | Nothing of a private window is kept, and no rule sends it anywhere | The page there too, as Guard's rules are: they hold in a private window, and these do not |

## 7. Tests

**What a rule means** (`wt-core`, 4). A rule's text is one line with something in it, as long as may be in characters and no longer. "Contains" finds the text anywhere in the address whatever its capitals, and not what is not there. "Is" means the same address whatever its scheme, its `www.`, its last `/` and its capitals: not a part of it, not more than it, not another host; what follows a `?` is part of it. A host in another alphabet and a path with a space in it are compared as the core writes them, with a scheme typed or not; text that is no address means none.

**The store** (`wt-store`, 3): rules are kept in the order they were added, the same one never twice, one that differs in any of its three things being another; one taken away leaves the rest in their order, and a number is not used again. A rule with no text, or for a Space there is not, is refused and nothing is added. Rules are there when the store is opened again, and a store from before there were rules gains the table.

**Through the contract, with the scripted shell** (`wt-app`, `tests/link_rules.rs`, 7; and 1 in `tests/put_away.rs`). The rules are asked for, added and taken away, and said in the order they were added, each text kept as one line. A rule that cannot be is refused by its code and nothing is added: no text, too long, no way of looking or one never heard of, a Space there is not, a rule there already however it was typed; two hundred and no more, a rule that is there still said to be there, and room again when one is taken away. An address from another app opens in the Space its rule names, which the window then shows: in a new tab in front, after the tab that was in front of that Space, with that Space's logins; only the link's page is loaded; the Space the window showed has its row as it was; an address no rule means opens where the window is, and so does one whose rule names the Space the window shows. The first rule that means an address is the one, in the order they were added, and with it taken away the next. Nothing else is sent anywhere: not what is typed, not a tab a person opens, not what is no address of the web, and not a private window, which is refused as it was. What Guard takes off an address from outside is said by the Space it opens in. Rules are there after a quit, and send an address as they did. A Space that was away is tidied as a rule shows it: no tab shows and then goes.

**Broken on purpose** (2026-12-01): 48 changes to the core's part, each of which fails a test. What a rule looks for (6); whether a rule means an address: capitals, the scheme, `www.`, the last `/`, a typed scheme, "is" that is not "contains" (13); the store: the order, how, the same rule twice, taking away, what the table refuses, a number not used again (10); the requests: each refusal, two hundred, what is said (13); an address sent by a rule: the first that means it, how each rule is tried, the tab's place, and a Space that was away tidied (6). One was missed at first and has a test now: a rule's number was used again once the last rule had been taken away. Two lines were taken out before the run for changing nothing a test could see: a second asking whether the window is private, which the model answers by itself; and a rule's text that is no address kept as text to compare, where it could be compared with no address that comes.

## 8. What is not verified

- **Any shell:** none has a page for rules, and none was changed. A shell hands an address from another app to the core as it did (031); that the window then draws the other Space is what every shell does when the core says the window shows it, and was not run in an app for this.
- **Several windows** (the Mac, an iPad): the window that is handed the address is the one that shows the rule's Space. Whether another window that shows that Space already should be the one is not decided, and not built.
- **A real link from another app** on any system, with a rule: not tried.

## 9. Done checklist

- [ ] The owner's word on §6.
- [x] The core (step 1): contract 1.76, the store's version 21.
- [ ] The shells (step 2).
- [ ] The import (step 3).
- [ ] The gate, over the whole.
- [x] The gate over the core: every stage of `Tools/test.sh all` green, and `android-device`, on 2026-12-01: `lint`, `core` (1082, and the strings tool's 24), `unit` (583 on the Mac), `build`, the Mac's UI suite (87), `ios` (560 on the iPhone simulator), the iPhone's UI suite (76), `android` (677 and 43 on the JVM) and `android-device` (270 on the emulator).
