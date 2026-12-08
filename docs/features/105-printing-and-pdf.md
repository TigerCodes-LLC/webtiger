# 105 — Printing a page, and saving it as a PDF (W7)

| | |
|---|---|
| **Status** | **Designed; not built.** The recommendations of §6 are put to the owner in 000 §11.1, and built on until they say otherwise. |
| **Phase** | W7 of [000](000-master-plan.md) §9: "print and PDF". [016](016-page-dialogs.md) §2 left printing for later; [034](034-the-macs-menus.md) §2 lists print among the commands there were not yet |
| **Builds on** | [013](013-downloads.md): a file's name, the place downloads go, their records and their list. [016](016-page-dialogs.md): what a page asks of the person, and when it is shown. [006](006-new-windows.md): a page that closes the tab it opened. [037](037-private-windows.md): what a private window keeps. [084](084-split-view.md): the page that has the focus. [048](048-the-command-bar.md): the command bar |
| **Last updated** | 2026-12-07 |

## 1. User story

On my Mac I press ⌘P on my bank's statement, and the system's print panel comes down from the window's title bar: I print it, or keep it as a PDF from the panel's own menu. On an airline's page I press "Print boarding pass", and the same panel comes. Save as PDF, in the File menu, puts the page in my Downloads, in pages, named by its title, and it is in the Downloads list as anything I download is. On my iPhone, "print" typed in the field at the top offers Print and Save as PDF. On my Android phone, Print… opens the system's printing, where "Save as PDF" is one of the printers.

## 2. What is in it, and what is not

In it:

- **The person's two commands,** Print… and Save as PDF, for the page the window shows. On a Mac, in the File menu (⌘P for Print…) and the command bar ([048](048-the-command-bar.md)); on the iPhone and the iPad, in the command bar, since a phone's row of buttons has no room for two more; on Android, Print… in the menu and the command bar, and the system's printing saves a PDF itself (§3.6).
- **A page's own `window.print()`,** which neither engine acts on for an app (§3.4), honoured within limits.
- **The core decides** which page may be printed, the names of the job and of the file, and which of a page's asks are honoured.

Not in it:

- **A print preview of WebTiger's own,** and choices beyond the system's panel. Page ranges, copies and paper are the panel's. Headers and footers are not printed, and nor are backgrounds: WebKit's `shouldPrintBackgrounds` keeps its default, which is Safari's.
- **A frame printed alone.** The engines' public interfaces print the whole page: a frame's ask, where it is honoured, prints the page it is in.
- **A Preview's page** ([100](100-preview.md)): printed once it is kept as a tab.
- **On Android, Save as PDF as a command of its own.** The WebView gives its pages to the system's printing and to nothing else through a public interface (§3.6).
- **Several tabs at once, or a selection.**
- **Windows.** No code is written for it until it can be built there.

## 3. The design

### 3.1 What may be printed

- **A page of the web that has committed:** an `http` or `https` page, once the address field shows it as the page's ([001](001-foundations.md): the address field never lies). Not a tab with no page yet, nor anything the app draws in a page's place: a failure, a certificate's error ([021](021-certificate-errors.md)).
- **While it is still loading,** as Safari and Chrome allow: the engine prints what is there.
- **The page the window shows:** its tab in front; in split view, the page that has the focus, as ⌘L and ⌘F take it; in a Quick window ([101](101-the-quick-window.md)), its one page.
- **One at a time in a window.** While a print, or a PDF being made, is open in a window, the commands there are refused (`print.busy`), and a page's ask is dropped.
- **Said in the window's snapshot:** whether the page in front may be printed (`printable`), so that a shell makes its commands unavailable without asking. Asked all the same, the core refuses with `print.no_page`.

### 3.2 The names

- **The job's name,** which the system shows in its panel and keeps in its list of jobs, is the page's title as its tab shows it; where it has none, its site (the registrable domain). Never the whole address: an address can hold what a person typed, or a token.
- **In a private window, the job has no name of the page's** (decision D3): the system keeps a list of what it printed, and a private window must not add a page's title to it. The shell names the job with a word of its own, "WebTiger".
- **The PDF's file** is named as the job is, made safe by 013 §4's rules, and ending `.pdf`. Where a file of that name is there already, the shell adds " (2)", as for a download.

### 3.3 Save as PDF is a download

The core writes a download's record, as 013 does for a file a page offers: named as §3.2 says, of kind `application/pdf`, from the page's site, in the list of the window's login set (a private window's in its own list, in memory, never written: 037). The download is named by the shell, as every download is (its own number, given in the request), and the core asks the shell to save the page as that file (`SavePdf`). The shell has its engine lay the page out in pages, as for printing, on the system's paper (A4 or US Letter, as the system says), writes the PDF into the system's place for downloads (in fake mode, a folder of the engine's own among the temporary files, as 013's are), and says how it ended as for any download: `DownloadFinished`, with the name it was saved under, or `DownloadFailed`, with a code. The person finds it in Downloads, opens it from there ([030](030-open-a-download.md)), and takes it off the list as any other.

