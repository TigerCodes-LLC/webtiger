# 106 — Sharing a page (W7)

| | |
|---|---|
| **Status** | **The core and the contract built (step 1, contract 1.91); no system offers Share… yet.** The recommendations of §6 are put to the owner in 000 §11.1, and built on until they say otherwise |
| **Phase** | W7 of [000](000-master-plan.md) §9: "share in and out". This is the "out": a page sent from WebTiger to another app, by the system's own way of sharing. The "in", another app sharing an address or words with WebTiger, is a feature of its own (§2) |
| **Builds on** | [068](068-link-cleaning.md): an address without what follows a click, and Guard's switches over it. [105](105-printing-and-pdf.md): the page the window shows, and a screen of the system's that fake mode never shows. [018](018-link-in-new-tab.md): the app's own clipboard in fake mode. [048](048-the-command-bar.md): the command bar. [034](034-the-macs-menus.md): the Mac's menus. [037](037-private-windows.md): what a private window keeps |
| **Last updated** | 2026-12-08 |

## 1. User story

On my Mac I choose File > Share…, pick Messages, and the page I am reading goes to a friend: its address, without the parts that are there to follow my click from one site to another, and its title. On my iPhone, "share" typed in the field at the top offers Share…, and the system's share sheet comes up with the page in it. On my Android phone the same, with Android's own.

## 2. What is in it, and what is not

In it:

- **The person's command, Share…,** for the page the window shows: over a Site, its Preview's page while there is one; in split view, the page that has the focus; in a Quick window, its one page. On a Mac, in the File menu and in the command bar; on the iPhone, the iPad and Android, in the command bar, since a phone's row of buttons has no room for another.
- **The core decides** which page may be shared, and what is shared of it: its address and its title.

Not in it:

