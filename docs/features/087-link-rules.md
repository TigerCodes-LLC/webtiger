# 087 — Link rules: a link from another app opens in the Space its rule names (W7)

| | |
|---|---|
| **Status** | **Designed, not built.** |
| **Phase** | W7 of [000](000-master-plan.md) §9 ("link rules"), begun ahead of the rest of W7 for the same reason [085](085-an-imported-file-becomes-spaces.md) was: a file written from Arc has them, and until there are rules here the import can only count them |
| **Contract** | To come (§4): the rules asked for, one added, one taken away |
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
- **Is:** the address and the text are the same once each is written without its scheme (`http://`, `https://`), without `www.` before its host, and without a `/` at its end; capitals do not count. So `Example.com/board`, `https://example.com/board/` and `http://www.example.com/board` are one address to a rule (D4).

### 3.4 What a rule does

The window the address was handed to shows the rule's Space, as when a person chooses that Space; and the address is opened there as 031 opens one: a new tab after that Space's tab in front, in front (D5). What Guard takes off an address that comes from outside (068) is taken off by the switch of the Space it opens in.

- **No rule matches:** as before: in the Space the window shows.
- **The Space the window shows is the rule's:** as before.
- **A private window** is never sent to a Space by a rule: it has none (D6). No shell hands it an address from outside (037).

### 3.5 How many, and what is refused

At most two hundred rules (D7). Adding is refused with a code: nothing to look for (`link_rule.pattern_empty`), too long (`link_rule.pattern_long`), a Space there is not (`space.unknown`), as many rules as there may be (`link_rule.too_many`), a rule that is there already, the same in all three things (`link_rule.exists`). Taking away one that is not there: `link_rule.unknown`.

Spaces are not removed (085 §2), so a rule's Space is always there. When Spaces can be removed, a rule goes with its Space.

## 4. The contract

To come, within v1:

- **`QueryLinkRules {}`** → **`LinkRules { rules }`**: each rule's id, what it looks for, how, and its Space, in the order they are tried.
- **`AddLinkRule { pattern, how, space_id }`** → **`LinkRuleAdded { id }`**, or one of the codes of §3.5.
- **`RemoveLinkRule { id }`** → `Ack`, or `link_rule.unknown`.
- `OpenAddress` is as it was to a shell: what changes is where the core opens it.

What a rule looks for is redacted in logs.

## 5. In what order

1. **The core:** the store keeps the rules (its version goes up by one); the matching; the three requests; an address from outside sent to its Space. Tested with the scripted shell.
2. **The shells:** the page and the command, on each.
3. **The import:** a file's rules, with its Spaces (085, 086).
4. **The gate,** after each.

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

## 7. Tests

With each step.

## 8. What is not verified

Written as it is built.

## 9. Done checklist

- [ ] The owner's word on §6.
- [ ] The core (step 1).
- [ ] The shells (step 2).
- [ ] The import (step 3).
- [ ] The gate.