### 3.4 A page's own print()

Neither engine does anything with a page's `window.print()` for an app, through its public interfaces. WebKit hands it to a delegate method that is not public, and an app's `WKUIDelegate` has nothing for it. Android's guide to printing says that a page's script cannot start printing. So each adapter adds a script, at the start of every document and in the page's own world, that makes `window.print` a function asking the shell; the engine says so to the core (`PrintAsked`), with the origin of the frame that asked and whether it is the page's top frame. Nothing new is given to a page: it could always ask, by calling `print()`.

The core honours an ask, by asking the shell for its panel as Print… does, only when all of these hold:

1. **The tab is the one its window shows** (in front, or the focused page of a split): the person sees the page that asked. A tab behind is not kept waiting, as its dialogs are (016): its ask is dropped.
2. **The ask is from the page's top frame, or from a frame of the page's own site.** Never from a frame of another site (an advertisement's), nor from an origin that is no site's (a sandboxed frame, which HTML forbids to print without `allow-modals`).
3. **Nothing else is open in the window:** no print, no PDF being made, no page dialog.
4. **The page has not asked too often.** After a page's first ask, each must come a while after the last print it asked for was closed: 2 seconds for its second, third and fourth, then 4, 8 and 16, and 32 from then on. The count begins again when the person prints. These are Chromium's waits, kept for the same reason (a page that asks in a loop must leave the person time to leave it); here they are measured from the panel's closing rather than from the ask, since a page's `print()` here does not wait for the panel (below), and begun again by another page as well.

A dropped ask is said to nobody. The page is not told, and nothing of it is logged; the core counts it, for the wait.

**`print()` returns at once.** In a browser it waits until the panel is closed; an adapter's script cannot make a page wait. Two things follow:

- **A page that closes itself after asking** (`print(); close();`, common in a receipt opened in a window of its own) is closed only when its print is done: the core holds the close (006) until the shell says the panel was closed.
- **A page that changes itself just after asking** (a class put on for printing, and taken off on the next line) is printed as it is when the engine lays it out. Not mended; said in §8.

### 3.5 On Apple's systems

- **A Mac:** Print… (⌘P) and Save as PDF at the foot of the File menu, as Safari has them, and in the command bar. Print… runs WebKit's print operation for the web view (`printOperation(with:)`), on the system's print settings, as a sheet on the window (`runModal(for:…)`), which says when it is closed and whether it printed. The operation's view is given the web view's frame before it runs: without it the view has none, and on macOS 26 the app is stopped there (thread 811901 of Apple's developer forums, where an Apple engineer suggested it, and it mended the stop). Save as PDF runs the same operation told to save to the file (`jobDisposition` `.save`, with its address), with neither the print panel nor the progress panel shown.
- **The iPhone and the iPad:** Print and Save as PDF in the command bar. Print hands the web view's print formatter (`viewPrintFormatter()`) to the system's printing (`UIPrintInteractionController`), shown from the button on an iPad and as a sheet on an iPhone. Save as PDF draws the same formatter page by page (`UIPrintPageRenderer`) into a PDF (`UIGraphicsPDFRenderer`), on A4 or US Letter as the region measures.
- **A page's print():** a script message handler in the page's world, which reports the frame's origin and whether it is the top frame (`WKFrameInfo`).

### 3.6 On Android

- **Print…** hands the WebView's print adapter (`createPrintDocumentAdapter(jobName)`) to the system's printing (`PrintManager.print`), which offers "Save as PDF" among its printers. The WebView is kept until the job is made, as Android's guide asks, and a WebView prints one job at a time.
- **No Save as PDF of WebTiger's own.** The adapter's pages are written only through callbacks whose makers are hidden from apps; no private interface is used.
- **When the system's printing is done** is not said to an app: the shell says the print closed when the app's window is in front again, with the job's state as `PrintJob` gives it.
- **A page's print():** a web message listener (`WebViewCompat.addWebMessageListener`) and a script at the start of every document (`addDocumentStartJavaScript`), as the adapter already hears which link a person pressed. A WebView without them leaves a page's `print()` doing nothing, as it does today.

### 3.7 Fake mode

No test may put a dialog of the system's on the screen, or start another app: the print panel and the system's printing on Apple's systems are such dialogs, and Android's printing is another app. So **fake mode never shows them.** Print… and an honoured ask are answered by the shell at once, as a panel closed without printing (`print.cancelled`). The UI suites test the commands and Save as PDF from end to end; the adapter suite tests Print's operation itself, run to a file with no panel; the panels are seen by hand (§8). Save as PDF in fake mode writes into fake mode's folder for downloads, as any download does there.

## 4. The contract

Contract 1.90, adding only:

| What | Kind | What it carries |
|---|---|---|
| `PrintPage` | Request | `tab_id`. Answered `Ack`, and the core asks for the panel (`ShowPrint`); or refused: `print.no_page`, `print.busy`, `tab.unknown` |
| `SavePageAsPdf` | Request | `tab_id`, and `download_id`: the shell's own name for the download it will be, as in `DownloadRequested` (013). Answered `Ack`, and the core writes the download's record and asks for the file (`SavePdf`); or refused as `PrintPage` is |
| `ShowPrint` | Host request | `web_view_id`, `job_name` (redacted; empty in a private window). Answered when the panel is closed: `Ack` where it printed, else a code (`print.cancelled`, `print.failed`) |
| `SavePdf` | Host request | `download_id`, `web_view_id`, `file_name` (redacted). Answered `Ack` once begun; it ends as a download does, with `DownloadFinished` or `DownloadFailed` |
| `PrintAsked` | Engine event | `origin` (redacted), and whether the frame that asked is the page's top frame (`top_frame`). Its web view is the event's |
| `WindowSnapshot.printable` | Field | Whether the page in front may be printed |

## 5. In what order

1. **The core and the contract:** the rules of §3.1–§3.4, tested headless through `FakeShell`.
2. **Apple's adapter:** the print operation, the PDF and a page's ask, in the adapter suite on the Mac and the iPhone simulator; then the Mac's commands, then the iPhone's and the iPad's, each with its UI tests.
3. **Android:** the adapter, the menu and the command bar, with the device suite.

## 6. Decisions

| # | Question | Recommended | Other choices |
|---|---|---|---|
| D1 | Where Save as PDF puts the file | In Downloads, as a download, without asking: one place, one list, and no dialog of the system's. On a Mac, the print panel's own PDF menu still asks where | The system's save panel on a Mac and its picker on an iPhone, for every PDF |
| D2 | A page's `print()` | Honoured, within the four conditions of §3.4 | Never, as today; or only just after a press in the page, which cannot be known: the script runs in the page's world, where the page can say anything |
| D3 | A private window's job's name | "WebTiger", never the page's title | The title, as in an ordinary window |
| D4 | Save as PDF on Android | Through the system's printing only, whose printers include "Save as PDF" | None other exists without hidden interfaces |
| D5 | An ask from a frame of another site | Dropped: an advertisement's frame cannot bring the panel | Honoured, the whole page printed |
| D6 | A page that is still loading | May be printed | Refused until it has loaded |

## 7. Tests

Planned; this section says what is tested once it is built.

- **The core** (`FakeShell`): what may be printed (a committed page of the web, while loading too; not a new tab, an error, a page of the app's own); the page that has the focus in a split; one at a time. The names: the title, the site where there is none, never the address; "WebTiger" in a private window; the PDF's name by 013's rules, and its record in the login set's list, or a private window's. A page's asks: each of the four conditions, the waits (2, 2, 2, 4, 8, 16, then 32 seconds) and their count begun again by a print and by another page; a close held while its print is open.
- **The adapter suite** (Apple, real WebKit, against pages of the test site that are several pages long, that ask to print from their top frame, from a frame of their own site, of another site and in a sandbox): Save as PDF writes a PDF of more than one page, of the system's paper (PDFKit counts and measures); Print's operation, run to a file with no panel, the same; each ask reaches the adapter with its origin and whether its frame is the top one. On Android, on a device: each ask reaches the listener; the print adapter is made for the job's name, with the system's printing never opened.
- **The UI suites** (the Mac, the iPhone, Android): the commands are there for a page and unavailable for a new tab; Save as PDF ends in Downloads under the title's name; Print… in fake mode opens nothing.
- **The words:** the commands' and `error.print.*`, one line each in `Localization/strings.json`.

## 8. What is not verified

Planned; filled in as it is built.

- **The system's panels and printing,** on every system: seen by hand, never by a test.
- **A real printer.**
- **A page that changes itself just after asking** (§3.4).
- **Android's printing on a phone,** and on any WebView but the emulator's.

## 9. Done checklist

- [ ] The owner's word on §6.
- [ ] The core and the contract (step 1).
- [ ] Apple's adapter, the Mac, the iPhone and the iPad (step 2).
- [ ] Android (step 3).
- [ ] The gate over each step.
- [ ] 000's W7 paragraph and 001, as each step is built.