- **Sharing in:** another app sharing an address or words with WebTiger, by Android's share sheet, an iPhone's, or the Mac's Services menu. What other apps hand over today comes by other ways ([028](028-search-from-other-apps.md), [031](031-links-from-other-apps.md)); the rest is a feature of its own, after this one.
- **A link's address shared from its menu** (a link pressed and held). Only the page.
- **Several tabs, a selection, a picture,** or the page as a file (a PDF is [105](105-printing-and-pdf.md)'s).
- **A button in the window** for it, on any system.
- **Windows.** No code is written for it until it can be built there.

## 3. The design

### 3.1 What may be shared

- **A page of the web whose address has committed,** while the address field shows that address as the page's ([001](001-foundations.md): the address field never lies): an `http` or `https` page. Not an empty tab, nor a page that is not the web's (`about:blank`), nor a failure in a page's place, a certificate's error ([021](021-certificate-errors.md)), or a page whose renderer has gone. Nor while an address the person typed or chose is on its way: the field shows that address until its page commits, and what is shared is the page the field says, or nothing. A load the page starts by itself leaves the page's own address in the field, and the page is shared, as a page still loading may be printed (105 D6).
- **The page the window shows,** as for printing (105 §3.1): its tab in front; in split view, the page that has the focus; over a Site, its Preview's page while there is one; in a Quick window ([101](101-the-quick-window.md)), its one page.
- **It is awake.** A tab asleep ([053](053-a-tab-sleeps-by-itself.md)) wakes as it comes in front; until its page has committed again, its address is on its way, and nothing is shared.
- **In a private window too** (D5): sharing is the person's own act, as saving a file is there (105 D7). Nothing of it is kept.
- **Said in the window's snapshot** (`share`): what the page the window shows would be shared as, or nothing where it may not be. A shell offers Share… where there is something, and shows the system's sharing with it. Nothing is asked of the core, and nothing comes back to it: which app took the page, or that the person thought better of it, is the person's, and is neither kept nor said.

### 3.2 What is shared

- **The address,** without what follows a click: the parameters of [068](068-link-cleaning.md)'s list taken out, under Guard's switches for the page's site, as a link of the page that leads to another site is cleaned (D1). An address that leaves for another app is cleaned by the list one that comes from another app is cleaned by (068 §3), but under the page's own switches: it leaves from a page, and the page's site has a say, as it has for the page's links. Where Guard is off for the site, or nothing of the list is in it, it is the page's address to the letter. The address field goes on showing the page's own address.
- **The title:** the page's title as its tab shows it; where it has none, its site (the registrable domain), as 105 §3.2 names a print job (D2). It goes with the address as its subject: the system's sharing shows it, and an app that takes a subject, as a mail does, takes it. Nothing of the address is put in it.

### 3.3 On Apple's systems

- **A Mac:** Share… in the File menu, above Save as PDF, and in the command bar: each shows the system's picker of the ways to share (`NSSharingServicePicker`), at the top of the window, with the address and the title as its subject. Grey where nothing may be shared. Not a submenu of those ways, as Safari has (D3): it would carry the page's title, and the menu bar would be made again with every title the page says ([034](034-the-macs-menus.md) D5); one item needs to know only whether there is something to share.
- **The iPhone and the iPad:** Share… in the command bar shows the system's share sheet (`UIActivityViewController`): a sheet on an iPhone, and on an iPad a popover from the address field.

### 3.4 On Android

Share… in the command bar starts the system's share sheet (`Intent.createChooser` over `ACTION_SEND` of `text/plain`): the address as the text, the title as the sheet's preview's title (`EXTRA_TITLE`) and as the subject (`EXTRA_SUBJECT`). It is another app's screen, started from the window, as Android starts every activity.

### 3.5 Fake mode

No test may put a dialog of the system's on the screen, or start another app: the system's sharing is both. So **fake mode never shows it.** What would be shared goes to the app's own clipboard instead, as a link fake mode copies does (018): no person's clipboard is touched, nothing is started, and a test reads what would have been shared there. The system's sharing is seen by hand (§8).

## 4. The contract

Contract 1.91, adding only:

| What | Kind | What it carries |
|---|---|---|
| `WindowSnapshot.share` | Field | A `ShareView`: `url` (redacted), the address to share, and `title` (redacted). Not there where the page the window shows may not be shared |

## 5. In what order

1. **The core and the contract:** §3.1 and §3.2, tested headless through `FakeShell`.
2. **Apple's systems:** the Mac's File menu and the command bar, then the iPhone's and the iPad's, with the window's model's tests and the UI suites.
3. **Android:** the command bar, with the window's tests on the JVM and the device suite.

## 6. Decisions

| # | Question | Recommended | Other choices |
|---|---|---|---|
| D1 | The address shared | Without what follows a click (068's list), under Guard's switches for the page's site, as the page's links to other sites are cleaned: it is for somewhere else | As it is, to the letter, as Safari and Chrome share it |
| D2 | The title | Shared with the address, as its subject | The address alone |
| D3 | Where on a Mac | Share… in the File menu, showing the system's picker, and in the command bar. A submenu of the system's ways, as Safari has, would be made again with each title the page says (034 D5) | Safari's submenu; a button in the window's toolbar as well |
| D4 | Where on a phone, an iPad and Android | The command bar: a phone's row of buttons has no room for another | A button of its own |
| D5 | A private window's page | May be shared: it is the person's act, and nothing of it is kept | Never |

## 7. Tests

The core's are written (step 1); the rest are planned.

- **The core** (through `FakeShell`): what may be shared (a committed page of the web, and one loading something by itself; not an empty tab, `about:blank`, a failure, a certificate's error, a renderer gone, an address the person sent on its way over a page, a tab waking); the page the window shows (a Preview's, a split's page in use, a Quick window's; not a tab behind); a private window's; the address without what follows a click, and to the letter where Guard is off for the site (by the site's switch, the Space's or everywhere's) or there is nothing to take out; the title, trimmed, or the site where there is none; the window told again when the title or a switch changes.
- **The window's model, on Apple's systems and on Android** (against a scripted core): Share… offered where the core says what to share and not otherwise, and handed what the core said; fake mode's way puts it on the app's own clipboard.
- **The UI suites:** on a Mac, File > Share… there for a page and grey for an empty tab; Share… in the command bar in fake mode, the page's address without its tracking parameter on the app's own clipboard. On the iPhone, the command bar's Share… for a page and not for an empty tab. On Android, on a device in fake mode, the same, read from the session's own clipboard, with nothing started.
- **The words:** the command's ("Share…"), in `Localization/strings.json`.

## 8. What is not verified

- **The system's sharing,** on every system: seen by hand, never by a test.
- **What each app that takes a page does with its title.**

## 9. Done checklist

- [ ] The owner's word on §6.
- [x] The core and the contract (step 1): contract 1.91; `share.rs` in `wt-app`, 11 tests; 9 mutants of the rule, each caught by the test meant for it.
- [ ] Apple's systems (step 2).
- [ ] Android (step 3).
- [ ] The gate over each step. Step 1's, gate 137, on 2026-12-08, every stage on its first run: `lint`, `core` (1329, 11 of them new, and the strings tool's 30), `unit` (703 on the Mac), `build`, the Mac's UI suite (116), `ios` (675 on the iPhone simulator), the iPhone's UI suite (88), `android` (792 and 45 on the JVM, as Gradle's cache had them from a run before the commit over the same inputs, the core's library among them) and `android-device` (293 on the emulator).
- [ ] 000's W7 paragraph and 001, as each step is built.
