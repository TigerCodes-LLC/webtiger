# WebTiger — Master Plan

**Product:** WebTiger
**Developer:** TigerCodes, LLC
**Bundle identifier:** `com.tigercodes.webtiger` (extensions and helpers use this prefix)
**Status:** Accepted 2026-11-18. The owner agreed to every recommended decision in §11, with macOS 26 as the minimum. Phase W0 is in progress: what is built, and what is not, is in [001](001-foundations.md).
**Platforms:** macOS, iPadOS, iOS (iPhone Duo included), Windows 11 (x64 and Arm64), Android (phones, tablets, foldables)
**Stack:** one Rust core under native shells: Swift (SwiftUI with AppKit and UIKit), C++20 with C++/WinRT and WinUI 3, Kotlin with Jetpack Compose
**Web engines:** WebKit and Chromium, each platform's own engine first (§4)
**Source:** open source under the Mozilla Public License 2.0 (WT-D8)
**Business model:** free. No account, no telemetry, no licence server
**Benchmark app:** Arc (The Browser Company), which stops working on 2026-12-22
**Documents:** one plan per feature in `docs/features/`; this is 000, and [001](001-foundations.md) records what is built

---

## 0. Summary

WebTiger is an open-source browser for people who liked Arc: Spaces that hold Groups and Sites, a command bar, split view, and a calm window. It adds what Arc never had. Every Space can keep its own logins. Tabs sit down the side or along the top. Ads and trackers are blocked from the first launch. The same app runs natively on five platforms. A plugin is one folder and a few lines of JavaScript.

**The recommendation in one paragraph.** Build one Rust core, **WebTiger Core**, that owns everything except pixels and web engines: Spaces, Groups, Sites, tabs, history, the blocker, link rules, plugins, sync, and the view models. Put three native shells on it (Swift for Mac, iPad and iPhone; C++/WinRT for Windows; Kotlin for Android), talking over one versioned protobuf contract. Do not fork a browser engine. Render with the engine each system already ships and patches: WKWebView on Apple platforms, WebView2 on Windows, Android System WebView on Android. Where a second engine can be embedded without forking it, offer it as an optional download. At 1.0 that is Chromium on the Mac.

**Five things to know before reading on.**

1. **"WebKit or Chromium" is settled by the platform before it is a setting.** At 1.0 the Mac offers both. iPhone and iPad are WebKit only: Apple allows other engines only in the EU and Japan, and no vendor has shipped one. Windows and Android are Chromium only: there is no production WebKit for Windows (Kagi cancelled its port in October 2026), and WebKit on Android is experimental. The design keeps every one of those doors open (§4.2).
2. **No engine fork.** Arc, Brave, Vivaldi and Helium each maintain a Chromium fork. That is a standing team and a 200 MB download. DuckDuckGo ships on the same four operating systems on system web views, and that is the shape proposed here. Its limits are listed honestly in §4.7.
3. **One core from the first day, Apple included.** Two implementations of the same logic need a conformance suite to hold them together. WebTiger starts with one.
4. **Plugins run in the core, not in a web engine.** Extension support differs on every engine and is absent on Android's. A small JavaScript runtime inside the core gives one plugin API on all five platforms (§5.10).
5. **Arc's shutdown sets the first deadline.** Arc's own export is a list of links. An importer that reads Arc's local data is the first thing built (Phase W0), and anyone with Arc data should copy it before 22 December (§13).

**Decisions for review.** §11 lists 18. Five shape everything else: the engine strategy (WT-D1), the engine matrix at 1.0 (WT-D2), one core for all five apps (WT-D4), the licence (WT-D8) and the plugin runtime (WT-D11).

---

## 1. Vision

WebTiger keeps the ideas people loved in Arc and drops what they complained about: an account before the first page, one heavy engine, a Mac-first product, a learning curve, and a closed codebase that was switched off.

Four non-negotiables, in priority order:

1. **Light.** The browser's own cost is small and stays small. A tab you are not looking at costs almost nothing. Every claim has a budget and a test (§7).
2. **Private.** Ads and trackers are blocked by default, with a switch per site, per Space and overall. A Space is a separate identity. Nothing about your browsing leaves the device unless you turn on sync, and then only encrypted.
3. **Organised.** Spaces hold Groups and Sites. The same structure shows as a sidebar or as a tab strip, on a 5-inch cover screen and on a 32-inch monitor.
4. **Open.** The source is public, your data is a documented file with a real export, and the plugin API is small.

One rule sits above the four: **a familiar browser first.** The Browser Company's own figures say only 5.5 % of Arc's daily users regularly used more than one Space; its founder called the rest a "novelty tax". WebTiger opens as an ordinary browser with one Space. Groups, more Spaces and tab tidying are there when wanted and never required.

### 1.1 What "better than Arc" means concretely

| Arc pain point | WebTiger answer |
|---|---|
| An account is required before the first page | **No account, ever.** Sync is optional and end-to-end encrypted (§5.11) |
| Chromium only; memory and heat grow with the sidebar | **System engines and sleeping tabs.** Budgets in §7 are tests, not hopes |
| Spaces share logins unless you also set up Profiles | **A new Space has its own logins by default.** Sharing with another Space is one choice at creation (§5.6) |
| Vertical tabs or nothing | **Sidebar or tab strip**, one model underneath, switchable at any time (§6.1) |
| Unpinned tabs are archived whether you like it or not | Tab tidying is a setting with a **Never** (WT-D15) |
| Mac first; Windows arrived late and thinner; phones got a different app | **Five native apps on one core**, held at the same feature level phase by phase |
| Closed source; frozen in 2025, switched off in 2026; export is a list of links | **Open source.** Data is a documented SQLite file plus a plain export, and nobody can turn the app off |
| Boosts were the only way to extend it, and a flaw in Arc's cloud let an attacker plant script in another user's Boosts (CVE-2024-45489) | **Plugins and Tweaks** that install only by the user's own action; no server can add or change code (§5.10) |

---

## 2. Scope

### 2.1 In scope (1.0)

- **Platforms and minimums (WT-D7):** macOS 26, iPadOS 26, iOS 26 (iPhone Duo through the iOS 27 SDK), Windows 11 22H2 on x64 and Arm64, Android 10 (API 29) with a current System WebView.
- **Engines** as §4.2: WebKit on every Apple platform, Chromium on Windows and Android, and Chromium as an optional pack on the Mac.
- **Organisation:** Spaces, Groups, Sites, Favourites, temporary tabs, an archive, a command bar, split view, Preview, a Quick window, link rules.
- **Logins per Space:** separate cookies, site storage, cache, permissions and history; private windows.
- **Two layouts:** sidebar and tab strip, on every platform that has the width.
- **Browsing basics:** everything in Phase W1's list (navigation, downloads, find, zoom, permissions, errors, uploads, session restore).
- **Memory:** sleeping tabs, live-tab limits, pressure handling, measured budgets.
- **Guard:** ad and tracker blocking, on by default, switchable per site, per Space and overall, with the other protections in §5.9.
- **Passwords and passkeys** through each platform's own service (§5.9, WT-D13).
- **Devices:** phones, tablets, Android foldables in every posture, iPhone Duo on both displays.
- **Plugins:** the plugin API, Tweaks, userscripts, developer tools.
- **Sync** of Spaces, Groups, Sites, settings and rules, end-to-end encrypted.
- **Import** from Arc, Chrome, Safari, Firefox and Edge.

### 2.2 Out of scope for 1.0 (tracked)

- **Forking or porting an engine.** No Chromium fork, no WebKit port.
- **Chromium on iPhone and iPad; WebKit on Windows; WebKit on Android.** Reasons and conditions in §4.2.
- **Chrome Web Store parity.** WebExtensions arrive after plugins, Apple first (§5.10).
- **A password manager of our own.** TigerPassword is the natural first provider through the plugin interface.
- **Built-in AI, VPN, wallet, rewards, news.** Never in the app. A plugin may add any of them.
- **Linux desktop.** The core builds and tests on Linux; a community shell is welcome.
- **visionOS, watchOS, TV, Wear OS.**
- **Sync of history and open tabs** (later, opt-in). **Cookies never sync.**
- **Web push** on engines that lack it (§4.7).
- **Managed configuration** (Group Policy, managed Google Play).

---

## 3. What the best browsers do, and what WebTiger takes

Checked 2026-11-18 (§15). Store ratings are the US App Store's. Every public memory or battery figure found was run by a vendor.

### 3.1 The survey

| Browser | Built on | Take | Leave |
|---|---|---|---|
| **Arc** | Chromium, closed | The sidebar hierarchy; command bar; split view; link preview; the small window for outside links; link routing; a colour per Space | The account; one heavy engine; forced archiving; being switched off |
| **Dia** (Arc's successor) | Chromium, closed, Atlassian | — | Spaces became profiles, Boosts and Easels were dropped; an AI product first |
| **Zen** | Firefox fork, MPL-2.0, desktop only | Proof of demand: 45,900 GitHub stars for an open Arc-like | Workspaces do not isolate logins; no tab strip; no DRM video; memory is its top open issue; no mobile |
| **Crest** | SwiftUI on a C# core, own Chromium build plus WebKit per site, MPL-2.0, Apple only | The nearest neighbour. Confirms the dual-engine model: one WebKit store and one Chromium profile per Space, DRM video routed to WebKit | A Chromium fork to maintain; no Windows or Android |
| **Nook, Ora** | WKWebView, Swift, GPL-3.0, Mac only | Worked answers for WebKit: a data store per Space, `adblock-rust` compiled to content rule lists, unloading tabs with their state | Nook leans on private WebKit APIs, which rules out the App Store; password managers are the most-requested gap in both |
| **Brave** (4.8★) | Chromium fork, MPL-2.0 | Blocking that works on the first launch with a per-site switch; `adblock-rust`; link cleaning | Wallet, rewards, VPN and AI in the box (it now sells a $59.99 build without them) |
| **Vivaldi** (4.7★) | Chromium fork | Blocking strength set per site; tab bar on any edge; tab hibernation; workspaces | Settings sprawl; a web-technology interface |
| **DuckDuckGo** | **System web views on Mac, iPhone, Windows and Android** | The architecture; tracker blocking by default; one-tap data clearing | Few power features: no groups, no sidebar, no extensions |
| **Orion** (4.0★) | WebKit, closed | A thin WebKit browser; no telemetry | Stability complaints; Windows and Linux ports cancelled in October 2026 as too costly |
| **Safari** | WebKit | Battery life; profiles | No built-in ad blocker. Vertical tabs arrive in the 27.3 beta |
| **Chrome** (4.7★) | Chromium | Compatibility; Memory Saver; tab search | Memory; no blocking; uBlock Origin delisted in August 2026 |
| **Edge** (4.7★) | Chromium | Sleeping tabs on a timer; vertical tabs | Clutter, telemetry |
| **Firefox** (4.6★) | Gecko, MPL-2.0 | Containers; the licence; it has begun shipping `adblock-rust` itself, switched off | — |
| **Helium** | ungoogled-chromium, GPL-3.0 | "Nothing you didn't ask for" as a pitch | No sync, no mobile |
| **AI browsers** | Chromium | — | ChatGPT Atlas was retired within a year; Firefox and DuckDuckGo added AI off-switches |

### 3.2 What follows from it

1. **Blocking on by default with a per-site switch** is what the best-rated privacy browsers share. With extension blockers weakened in Chrome and Edge, a built-in blocker matters more than it did.
2. **Vertical tabs and split view are now ordinary.** Chrome, Firefox, Edge, Brave and Vivaldi have them and Safari is adding them. What is still rare: isolated Spaces, both layouts over one model, and the same organisation on a phone.
3. **Nobody has one plugin story on all five platforms.** Mobile extensions are partial everywhere. This is the gap §5.10 aims at.
4. **A non-Chromium engine off its home platform is expensive.** Kagi retreated; Ladybird is pre-alpha. System engines put that cost on the OS vendor.
5. **Passwords come first.** iCloud Passwords, passkeys, 1Password and Bitwarden top the issue trackers of every Arc-like. WebTiger treats them as a Phase W1 matter, not a late feature (WT-D13).
6. **Memory claims are unproven in public.** Reproducible numbers and a visible per-tab cost are unclaimed ground (§7).
7. **Why not build on an existing Arc-like.** Zen is a desktop Firefox fork, Nook and Ora are Mac-only and GPL, Crest is Apple-only on a C# core. None has native Windows and Android apps or a core they could share.

### 3.3 Feature inventory: Arc and WebTiger

"W#" is the phase that delivers it (§9). "—" is not planned.

| Arc | WebTiger | Phase |
|---|---|---|
| Spaces | Spaces: name, icon, colour, own logins by default | W2 |
| Profiles (one can back several Spaces) | Folded into Spaces: a Space may share another Space's logins | W2 |
| Pinned tabs | **Sites** | W2 |
| Folders | **Groups**, nestable | W2 |
| Favorites | Favourites row at the top of a Space | W2 |
| Today tabs and auto-archive | Temporary tabs; tidying after a chosen time or never; Archive | W2, W3 |
| Collapsible sidebar | Sidebar, collapsible, either side; **plus a tab strip** | W2 |
| Command Bar | Command bar: addresses, tabs, Sites, Spaces, history, commands | W2 |
| Split View | Split view | W5 |
| Peek | **Preview** | W7 |
| Little Arc | **Quick window** | W7 |
| Air Traffic Control | **Link rules**: a pattern chooses the Space and the engine | W6, W7 |
| Boosts | **Tweaks**, with a visual editor | W8 |
| Library | Library: downloads, archive | W1, W3 |
| Automatic picture-in-picture, media controls | The engines' own picture-in-picture, with controls in the sidebar | W7 |
| Sidebar sync | Sync | W9 |
| Arc Search on phones | The full browser on phone and tablet | all |
| Tidy, Arc Max (AI) | Not built in; plugin territory | — |
| Easels, Notes | — | — |
| — | Engine choice per Site; Guard; sleeping tabs; plugins; foldables | W3–W8 |

---

## 4. Engines

**Terminology.** In this plan **engine** means a web engine (WebKit, Chromium). The Rust library is **the core**.

### 4.1 Principle: the system's engine first

Every platform here already ships a maintained, sandboxed, self-updating web engine with an embedding API. WebTiger uses it as the default. A second engine is added only where it can be embedded without forking it. It is always optional: downloaded when first asked for, loaded when first used.

- **Tier 1, system.** No download; patched by the OS vendor. The default.
- **Tier 2, pack.** An optional signed download that WebTiger keeps current. Supported.
- **Tier 3, experimental.** Opt-in and labelled.

### 4.2 The matrix

| Platform | WebKit | Chromium |
|---|---|---|
| macOS | **Tier 1.** WKWebView | **Tier 2.** A pack built on the Chromium Embedded Framework (CEF), Phase W6 |
| iPadOS, iOS | **Tier 1.** WKWebView | **Not planned** |
| Windows | **Not planned** | **Tier 1.** WebView2, the Evergreen runtime Windows 11 ships |
| Android | **Tier 3, after 1.0** | **Tier 1.** Android System WebView |

Why each gap exists, and what would close it:

- **Chromium on iPhone and iPad.** Apple permits other engines only in the EU (iOS 17.4 and later) and Japan (iOS 26.2 and later), under an entitlement with its own security terms. It means shipping and patching a full port of Blink. As of mid-2026 Google, Microsoft and Mozilla had prototypes and none had shipped. *Closes if* Apple widens the rule and a maintained Blink port exists to embed.
- **WebKit on Windows.** WebKit's Windows port is documented as a tool for developing and testing WebKit. A maintainer's November 2025 update lists no WebRTC and no camera or microphone capture, and asks for contributors. Kagi worked on Orion for Windows through 2026 and stopped in October, saying it will publish the code. *Closes if* that code, or upstream, becomes something a small project can keep secure.
- **WebKit on Android.** Igalia's WPE WebKit for Android is real (0.3.x on Maven Central) and young. *Planned as* an experimental pack after 1.0, delivered as an on-demand module.

The engine picker appears only where more than one engine is installed. The adapter (§4.4) is engine-neutral, so a gap can close without a change to the core.

### 4.3 Why not fork Chromium

| | System engines | A Chromium fork |
|---|---|---|
| Security patches | The OS vendor's. WebView2 and Android WebView update themselves about every four weeks | Ours to merge and ship within days, indefinitely |
| Download | A budget of 25 MB (§7) | 150–250 MB |
| Build | Minutes | A 100 GB checkout and hours per platform |
| Who it takes | The owner, with agents | A standing engine team |
| iPhone and iPad | The same approach | Not allowed anyway |
| What a fork buys | — | Chrome Web Store extensions on desktop, blocking in the network layer on every platform, site isolation on Android, engine-level fingerprinting defences |

Arc stopped because one small company could not carry that security upkeep. The cost of the system-engine choice is §4.7.

### 4.4 The engine adapter

Each shell implements one small interface per engine. The core drives it through the contract (§5.5) and knows engines only by the capabilities they report.

| Capability | WKWebView | CEF (Mac pack) | WebView2 | Android WebView |
|---|---|---|---|---|
| Logins per Space | `WKWebsiteDataStore(forIdentifier:)` | a request context per cache path | a profile (`ProfileName`) | a profile (`ProfileStore`) |
| Private window | a non-persistent store | an in-memory context | `IsInPrivateModeEnabled` | a profile deleted on close |
| Blocking requests | compiled content rule lists | a callback per request | `WebResourceRequested` | `shouldInterceptRequest` |
| Scripts at document start | `WKUserScript`, own content world | DevTools protocol, own world | `AddScriptToExecuteOnDocumentCreated`, page world | `addDocumentStartJavaScript`, page world |
| Sleep, keeping back and forward | `interactionState` | address only | suspend first; then address only | `saveState` / `restoreState` |
| Developer tools | Web Inspector | Chrome DevTools | DevTools | remote only |
| DRM video | FairPlay (W0 verifies) | no, in practice | PlayReady and Widevine | Widevine |
| Password autofill | the system's (W0 verifies on the Mac) | none | built in, per profile | the Autofill framework |
| Safe-browsing warnings | yes | no | SmartScreen | yes |
| Web extensions | `WKWebExtension` | partial | loads, without toolbar or popup UI | none |
| Processes | managed by WebKit, one per tab | Chromium's, with site isolation | Chromium's, with site isolation | one renderer per profile |

The same adapter test suite runs against every engine (§8, rule 3). A capability an engine lacks is hidden in the UI, never faked.

### 4.5 Choosing an engine

Where two engines are installed, the first match wins:

1. the Site's own setting;
2. a link rule (`*.figma.com` → Chromium);
3. the Space's default;
4. the global default;
5. the platform's Tier 1 engine.

In the window, an engine mark sits in the address field. Clicking it offers "Reopen in Chromium" and "Always open this site in Chromium". The command bar has the same two commands. When a page asks for something the current engine lacks, WebTiger offers the other one. When a page needs DRM video, it offers WebKit.

**Logins do not cross engines.** A Space has one set of logins per engine. Signing in under WebKit does not sign you in under Chromium. The choice is therefore remembered per Site, and the first switch says so in one sentence. Copying cookies between engines is out of scope: it is fragile and it weakens isolation.

### 4.6 The Chromium pack on the Mac

- **What.** CEF, BSD-licensed, is Chromium's content layer with an embedding API. Its stable builds follow Chromium's release line.
- **Delivery.** A separate signed and notarised download, kept outside the app bundle so the app's signature stays intact. The size is shown before the download; it is in the order of 100 MB compressed (W0 measures). The Mac App Store build cannot download code, so it is WebKit only (WT-D14).
- **Loading.** Nothing of Chromium loads until the first Chromium tab opens.
- **Embedding (WT-D3).** Recommended: in-process and windowed. CEF draws into a native child view, so input, text composition and accessibility are native. The cost: once loaded, Chromium's browser-side code stays in WebTiger's process until quit, and a crash there is a crash of the app. The alternative is a separate host process that renders off-screen into shared surfaces. It isolates crashes and memory, but every input event, composition, popup and accessibility node must then be forwarded by hand. W0 measures both.
- **Updates.** Independent of the app. A signed manifest names the minimum safe version; an older pack will not load pages until it updates.
- **Media.** CEF's official builds leave out H.264 and AAC, and DRM needs both a build flag and the services' own verification. So in 1.0, Chromium on the Mac is for sites that need Chromium: WebUSB, WebSerial, WebHID, Web MIDI and Chrome-only web apps. Video sites are sent back to WebKit, which has the system's codecs and FairPlay. A custom build that uses the system's decoders is a candidate after 1.0 and needs a codec-licensing review (§13).

### 4.7 What system web views cannot do

| Limit | Where | What WebTiger does |
|---|---|---|
| Web push and web notifications | WKWebView and Android WebView (W0 checks WebView2 and CEF) | The permission is not offered. A Site can be kept awake instead. Documented |
| WebUSB, WebSerial, WebHID, Web Bluetooth | WebKit does not implement them; Android WebView; WebView2 lacks WebUSB (W0 checks the others) | Mac: the Chromium pack. Elsewhere: unsupported, and the page is told so |
| Browser extensions | See §4.4 | Core-hosted plugins on every platform (§5.10) |
| A hook on every request | WKWebView has none | Compiled rule lists plus scripts (§5.8) |
| Site isolation | Android WebView: tabs of one Space share a renderer; Spaces are separate | Recover from a lost renderer per Space; documented |
| The engine's version is the system's | WKWebView moves with the OS; an Android device without Play services may lag | The engine's version is checked at start, with a plain message if too old |
| Restoring back and forward after sleep | WebView2, CEF | Suspend before discarding. A woken tab reloads its address; its earlier pages stay in the tab's history menu |
| Session cookies across a restart | WebKit drops them at quit | WebTiger saves and restores them for Sites, encrypted at rest (a setting, on by default) |
| Per-tab mute, process tuning | WKWebView's public API has neither | Media is paused instead. No private API is used, so the App Store stays open |
| Fingerprinting defences | All | Known fingerprinting scripts are blocked by list. No stronger claim is made |
| Memory per tab | WKWebView and Android WebView expose none | Shown where measurable (WebView2, CEF) |
| Proxy or DNS-over-HTTPS per Space | Uneven | The OS settings apply in 1.0 |

---

## 5. Architecture

### 5.1 Stack

| Layer | Choice |
|---|---|
| Core | Rust, pinned stable. tokio; rusqlite with bundled SQLite and FTS5; prost; `adblock-rust`; `rquickjs` (QuickJS-NG); `url`, `idna`, `publicsuffix`; rustls with the platform verifier |
| Contract | Protobuf under `Core/proto/webtiger/core/v1/`, a four-function C ABI and two fast-path calls (§5.5); `buf` lint and breaking-change checks |
| Apple shell | Swift 6, strict concurrency. SwiftUI, with AppKit for the Mac window, outline and toolbar, and UIKit where SwiftUI falls short. swift-protobuf. XcodeGen |
| Windows shell | C++20, C++/WinRT, WinUI 3 on Windows App SDK 2.x, WebView2, nanopb. VS 2026 Build Tools alone. MSIX |
| Android shell | Kotlin, Jetpack Compose, Material 3 adaptive, Jetpack WindowManager, `androidx.webkit`, Wire; JNI through `wt-ffi` |
| Design | `Design/tokens.json` → Swift, XAML and Kotlin |
| Strings | `Localization/strings.json` → String Catalog, `.resw`, `strings.xml`. The core speaks codes; the shells speak words |
| Services | None required. Static signed files (list bundles, the pack, the plugin index, update feeds). An optional sync relay in Go, by TigerCodes' service conventions |

### 5.2 Overview

```
┌──────────────────────┐ ┌──────────────────────┐ ┌──────────────────────┐
│ Apple shell (Swift)  │ │ Windows shell        │ │ Android shell        │
│ SwiftUI·AppKit·UIKit │ │ (C++/WinRT) WinUI 3  │ │ (Kotlin) Compose     │
│ engine adapters:     │ │ engine adapter:      │ │ engine adapter:      │
│  WKWebView           │ │  WebView2            │ │  System WebView      │
│  CEF pack (Mac)      │ │                      │ │  (WPE pack, later)   │
└──────────┬───────────┘ └──────────┬───────────┘ └──────────┬───────────┘
           │   protobuf over a C ABI, plus two fast-path calls │
           ▼                        ▼                          ▼
┌────────────────────────────────────────────────────────────────────────┐
│ WebTiger Core (Rust)                                                   │
│  wt-ffi   contract dispatch, sink, panic fence, fast path              │
│  wt-app   headless view models: sidebar, tab strip, address field,     │
│           command bar, Guard panel, Library, settings                  │
│  domain   wt-spaces · wt-tabs · wt-history · wt-omnibox · wt-guard ·   │
│           wt-router · wt-permissions · wt-downloads · wt-plugins ·     │
│           wt-sync · wt-import · wt-store · wt-core                     │
│  tools    wt-cli (`webtiger`) · wt-testkit (fake engine, fixtures)     │
└────────────────────────────────────────────────────────────────────────┘
```

The division of labour: **the core decides, the shell draws, the engine renders.** A shell owns windows, gestures, menus, and the web views themselves. It holds no browser logic that a second shell would have to repeat.

### 5.3 Repository layout

```
webtiger/
├── Core/           the Rust workspace: crates/, proto/, xtask/, fuzz/
├── Packages/       one SwiftPM package: WTDesign, WTContract, WTCoreClient,
│                   WTWebKit, WTChromium (Mac), WTUI
├── Apps/           Mac and iOS targets that only host WTUI's root views
├── Windows/        WebTiger.sln: the app, WebTiger.Core (contract client), tests
├── Android/        app, core-engine (JNI), core-design, core-ui, feature-*
├── Plugins/        the SDK: webtiger.d.ts, the manifest schema, templates, examples
├── Design/         tokens.json, icons
├── Localization/   strings.json
├── Fixtures/       filter lists and a request corpus, the test site, import samples
├── Tools/          bootstrap, test.sh and test.ps1, perf, testsite, lists, proto, release
└── docs/features/  one plan per feature; this file is 000
```

### 5.4 Core crates

| Crate | Job |
|---|---|
| `wt-core` | Ids, addresses (parsing, fix-up, registrable domain), clocks |
| `wt-store` | The SQLite schema, migrations, observation; one writer thread, a pool of readers |
| `wt-spaces` | Spaces, Groups, Sites, Favourites, ordering, login sets |
| `wt-tabs` | Tabs, windows, split layouts, the lifecycle policy (§5.7), session restore |
| `wt-history` | Visits, ranking, full-text search |
| `wt-omnibox` | Classifying input, suggestions, search providers |
| `wt-guard` | The blocker: lists, the request engine, the WebKit rule compiler, page fixes, link cleaning (§5.8) |
| `wt-router` | Link rules: an address chooses a Space and an engine |
| `wt-permissions` | Site permissions per login set |
| `wt-downloads` | Download records and policy |
| `wt-plugins` | The plugin host, manifests, permissions, the API (§5.10) |
| `wt-sync` | Encrypted records and containers (§5.11) |
| `wt-import` | Arc, Chrome, Safari, Firefox, Edge |
| `wt-app` | Headless view models; what the shells subscribe to |
| `wt-proto`, `wt-ffi`, `wt-sys` | Generated types; the C ABI, panic fence and host bridge; audited platform glue |
| `wt-cli` | `webtiger`: a headless driver, the importers, plugin tools |
| `wt-testkit` | A fake engine host, fixture pages, builders |

Rules: no `unwrap`, `expect` or `panic` outside tests; `unsafe` only in `wt-ffi` and `wt-sys`; clocks, transports and hosts are injected so scenario tests run in milliseconds.

### 5.5 The contract between core and shell

The contract is one protobuf `Envelope` carrying requests, responses, events, host requests and host responses, over four C functions. Screens subscribe and receive snapshots. Every call is asynchronous.

```c
typedef void (*wt_sink)(void *context, const uint8_t *envelope, size_t len);

uint64_t wt_core_start(const uint8_t *config, size_t len, wt_sink sink, void *context);
int32_t  wt_core_send(uint64_t core, const uint8_t *envelope, size_t len);
int32_t  wt_core_stop(uint64_t core);
uint32_t wt_core_version(void);

/* The fast path: synchronous, lock-free, callable from any thread. */
int32_t  wt_guard_check(uint64_t core, const wt_request *request, wt_verdict *out);
int32_t  wt_nav_check(uint64_t core, const wt_navigation *navigation, wt_nav_verdict *out);
int32_t  wt_storage_check(uint64_t core, const wt_frame *frame, wt_storage_verdict *out);
```

**The one deliberate addition** is the fast path. A page makes hundreds of requests, and three of the four engines ask about each one on their own threads. Android also wants a navigation decision synchronously. Both calls read an immutable snapshot that the core swaps when lists or rules change. They never queue, lock or allocate on the way.

**What the core asks of a shell** (host requests):

| Service | Purpose |
|---|---|
| `Engines` | Which engines exist, their versions and capabilities; install, update and remove a pack |
| `WebViews` | Create, load, command (back, forward, reload, stop, find, zoom), suspend, snapshot, save state, destroy |
| `LoginSets` | Create, clear and delete an engine's data store for a login set |
| `RuleLists` | Compile and attach WebKit content rule lists; attach scripts |
| `Vault` | Keep a secret (the sync key, saved session cookies' key) in the OS vault |
| `Lifecycle` | Foreground, background, memory pressure, power, fold and window-size changes |
| `System` | Open an outside link, pick a file, show a notification, report default-browser state |

**What a shell reports** (events): navigation started, committed, finished or failed; title, icon and address changes; a new window asked for; a permission, download, sign-in or certificate prompt; audio and capture state; full screen; a lost renderer.

Shell tests replay recorded envelopes through a `ScriptedCore`, so a screen is tested without the core.

### 5.6 Data model and what the words mean

| Table | Holds |
|---|---|
| `login_set` | An identity: one data store per engine. Private ones are never written |
| `space` | Name, icon, colour, order, its `login_set`, defaults (engine, Guard, search, tidying) |
| `node` | The sidebar tree: a Group or a Site, its parent and position. A Site has a home address and optional engine and Guard settings |
| `tab` | A browsing context: Space, the Site it belongs to (if any), address, title, engine, state, last use, saved state and snapshot |
| `window` | Windows, their active Space and tab, layout mode and split |
| `visit` | History, per login set, with a full-text index |
| `site_setting` | Per login set and site: permissions, Guard switches, zoom, engine |
| `route_rule` | Link rules |
| `filter_list`, `custom_rule` | Guard's lists and the user's own rules |
| `plugin`, `plugin_storage` | Installed plugins, granted permissions, per-Space switches, their data |
| `download`, `archive` | The Library |
| `journal` | Every organising action, written first. It gives undo and feeds sync |

**The words:**

- **Space.** A named place with a colour and an icon. A new Space gets its own logins. At creation it may instead share another Space's (two work projects, one work account). The model is many Spaces to one login set from the first schema; Arc, Nook and Crest all arrived there late.
- **Group.** A folder in a Space. Groups nest and collapse. In the tab strip a Group is a coloured, collapsible chip.
- **Site.** A saved place that is also a tab. Opening it wakes its tab. It can wander from its home address and be sent back. Closing it puts it to sleep; the entry stays.
- **Temporary tab.** Opened by a link or by typing. It lives below the Sites, and is tidied into the Archive after the chosen time, or never. Dragging it into a Group makes it a Site.
- **Favourites.** A row of icon tiles at the top of a Space.
- **Private window.** A throwaway login set. Nothing is written; closing it wipes it.

Moving a Site between Spaces with different logins reloads it under the new ones, and says so. Deleting a Space offers to delete its logins if no other Space shares them. "Clear this Space's data" is one command.

### 5.7 Tab lifecycle and memory

```
 Live ──hidden──► Background ──idle, pressure or limit──► Asleep ──tidy time──► Archived
   ▲                  │                                     │       (temporary tabs only)
   └──────────────────┴────────────── activate ─────────────┘
```

- **Live.** A web view exists and is on screen.
- **Background.** A web view exists, off screen. The engine throttles it; WebView2 is suspended outright.
- **Asleep.** The web view is gone. A snapshot, the saved state and the scroll position remain. Cost: a database row and a small image on disk.
- **Archived.** Out of the sidebar, in the Library, restorable.

The policy lives in the core and runs on an injected clock, so it is tested in milliseconds. A tab goes to sleep when any of these holds: it has been in the background past the sleep time (30 minutes by default on desktop); the system reports memory pressure; the number of live tabs passes the device's limit (3 on a phone, 6 on a tablet or open foldable, set by memory on a desktop).

A tab is **kept awake** while it plays audio, holds the camera or microphone, is in a call, has a download or upload running, has unsaved form text, has developer tools open, or belongs to a Site marked "keep awake". The sidebar shows why.

Starting the app wakes one tab: the one on screen. Every other tab restores asleep.

Per engine: WKWebView saves `interactionState` and is released. Android WebView saves its state, and `onRenderProcessGone` is handled so a killed renderer costs one Space a reload, not the app. WebView2 is suspended, then closed. A CEF browser is closed; the pack itself stays loaded until quit.

### 5.8 Guard: ads and trackers

**One blocker, acting where each engine allows.** The core holds Brave's `adblock-rust` (MPL-2.0). Brave's 2026 rework cut its memory by 75 %, about 45 MB saved, which leaves roughly 15 MB for the default 100,000 filters.

| Engine | Requests | Page fixes (hiding, scriptlets) |
|---|---|---|
| CEF | `wt_guard_check` from the request callback | Scripts in an isolated world |
| WebView2 | `wt_guard_check` from `WebResourceRequested` | Scripts at document creation |
| Android WebView | `wt_guard_check` from `shouldInterceptRequest`, off the main thread | Scripts at document start |
| WKWebView | Content rule lists compiled from the same filters | CSS rules in the lists, plus `WKUserScript`s |

**WebKit is the hard case**, because it offers no per-request hook. The core converts filters to WebKit's rule format with `adblock-rust`'s own converter. The shell compiles them once per list version, off the main thread, and WebKit caches the result. Lists are cut into chunks under WebKit's 150,000-rule ceiling (Nook uses 30,000; W0 measures compile time on the oldest supported iPhone). Exceptions cannot reach across rule lists, so each chunk carries the exceptions that apply to it. Redirects, header changes and response rewriting have no WebKit equivalent; scripts cover part of that. Blocking on WebKit will be somewhat weaker than on the Chromium engines. The plan says so, and the corpus test in §8 measures the difference.

**Switches.** Three levels, the nearest wins: this site (within this Space's logins), this Space, everywhere. Each level can set ads, trackers, cookie notices and third-party cookies. The Guard mark in the address field shows a count and opens a panel with the site and Space switches. "Site broken? Turn Guard off here" is one click and a reload. On WebKit a site's switch is a small allow-list rule list, regenerated in milliseconds.

**Lists (WT-D10).** EasyList, EasyPrivacy, the uBlock Origin lists, Peter Lowe's, and a regional list by locale. Optional: cookie notices, URLhaus. The user can add lists and write rules.

**Updates.** A job in this repository builds a signed bundle each day: the lists, the request engine in its serialised form, and the WebKit rule chunks. It is published as static files. Clients fetch one bundle with a conditional request and no identifier. If the bundle is unreachable they fall back to the lists' own addresses.

### 5.9 Privacy beyond blocking

| Protection | How |
|---|---|
| Separate identities | A login set per Space is itself the strongest tracker defence the app has |
| Link cleaning | Tracking parameters are removed from navigations in the core; "Copy clean link" |
| HTTPS first | Top-level loads are upgraded; a plain-HTTP fallback asks |
| Third-party cookies | Blocked by default on every engine (WebKit already does; the others are set to) |
| Global Privacy Control | Sent where the engine lets a header be added; exposed to scripts everywhere |
| Safe-browsing warnings | The engine's own, on (§4.4) |
| Search suggestions | Off by default; local suggestions always |
| Telemetry | None. Crash reports are opt-in |
| History | Local, per login set. "Forget this site" removes its history and data together |

**Passwords and passkeys (WT-D13).** The platform's own service first: the system AutoFill on iPhone, iPad and, if W0 confirms it reaches web forms, the Mac; the Autofill framework and Credential Manager on Android; WebView2's built-in save and fill and Windows Hello on Windows. Passkeys on Apple platforms need the browser passkey entitlement, requested in W0. Third-party managers are the gap on the desktop. The plan closes it with a credential-provider plugin interface, with TigerPassword as the first provider, and with web extensions on Apple later.

### 5.10 Plugins

**The goals.** A plugin is one folder. It needs no build step. It runs unchanged on all five platforms and under both engines. It costs nothing while idle.

**Why the core hosts them.** Web extension support is different on every engine and missing on Android's (§4.4). A plugin's logic therefore runs in a QuickJS runtime inside the core, and reaches pages through content scripts that each engine injects.

| Option | Verdict |
|---|---|
| **A. QuickJS in the core** | **Recommended.** About 1 MB of code. An interpreter with no JIT, so it runs on iOS. One runtime per plugin with a memory ceiling and a time limit per event |
| B. A hidden web view per plugin | Rejected. 30–80 MB each, and a different API per engine |
| C. WebAssembly components | Later, for heavy work. Any language, a strong sandbox, and a much higher bar for authors |
| D. WebExtensions only | Rejected as the base. Uneven on desktop, absent on Android. Kept as a compatibility layer |

**A whole plugin:**

```json
{
  "id": "com.example.hello",
  "name": "Hello",
  "version": "1.0.0",
  "main": "main.js",
  "permissions": ["tabs"],
  "commands": [{ "id": "hello", "title": "Say hello" }]
}
```

```js
webtiger.commands.on("hello", async () => {
  const tab = await webtiger.tabs.active();
  webtiger.ui.toast(`Hello from ${tab.title}`);
});
```

**What a plugin can add** (declared in the manifest): commands in the command bar; content scripts and styles for matching pages; toolbar buttons and menu items; sidebar panels and popovers (HTML in a sandboxed web view, created on demand, destroyed on close); address-field keywords and search providers; a new-tab page; themes (design-token overrides, including Space colours); filter lists; link rules; Space templates; a credential provider.

**Three easier kinds for people who do not write plugins:**

- **Tweaks.** "Tweak this site": pick an element to hide, change a colour or a font, add CSS or a line of script. A Tweak is a one-file plugin and can be exported and shared.
- **Userscripts.** A `.user.js` file with the usual header installs as it is. A defined subset of the `GM_` functions is supported.
- **Templates.** `webtiger plugin new` writes a working folder for each kind above.

**The API.** `tabs`, `spaces`, `groups`, `sites`, `windows`, `commands`, `storage`, `net.fetch`, `clipboard`, `notifications`, `ui`, `guard`, `router`, `history`, `scripting`, and events for each. Types ship as `webtiger.d.ts`, so an editor completes them without a build.

**Permissions.** Named in the manifest, shown in plain words at install, and enforced in the core: `tabs`, `spaces:read`, `history:read`, `net:https://api.example.com/*`, `scripting:*://*.example.com/*`. All-sites scripting, history and network access are marked as sensitive. A plugin is switched on per Space, so one can run in Work and not in Personal. There is no cookie API, no file system and no native code in 1.0.

**Idle cost.** A plugin's runtime is created for an event and released after 30 seconds of quiet, as an extension's service worker is, at a fraction of the memory.

**Making one.** "Load from folder" in settings reloads on every save. A plugin inspector shows logs, events and storage. `webtiger plugin pack` writes a signed `.wtplugin`. The public index is a file in a Git repository that anyone can propose a change to; no store server exists.

**Security.** Nothing installs or changes plugin code except the user's own action. Sync carries which plugins are installed and their settings, never code from a server. A signed block list can disable a plugin found to be malicious. Content scripts run in an isolated world where the engine has one (WebKit, CEF); on WebView2 and Android WebView they share the page's world, so the bridge gives them message passing only, validated in the core. Whether the runtime needs a second wall (QuickJS compiled to WebAssembly) is an open question for W0 and the W10 review.

**Web extensions.** After the plugin system, Apple first, through `WKWebExtension`. Nook shows it works and what it costs: shims for the APIs WebKit lacks, and password managers that need special care. It ships with a tested list, password managers at the top.

### 5.11 Sync

- **What syncs:** Spaces, Groups, Sites, Favourites, settings, link rules, the user's filter rules, the plugin list and plugin settings. **Not** cookies or site data (never), passwords (the platform's job), or history and open tabs (later, opt-in).
- **How.** Journal entries become records, encrypted on the device under a key that never leaves the user's devices. A new device joins by scanning a code from one already joined. There is no account.
- **Where (WT-D12).** A container interface: sync writes to whichever container the user chooses. Recommended first container: a small Go relay that stores opaque records, run by TigerCodes and self-hostable. Second: a folder the user picks, which works with iCloud Drive, OneDrive, Dropbox or Syncthing and needs no server at all.
- **Conflicts.** Newest change per field wins; a deletion wins unless the item was changed after it; order uses fractional positions so two devices can both insert.

### 5.12 Distribution and updates

| Platform | Channels (WT-D14) |
|---|---|
| macOS | Direct: Developer ID, notarised, Sparkle; this build offers the Chromium pack. Mac App Store: WebKit only |
| iPadOS, iOS | App Store, TestFlight |
| Windows | Signed MSIX direct, winget, Microsoft Store |
| Android | Google Play; F-Droid (a build with no proprietary dependencies); a signed APK |

### 5.13 Security principles

1. **A browser is a security product.** The address field never lies: the registrable domain is emphasised, look-alike international names are shown in their encoded form, and prompts name the site that asked.
2. **No private APIs.** The App Store and Play stay open, and an OS update cannot break what was never promised.
3. **Signed, pinned supply.** List bundles, the Chromium pack, plugin packages, the block list and app updates are each signed. The signing roots are kept offline.
4. **No servers that see browsing.** The static files carry no identifier. The sync relay sees ciphertext.
5. **`SECURITY.md` and a disclosure address from the first public commit.** A review of the address field, prompts and the plugin wall is a W10 gate.

---

## 6. Design and UX

### 6.1 Two layouts, one model

The layout is a view setting, per window. Switching it moves nothing and loses nothing.

| | Sidebar | Tab strip |
|---|---|---|
| Spaces | Icons at the foot of the sidebar; swipe to change | A chip at the leading end of the strip |
| Favourites | A row of tiles at the top | Icon-only tabs |
| Groups and Sites | A tree | Coloured chips that open into tabs |
| Temporary tabs | Below a divider | After the Groups |
| Address field | At the top of the sidebar | In a toolbar under the strip |
| Collapsed | A rail of icons, or hidden until the pointer reaches the edge | — |

The sidebar can sit on either side. Zen refuses a tab strip; Chrome's vertical tabs are an afterthought. Doing both properly is a point of difference.

### 6.2 What every window has

- **Command bar.** One field for addresses, searches, open tabs, Sites, Spaces, history, settings and plugin commands. Everything in the app is reachable by typing.
- **Split view.** Two pages side by side, three on a wide window. A split is saved with its Group.
- **Preview.** A link clicked in a Site opens over it; one key keeps it as a tab, another dismisses it.
- **Quick window.** A link from another app opens in a small window, unless a link rule sends it to a Space. One key moves it into a Space.
- **Guard and engine marks** in the address field (§5.8, §4.5).
- **Undo** for every organising action, including closing a tab and deleting a Group.

### 6.3 First run

No account, and under a minute. Four choices, each with a default: import (Arc, Chrome, Safari, Firefox, Edge); a style; a search engine; make WebTiger the default browser.

The style is one of two presets (WT-D15):

- **Classic.** Tab strip. Tabs stay until closed.
- **Tidy.** Sidebar. Temporary tabs are archived after 12 hours.

Both start with one Space. Every part of either preset can be changed later, one setting at a time.

### 6.4 Phones

In a compact width the address field sits at the bottom, within reach of a thumb, with the option of the top. The tab switcher is a full-height sheet. The layout setting chooses its form: the same tree as the sidebar, or cards. Swiping the address field moves between tabs; swiping the switcher's header moves between Spaces.

### 6.5 Tablets and Android foldables

1. **Window size classes, never device checks.** Folded is compact and gets the phone layout. Unfolded is medium or expanded and gets the sidebar or the tab strip.
2. **Folding loses nothing.** The activity is not recreated on a size change. Web views are held outside the composition, keyed by tab, so a fold does not reload a page or move its scroll position.
3. **Postures** come from Jetpack WindowManager's `FoldingFeature`:
   - *Tabletop* (half open, hinge horizontal): the page on the upper half; the address field, the tab list and media controls on the lower.
   - *Book* (half open, hinge vertical): split view with the divider on the hinge.
   - Nothing interactive is placed under a hinge that hides pixels.
4. **Large-screen rules.** Android 17 ignores orientation and resize restrictions above 600 dp, so the app is resizable from its first build. Two WebTiger windows side by side, drag and drop of tabs and links between them, keyboard, mouse and stylus are all in Phase W5.
5. **iPad.** Both layouts, several windows, the menu bar, pointer and keyboard, an external display.

### 6.6 iPhone Duo

The facts and the principles, which hold for any app:

- The outer display (5.4 inches) is compact width. The inner display (7.6 inches) is regular in both directions and reports as a phone.
- On the outer display, and on the inner display in landscape, iOS moves bars into one vertical bar at the side.
- Folding changes the scene's size and traits, not the app. The process and its web views stay.
- Split views become 50/50 around the fold. Sheets and menus keep out of it.

What it means for a browser:

1. **The toolbar is made of standard items with icons and visibility priorities,** so iOS can stand them up vertically. Back, forward, the tab switcher and the Space switcher keep their places; the rest overflow.
2. **The address field and tab strip are custom chrome,** so they read the reserved regions themselves (`ReservedRegion`) to stay clear of the fold and the camera.
3. **The inner display gets the tablet layout:** sidebar or tab strip, and split view with one page each side of the fold.
4. **Two windows on the inner display** show two Spaces at once.
5. **Laptop pose:** the page above the fold; the address field, tab list and keyboard below.
6. **No function depends on a pose.** Apple's rule.

This Mac already has what the Duo needs: macOS 27.2.1 and Xcode 27.2. The minimum OS stays at 26, with the iOS 27 APIs behind availability checks.

### 6.7 Design system and accessibility

One token file drives all three shells. Each platform keeps its own idiom: Liquid Glass on Apple, Material 3 on Android, Fluent and Mica on Windows. The information architecture is identical everywhere. A Space's colour tints its window.

Accessibility is a requirement of every phase: VoiceOver, TalkBack and Narrator; full keyboard use; text scaling; contrast themes; reduced motion; WCAG 2.2 AA.

---

## 7. Performance and memory budgets

Targets, measured by automated tests on reference devices (an 8 GB M2 MacBook Air, an 8 GB Windows laptop, a mid-range Android phone, an iPhone 15-class phone). W0 measures the baselines and may revise a number once, with the reason recorded.

**The standard session:** 5 Spaces, 200 Sites, 40 temporary tabs, one live page from the local test site.

| Budget | Target |
|---|---|
| WebTiger's own processes in the standard session (shell and core; the engine's processes are counted separately) | ≤ 120 MB macOS · ≤ 150 MB Windows · ≤ 110 MB Android · ≤ 90 MB iOS |
| The core's share, with the default lists loaded | ≤ 30 MB |
| A sleeping tab | ≤ 4 KB of memory; ≤ 250 KB on disk |
| 100 sleeping tabs | add ≤ 5 MB in total |
| A Space with nothing live | no process; ≤ 100 KB |
| Cold start to a usable window | ≤ 500 ms Mac · ≤ 700 ms Windows · ≤ 800 ms Android · ≤ 600 ms iPhone |
| Start-up loads | exactly one page |
| Switch to a live tab | the next frame |
| Wake a sleeping tab | snapshot within 50 ms; the engine loading within 100 ms |
| Address-field suggestions over 100,000 history rows | ≤ 10 ms at p95 |
| A Guard decision | ≤ 25 µs at p95 on the phone |
| Page-load cost of Guard on callback engines | ≤ 3 % against Guard off |
| Sidebar with 5,000 rows | no dropped frame at 120 Hz |
| Idle with every tab asleep | no timers; at most one wake-up a second |
| Download size | ≤ 25 MB on every platform, the Chromium pack apart |
| A contract round trip for a 200-row sidebar page | ≤ 2 ms at p95 |

**Published, reproducible numbers.** Phase W3 adds a public run of the kind Brave published in September 2026 (50 sites, 10 runs, memory and energy), scripted in `Tools/perf` so that anyone can repeat it.

**Memory in the app.** A Memory view lists live tabs and why each is awake, with a figure per tab where the engine provides one, and a "sleep all others" command.

---

## 8. Testing strategy: how the agent tests while it builds

1. **Headless first.** `cargo test` in `Core/` is the fast loop. The core runs against a **fake engine host**: scripted pages, redirects, subresources and failures, on a manual clock. "Open 50 tabs, advance 31 minutes, 49 are asleep" is a unit test.
2. **A test site in the loop.** `Tools/testsite` serves, on several local hostnames, pages that sign in, set every kind of storage, register a service worker, load third-party trackers, redirect, download, upload, ask for permissions and play media.
3. **One adapter suite for every engine.** The same behaviours run against WKWebView on Mac and iOS, CEF, WebView2 and Android WebView: event order, new windows, downloads, permissions, isolation, deletion, blocking, sleep and restore, script injection, recovery from a lost renderer. It is a contract test: one suite, every implementation. It is how a "not planned" engine would later be admitted.
4. **Isolation is tested as a security property.** Sign in under Space A; Space B must see no cookie, storage entry, cache hit, service worker or permission. Deleting A's logins must leave nothing.
5. **A blocking corpus.** A fixture of requests with expected verdicts, against lists pinned by hash. The WebKit rule lists and the request engine are checked against the same corpus, and their difference is a tracked number.
6. **UI and snapshot tests** per shell: XCUITest; UI Automation on Windows; Compose tests with Roborazzi. The design catalogue is snapshot-tested in light, dark and contrast themes, at three text sizes, per size class and per fold posture. Accessibility audits run on every screen.
7. **Performance tests** assert §7 and fail the build when a budget is passed. A soak test opens and closes 10,000 tabs and requires flat memory.
8. **Fuzzing:** address fix-up, the list parser, plugin manifests, the importers, the contract decoder, link-rule patterns.
9. **Security tests:** address-field spoofing cases, prompt origins, download names, plugin permission enforcement, escape attempts from the plugin runtime.
10. **Fake mode:** `WEBTIGER_FAKE_*` knobs seed a showcase of Spaces and pages, inject memory pressure and pin the clock, so UI suites are deterministic.
11. **One command.** `Tools/test.sh` and `Tools/test.ps1`, with the same sub-commands on every platform: `lint`, `core`, `unit`, `ui`, `perf`, `all`.
12. **Definition of done:** code, unit tests, a UI or snapshot test if it touches a screen, the adapter suite if it touches an engine, and the feature's `docs/features/NNN-*.md` updated.

---

## 9. Phases

Each phase ends with a working build on every platform it touches. **The Mac leads; a phase is not done until the other shells reach the same level (WT-D16).** Sizes are relative. Estimates in weeks would be guesses, so none are given; the human-side steps in §13 are the real calendar.

### W0 — Foundations, spikes and the Arc importer (medium)

**Goal:** the stack proven on all three shells, the unknowns measured, and Arc data safe.

- **First, because of 22 December:** `webtiger import arc` in `wt-import` and `wt-cli`. It reads Arc's local data folder and writes WebTiger's portable format: Spaces, folders, pinned tabs, Favorites, routing rules and, where the data allows, Boosts as Tweaks. Fixtures come from a real Arc folder (§13).
- The repository of §5.3; the core skeleton; the contract and `wt-ffi`; three shells that each open one address in one isolated login set through the contract; fake mode; the design catalogue; `Tools/test`; CI.
- **Spikes, each ending in a recorded answer:**

| # | Question |
|---|---|
| Q1 | CEF on the Mac: in-process against a separate host; memory once loaded; crash containment; a pack outside the app bundle under the hardened runtime; pack size |
| Q2 | Isolation on all four engines, for every kind of storage, and deletion. The lowest Android WebView that has profiles. The cost of each extra login set |
| Q3 | WebKit rule lists: compile time and memory on the oldest supported iPhone; chunk size; the corpus difference against the request engine |
| Q4 | Request callbacks: the cost of `WebResourceRequested` and `shouldInterceptRequest` for every request; `adblock-rust`'s threading mode |
| Q5 | Sleep and restore fidelity per engine; saving WebKit's session cookies |
| Q6 | Baselines for every budget in §7 |
| Q7 | QuickJS on iOS, Android and Windows Arm64: size, memory per runtime, start time. Is a WebAssembly wall affordable? |
| Q8 | Passwords: does the Mac's AutoFill reach web forms in WKWebView? What each entitlement requires |
| Q9 | WinUI 3 with a WebView2 profile per Space in C++/WinRT; WinUI's memory baseline against the Windows budget |
| Q10 | iPhone Duo: custom chrome with reserved regions and vertical bars, in the simulator and in Device Hub |
| Q11 | DRM video in WKWebView; WebUSB, WebSerial and WebHID in WebView2 |

**Exit:** `Tools/test all` green; each app loads a page through the core; every question answered; §4 and §7 revised once where the answers require it.

### W1 — A browser (large)

**Goal:** a daily-drivable browser with one Space on every platform.

The store and journal; tabs and windows; navigation, new windows and popups; the address field with fix-up and search; history; downloads; find; zoom; permission prompts; error and certificate pages; sign-in prompts; uploads; context menus; outside links; **platform password autofill and passkeys**; session restore after a crash; the first-run flow with import.

**Exit:** the adapter suite passes on all four Tier 1 adapters; a day's ordinary use needs no other browser.

### W2 — Spaces, Groups, Sites; sidebar and tab strip (large)

Spaces with their login sets, colours and icons; shared logins; the tree with drag and drop; Favourites; temporary tabs; both layouts; the phone switcher; the command bar; keyboard maps per platform; several windows; private windows; undo.

**Exit:** the isolation tests pass; switching layout changes nothing in the model; 5,000 rows scroll within budget.

**Where W2 stands (2026-11-23).** Built: Spaces with their login sets, colours and icons, and shared logins (024, 025, [050](050-a-spaces-icon.md)); several windows and private windows (037); undo for a closed tab (033); the keys of each system (034 to 036); Sites (039), Groups (041) and Favourites (042); both layouts, on the Mac and on a touch screen's wide windows (043); a tab moved a place by a command, and on the Mac by dragging (045); the command bar: Spaces and commands in the address field's list ([048](048-the-command-bar.md)); a site's icon, on every system (046: where WebKit hands none over the app fetches the one a page names, as nobody); the phone's switcher (047); undo for what is done to the tree (044); the tidying of temporary tabs into a Space's Archive, for a Space that is given a time ([049](049-tidying-temporary-tabs.md): never, until a person says). Reading an imported file into Spaces ([085](085-an-imported-file-becomes-spaces.md), ahead of Arc's last day): the core's part is built (contract 1.74), and the Mac, the iPad, the iPhone and Android have the command and the page that says what a file holds before anything is made; the system's own picker for the file has been tried by nobody (no test may show it), and on a device no test makes the Spaces (it was done by hand on the emulator). The file's archived tabs are kept too ([086](086-an-imported-files-archive.md), contract 1.75): each in the Archive of the Space it came from, the newest thousand of a Space, with the time the file gives. A Space's data is cleared from the same page ([089](089-clearing-a-spaces-data.md), contract 1.79): what its sites kept, on every engine, with its open pages loaded again; its tabs, Sites and history stay. A Space is deleted ([088](088-deleting-a-space.md), contract 1.78), from the page that edits it and after a question that says what goes: with everything that is its own, and with its logins where no other Space has them, the engine's store for which the shell is asked to delete (WebKit's adapter does; Android's clears it at once and deletes its profile at the next start, which is when the WebView lets one go). A tab is moved to another Space ([090](090-a-tab-moved-to-another-space.md), contract 1.80), from its own menu and a page that lists the Spaces: with the same logins its page goes with it; with other logins, which the page says before the choice, the tab arrives asleep and loads there under the new ones (the plan's §5.6). The Spaces are put in another order ([091](091-the-spaces-in-another-order.md), contract 1.81) from the page that edits one, a place at a time. Not built: dragging in the tree on a touch screen (on the Mac a tab and a Group are dragged, along the top and down the side, [045](045-moving-in-the-row.md) §5b; elsewhere a tab is moved a place by a command); the phone's switcher as cards (it has the sidebar's tree, [047](047-the-phones-switcher.md); cards wait for pictures of pages). Of the exit: the isolation tests pass; that switching the layout changes nothing in the model is tested in the core (043 §8); **the 5,000 rows are measured in part** ([043](043-the-sidebar.md) §8a): the standard session is well inside the contract's budget; at 5,000 rows a change costs the core about 4 ms and tells the window the whole row again, which telling only what changed (W3) is to mend; the sidebars make their rows as they come into view; no frame was counted.

### W3 — Sleeping tabs and the budgets (medium)

The lifecycle of §5.7; snapshots; keep-awake reasons; live-tab limits; pressure handling; tidying and the Archive; the Memory view; every §7 budget as a failing test; the published run.

**Where W3 stands (2026-11-24).** Built: tidying and the Archive (049, with W2). What a sleeping tab keeps ([051](051-a-tabs-kept-state.md)), in the core and both shells: a tab's state is asked for when it leaves the front, kept in the store, dropped when the tab goes elsewhere or its history is forgotten, and handed back when the tab wakes, so that a tab that left the front wakes as it was, from its engine's own state. What keeps a tab awake ([052](052-what-keeps-a-tab-awake.md)), in the core and both shells: sound, the camera or the microphone, typed text, a download, a question, a load. The sleep time ([053](053-a-tab-sleeps-by-itself.md)): a tab out of sight for half an hour, with no reason to be awake, is put to sleep and wakes as it was. The limit of live tabs ([054](054-the-limit-of-live-tabs.md)), in the core and both shells: each shell says what it runs on, and no more tabs are alive than the device holds (three on a phone, six on a tablet, by its memory on a desktop), the ones longest out of sight sleeping first. The system short of memory ([055](055-the-system-short-of-memory.md)), in the core and both shells: a shell that hears its system say so tells the core, short or very short, and the tabs out of sight with no reason to be awake sleep at once; a Mac, an iPhone and an iPad hear the system's memory-pressure source, and Android, which no longer tells a running app from Android 14, is asked once a minute. With it the three ways a tab comes to sleep by itself are built. The list of what is awake, with "sleep all others" ([056](056-what-is-awake.md)), which is the plan's Memory view without its figures: built in the core and in both shells, as the fifth list of the Library. The Library ([057](057-the-library.md)): the sheet that History, Downloads, Permissions and the Archive shared, with its switch on a line of its own on every system so that it holds as many lists as there are. Marks in the row for what a tab is doing ([058](058-marks-for-what-a-tab-is-doing.md)), in both shells: a speaker after the name of a tab that plays a sound, a recording mark for one whose page holds the camera or the microphone, and the words for a screen reader. And a sleeping tab's picture ([059](059-a-sleeping-tabs-picture.md)): taken as the tab sleeps, kept with its state, and drawn where its page will be while it wakes (contract 1.50). The budgets as tests ([060](060-the-budgets-as-tests.md)) are begun: what the core holds was measured (a sleeping tab is 2 KB, a start on the standard session 281 KB), the standard session is a fixture, and the budgets that are counts are tests held at the budget, on disk, at a start, in the core's memory and in its timers (idle, none is going); the one that was not met (a Space left after its row was arranged) is met since a Space that is not shown is put away ([061](061-a-space-put-away.md)); and the budgets that are times are measurements that fail at the budget, run by `Tools/test.sh budgets` (met on this Mac, which is no reference device); and the Mac app's start and its own memory on the standard session are measured by `Tools/perf/mac.sh`, which fails at the budget (a window after about 200 ms and 53 MB at most here, where 500 and 120 are allowed; the first start after a build was over once, at 673 ms; contract 1.51, for fake mode to start on that session). A row's line of things to undo keeps what each thing changed, and not the row ([062](062-a-shorter-line-to-undo.md)): 0.8 MB for fifty things done to a row of two thousand, where it was 28.7. The script of the published run is built for the Mac ([063](063-the-published-run.md), contract 1.52: fake mode opens a list of addresses by itself, and has the device's own limit of live tabs): it says what the app's own process and the engine's hold, and the energy they used, and was tried with the test site alone. Not built: the phone's switcher as cards, which these pictures make possible; the app measured on the other systems, which waits for a device. **Not done, and the owner's: the published run itself,** on a list of sites the owner chooses.

### W4 — Guard (large)

The request engine and fast path; lists and the daily bundle; the WebKit compiler; page fixes; the three levels of switch; the Guard panel; link cleaning; HTTPS first; third-party cookies; Global Privacy Control.

**Exit:** the corpus passes at its targets on every engine; a site's switch takes effect in one reload.

**Where W4 stands (2026-11-30).** Built: the request engine and the fast path ([064](064-guards-request-engine.md)): the core holds the blocker (`wt-guard`), answers for a request whether a page may fetch it, and the fast path asks it from any thread; a corpus of this repository's own rules holds the answers, and a decision is a microsecond on this Mac where the phone's budget is 25 (contract 1.53, for a suite's rules). Android's adapter asks it for every request, with what the request is for as far as the WebView tells and the core can guess from the address ([065](065-a-requests-kind-on-android.md)), and a request it refuses is not made. The core keeps a person's own rules and puts them in force the moment they are set ([066](066-a-persons-own-rules.md), contract 1.54), though no shell has a place to write them yet. Guard's three switches (everywhere's, a Space's, a site's within a login set; [067](067-guards-switches.md), contract 1.55) are kept, heeded by the fast path from the next request, and said to a window of the page in front; a site's switch reloads its tab. No shell shows or sets them yet. An address from another app, and a link opened in a tab of its own that leads to another site, are loaded without what is there to follow the click ([068](068-link-cleaning.md)); a link pressed in a page is not cleaned yet. A link's menu, on every system, has "Copy Clean Link" under "Copy Link": the shell asks the core what the link is without what follows a click, and copies its answer (068 §3, contract 1.58). Every page is told Global Privacy Control ([069](069-global-privacy-control.md), contract 1.56): its scripts read it in every frame, and each load the browser itself begins carries the header. A site in another site's page is not sent its cookies, and what it sets there is not kept ([070](070-third-party-cookies.md)): WebKit's own doing, and the System WebView's setting, held by the same tests on each. On Android, where the WebView hands such a site the storage it has as itself, the adapter keeps it apart on the core's word ([071](071-a-third-partys-storage-on-android.md), contract 1.57): a frame of another site than the page's finds nothing its site stored, and is refused the stores that last; it stops the plain use, is not a wall, and its two known ways round are said. A link that WebTiger itself loads for a page (one opened in a tab of its own) and that leads to another site is loaded as a page's navigation and not as the person's own ([072](072-whose-navigation-it-is.md), contract 1.59): a cookie a site keeps for visits begun at itself (`SameSite=Strict`) stays behind, as it does for a click, where before it went with such a tab on every system. The engines were measured first, and agree; each adapter sends the tab there by a script in the empty document it begins with, and loads nothing when it cannot. The link is held against the document that has it, as the engine says whose that is, and not against the page ([073](073-the-frame-a-link-is-in.md)): a link in a frame, and one the shell can say nothing of, arrive as a visit another site sent, so that such a tab never carries more than a click would. The engines were measured for that too, and do not agree about a click in a frame, which is why it is every frame. **There are no lists, and no place to write rules, so Guard blocks nothing yet outside a suite.** Guard on WebKit is built ([076](076-guard-on-webkit.md)): the core makes the list of rules as WebKit reads one, a rule's kinds in WebKit's own words, and hands it to a shell that has WebKit; the adapter has WebKit compile it, keeps it by a name made of the rules, and puts each web view under it where the core says Guard is on for the page that is to be, asked as the navigation is decided; a window a page opened has what is attached to it to itself. On a Mac and an iPhone simulator, with the real core and the real engine, a suite's rules refuse what they name, and a site's switch takes hold in one reload: W4's exit, for the rules there are. HTTPS first reaches a page's own navigations ([077](077-https-first-a-pages-navigations.md)): a link that is pressed, what a script does, a form that asks for a page and an address a server sends a load on to are tried at their secure address first, each adapter asking the core where its engine asks about a navigation and refusing where the core says so, and the core loading the secure address in its place; a secure address that sends the tab back to the clear is offered in the clear and not followed. A form that sends what was typed into it goes as written. The Guard mark and its panel are built ([078](078-the-guard-mark-and-its-panel.md)), in the core and in both shells: a shield in the address row says whether Guard is on for the page that is shown, and the panel behind it turns Guard off for the site by one press, which loads the page again, with the way back and, a step further in, the Space's switch and everywhere's; with no count of what was refused, there being no lists to refuse by. A person's own rules have their page ([079](079-the-page-of-your-rules.md)), in both shells: one text, saved whole, reached from Guard's panel and from the command bar, with what the core says of it (how many lines are rules in force on this device's engine, and how many it cannot use); until there are lists it is the only way Guard refuses anything for a person. A rule that hides part of a page ([080](080-what-a-rule-hides.md)), the first of the page fixes: a line of a person's rules that names a thing by a selector, for every site, for a site, or for every site but some, with exceptions; hidden from the page's first script on, in the page and in the frames within it, on WebKit by the list it holds and on Android by a script of the adapter's that asks the core as each document starts; under Guard's switches; each app's own test writing the rule and seeing the thing gone. Not built: the lists and the daily bundle (which public lists may be checked in is the owner's to say first; what each list's licence allows was read on 2026-11-29 and put to the owner; the part that does not wait for that, a list a person adds by its address, is built: a person adds one on a page of Guard's in either app, the shell fetches it as nobody, the core keeps it and makes Guard's rules of it with their own, and WebKit is handed them in parts ([081](081-a-list-a-person-adds.md)), and on Android what a list hides on every site is found by the classes and ids a page has ([082](082-hidden-by-what-a-page-has.md));  the rest of page fixes (what reads a page's text, changes it, or puts a script in it); and kinds within a switch. What Guard refused on a page is counted by the core and said in the panel on every system ([083](083-what-guard-refused.md)): every request on Android; and on Apple's systems what WebKit lets anybody hear of (a page's pictures, scripts, style sheets, films and sounds, and not its frames, fonts or what its scripts fetch), said as the plain number by the owner's choice of 2026-11-30. HTTPS first is built for the loads the core begins ([075](075-https-first.md)): an address in the clear that is typed, comes from another app, is opened in a tab, is a Site's home or a tab that comes back, is tried at its secure address first, and where that cannot be had the tab says so and offers the address in the clear, by one button that says what it does; on Apple's systems and on Android, each app's own test running it against its real engine. A link that is pressed, a redirect and what a script does are the engine's still, and go as written. Link cleaning's last step is built ([074](074-a-pressed-link-cleaned.md)): a link that is pressed in a page and takes it to another site arrives without the tail that follows a click, as the visit the click is, each engine its own way as the measuring left it (WebKit where it asks about the navigation, the System WebView at the click itself); what a page's script or a form does, and a link in a frame, go as written.

### W5 — Split view, tablets, foldables, iPhone Duo (medium)

Split view; Android postures and continuity; multi-window and drag and drop; iPad windows; the Duo on both displays and in every pose; Windows snap layouts, touch and pen. Runs alongside W6, which touches a different shell.

**Where W5 stands (2026-12-05).** Split view's core is built ([084](084-split-view.md)): which tabs of a row are shown side by side, which is in use, what becomes of a split when a tab is closed, sleeps, is tidied or comes back, undo, and a split kept across a quit (contract 1.73; the store's version 20). The Mac and the iPad draw one (two pages side by side where each has 320 points, a frame round the one in use, a press in a page that makes it the one in use, "Split View" and "Close Split" in the command bar and the Mac's View menu); a phone is offered none. Android draws the same, a tap in a page making it the one in use; at a tablet's width it is drawn on the JVM, and ran once by hand on an emulator told it is that wide. The line between the two pages is dragged ([092](092-a-divider-that-moves.md), contract 1.82): how the width is shared is the split's, and is kept. A split of two is given a third page where the window has room for three ([093](093-three-pages.md), contract 1.83), each line between two pages dragged on its own. Split view has keys ([094](094-keys-for-split-view.md)): ⌘\ for "Split View" and "Close Split", and ⌥⌘← and ⌥⌘→ for the page on either side of the one in use (Ctrl+\, and Ctrl+Alt with an arrow, on Android). On a Mac a tab of the row let go along either side of the page is put beside it, at that side ([095](095-a-tab-dragged-beside.md), contract 1.84). What is left of split view is what was put off: a tab dragged to a side on a touch screen, which waits for dragging there; foldables. Of several windows: every window that is not private is kept across a quit, and on a Mac each comes back as a window of its own ([096](096-every-window-kept.md), contract 1.85, the store's version 24); a tab moves to a window of its own on a Mac ("Move Tab to New Window", [097](097-a-tab-moved-to-another-window.md), contract 1.86); the core moves a tab to another window where it is let go, but another window's row does not hear a drag of the row yet, which waits for the owner's word on offering the drag beyond the app. (W4 is as far as it goes without the owner's word: which public lists Guard ships, and the rest of page fixes.)

### W6 — Chromium on the Mac (large)

The pack: download, verification, updates, removal, the minimum-safe-version rule. The CEF adapter passing the adapter suite. The engine mark, the per-Site and per-Space choices, engine link rules, the "this page needs…" offers, DRM routing to WebKit.

**Exit:** any Site opens in either engine on the Mac; with the pack absent or unloaded, WebTiger's footprint is unchanged.

### W7 — Power and platform integration (medium)

Preview; the Quick window; link rules; picture-in-picture and media controls; print and PDF; share in and out; default-browser flows; Shortcuts and App Intents, jump lists, Android shortcuts; Spotlight for Sites; the importers for Chrome, Safari, Firefox and Edge.

**Where W7 stands (2026-12-08).** Link rules are begun ahead of the rest ([087](087-link-rules.md)): a file written from Arc has them, and until there are rules here the import ([085](085-an-imported-file-becomes-spaces.md)) can only count them. A rule sends an address that comes from another app to a Space; an engine chosen by a rule waits for W6, and the Quick window is built in the core and drawn on a Mac (below). The core's part is built (contract 1.76, the store's version 21): the rules are kept, said, added and taken away, and an address from outside opens in the Space of the first rule that means it. The Mac, the iPad, the iPhone and Android have the page for rules, from a command in the command bar: the rules as sentences, one added and one taken away. A file's rules that name one of its Spaces are kept when the file is imported (contract 1.77). A real link from another app, with a rule, has been tried by hand on Android's emulator and on no Apple system. The importer for Chrome, Edge and Brave, their bookmarks, is built ([098](098-importing-from-chromium-browsers.md)): `webtiger import chrome`, `edge` or `brave` writes the file the import page reads, and has never been run against a real browser's folder. A file of bookmarks another browser exported is read by the import page itself, and made one Space ([099](099-a-file-of-bookmarks.md)); no file a browser wrote has been read by it, and Safari's has not been seen. Preview is built in the core and on every system ([100](100-preview.md), contract 1.88): a link pressed in a Site's page that leads to another site opens over it, and is kept as a tab or closed; the core decides which links do, and opens, keeps and closes the Preview, and a wide window draws it in a panel (a Mac's, an iPad's, Android's), a phone in a sheet. The Quick window is built in the core ([101](101-the-quick-window.md), contract 1.89): an address from another app that no rule sends to a Space opens, where the shell draws one, in a window of the core's with one tab, apart from the Spaces and in the logins of the one the window shows, and one request moves it into that Space as a tab, alive. On a Mac the app draws it: a small window of its own, in front, which ⌘O moves into the Space as a tab; what its page opens opens in one too, and ⌘F finds on its page. Android's is its own step. The importer for Firefox's bookmarks is built ([102](102-importing-from-firefox.md)): a command writes the file, and the import page says it is from Firefox. The importer for Safari's bookmarks and its Reading List is built ([104](104-importing-from-safari.md)): `webtiger import safari` reads Safari's own file, a property list in Apple's binary form, with a reader of the core's own, and has never been run against a real one; and the import page says it is from Safari. Shortcuts from outside the app are designed ([103](103-shortcuts-from-outside.md)), and Android's are built: its launcher offers a new tab, a private window and two Spaces. On Apple's systems its four intents, and on the iPhone and the iPad its App Shortcuts, are built, for the Shortcuts app, Spotlight and Siri to ask WebTiger to show a Space, open a new tab, a private window or an address; that the system finds and runs them is still to be seen by hand. Printing a page and saving it as a PDF are designed ([105](105-printing-and-pdf.md)), and the core's part is built (contract 1.90): which page may be printed, the names of the job and of the file, a PDF as a download, and a page's own asks, honoured within Chromium's waits. On Apple's systems a page is printed with the system's panel and saved as a PDF, from the Mac's File menu and the command bar, and a page's own `print()` is heard; on Android a page is printed with the system's printing, which saves a PDF itself, from the command bar or Ctrl+P, and a page's own `print()` is heard there too. Android's printing has been seen by hand on its emulator; Apple's panels have not been seen yet. Sharing a page with another app is designed ([106](106-sharing-a-page.md)), and the core's part is built (contract 1.91): a window says what the page it shows would be shared as, its address without what follows a click where Guard is on for its site, and its title. Share… is in the Mac's File menu and in the command bar on every system, and shows the system's own way of sharing; fake mode puts the address on the app's own clipboard instead, and shows nothing of the system's. Android's share sheet has been seen by hand on its emulator; Apple's have not been seen yet. Sharing in, another app sharing a page or words with WebTiger, is built on Android ([107](107-sharing-in.md), contract 1.92): WebTiger is in the system's share sheet for text, and the core opens the first address of the web in what is shared, as a link from another app, or searches for the words. On a Mac the Services menu of other apps offers "Open in WebTiger" for a selection with an address in it, which the core reads as Android's share sheet hands it, and "Search With WebTiger" for any ([108](108-the-macs-services.md)); the iPhone's and the iPad's share sheet wait for the owner (§11.1). The default browser is built on the core, Android and a Mac ([109](109-the-default-browser.md), contract 1.93): asked once at the first run, after where searches go, where WebTiger is not the default and the system lets it ask, and offered in the command bar after; the system asks the person in its own way. An iPhone and an iPad say that their system lets WebTiger neither, until Apple grants the app the browser entitlement. What is playing among a window's tabs, with controls for it in the sidebar, is designed and built ([110](110-what-is-playing.md)): its core (contract 1.94), Android's part and Apple's. Picture in picture is designed ([111](111-picture-in-picture.md)) and tried on the simulators and the emulator: the iPad's WebKit puts a page's film in the system's window when the adapter's script asks; the iPhone simulator has none; Android's WebView has none, and there 111's part needs a page full screen, which is built since ([112](112-a-page-full-screen.md)). Its core is built (contract 1.96): a film that plays, heard, is asked into picture in picture as its tab is left and back as the tab is shown again, the person asks from the command bar, and a tab is kept awake for it. Apple's adapter is built: it says that a page's film plays and that one is in picture in picture, and puts it there and brings it back, with a stand-in of its own for the system's window in fake mode and in the suites; and Apple's window, whose command bar offers Picture in Picture and Leave Picture in Picture, and whose row marks a tab whose video is there. Android's part is built: its activity went into picture in picture with a page's film full screen, as tried on the emulator; and the core offers picture in picture, and asks for it as a tab is left, only where the shell says its engine has it of its own (contract 1.97), as Android's System WebView has not; and its window goes there as the person leaves the app with a film playing full screen, and comes back, the page full screen still; and closing the system's window pauses the sound of the tab whose page it showed. A page full screen is designed and tried on every system but Windows ([112](112-a-page-full-screen.md)): before it no page could go full screen in WebTiger on any of them; WebKit does it itself once the engine lets it, with a notice of its own on an iPhone and an iPad, and the System WebView once the shell takes its view of it. Its core is built (contract 1.95): which tab a window has full screen, and a page out of sight asked to leave; and Apple's systems: the adapter lets WebKit do it, says so, and has a page leave when the core asks, and a Mac's window shows the site's name and how to leave over WebKit's full screen; and Android: the window shows the WebView's view of the page over everything, the system's bars hidden, with the same notice, and the system's Back has the page leave. It was built before 111's part on Android, which needs it. Sites in the system's search, the plan's "Spotlight for Sites", are designed ([113](113-sites-in-search.md)) and built in the core and on Apple's systems (contract 1.98, the store's version 25): a Site has a key of the core's, which it keeps across a quit and wherever it goes and which is never given twice; the core lists every Site and shows one by its key, in the window whose row holds it. On Apple's systems the app tells the system's search every Site as it starts and as it goes behind, and a Site picked there, or in the Shortcuts app's "Open Site", is shown in its Space, in front; fake mode, a profile and the suites tell a stand-in, and nothing is put in a Mac's search by a test or a trial. On the iPhone simulator the system's search was seen, in a trial by hand, to find a Site and to have the app show it in front, with the app signed as a person's is; built with signing off, as the suites build it, the system takes nothing of the app's. Android has nothing of it (113 D6). Nothing else of W7 is begun.

### W8 — Plugins (large)

The host and its limits; manifests and permissions; the API; content scripts on every engine; panels; Tweaks and their editor; userscripts; the inspector; `webtiger plugin new`, `dev` and `pack`; the index and block list; six example plugins; the credential-provider interface with TigerPassword. Stretch: web extensions on Apple.

**Where W8 stands (2026-12-14).** The plugin host is designed ([114](114-the-plugin-host.md)): QuickJS in the core, through the `rquickjs` crate, as WT-D11 has it, the owner's choice of 2026-12-14; one runtime for each plugin, on a thread of the plugins' own, with a ceiling on its memory and limits on each event; a plugin a folder with a manifest and a script, which the shell reads from a folder the person picks and the core checks, keeps and runs; its commands in the command bar; and the first of the API, a command's handler, the tab in front and a message to the person. Its first step, a trial of the engine, is done: `rquickjs` builds for every system the core is built for, its bindings for iOS and Android made as it is built, and its limits held on a Mac, in the iPhone simulator and on Android's emulator; the engine adds about a megabyte. Its second is built: the host, in a crate of its own, and the core's side of plugins, with the store and the contract (1.99): a plugin read and loaded, listed, switched and removed, its commands offered in the command bar and run on the plugins' thread, the tab in front told to one that may be told it, and what it shows sent to its window. No shell shows a plugin yet (114's steps 3 and 4). Whether Apple's review takes a plugin a person loads on an iPhone is the owner's to weigh (§11.1). Nothing else of W8 is begun.

### W9 — Sync (medium)

Records, keys and pairing; the relay and the folder container; conflict rules; a test that replays two devices' journals in every order.

### W10 — Hardening, beta, 1.0 (large)

Soak, fuzz and performance gates; the security review; accessibility audits; localisation; opt-in crash reports; the update channels; contributor documents; the website; store submissions.

### After 1.0 (candidates, unordered)

Web extensions in breadth. WebKit on Android as an experimental pack. A CEF build with system codecs. History and open-tab sync. A Linux shell. WebAssembly plugins. Managed configuration. WebKit on Windows and Chromium on iPhone, each if its condition in §4.2 is met.

---

## 10. Milestone summary

| Phase | Outcome | Size |
|---|---|---|
| W0 | Stack proven on three shells; unknowns measured; Arc data importable | M |
| W1 | A browser you can use all day, one Space | L |
| W2 | Spaces, Groups, Sites; sidebar and tab strip | L |
| W3 | Sleeping tabs; budgets enforced and published | M |
| W4 | Guard on every engine | L |
| W5 | Split view; foldables and iPhone Duo | M |
| W6 | Chromium on the Mac | L |
| W7 | Preview, Quick window, link rules, system integration | M |
| W8 | Plugins, Tweaks, userscripts | L |
| W9 | Sync | M |
| W10 | Hardening and 1.0 | L |

W1 to W4 are the critical path. W5 to W9 can be reordered by what is wanted first.

---

## 11. Decisions

**All eighteen were accepted as recommended on 2026-11-18.** The alternatives stay in the table as the record of what was weighed.

| # | Decision | Recommendation | Main alternative |
|---|---|---|---|
| **WT-D1** | Engine strategy | **System engines; no fork.** A second engine only where it embeds without a fork | Fork Chromium everywhere: full extensions and control, at the cost in §4.3 |
| **WT-D2** | Engines at 1.0 | **Accept §4.2:** both on the Mac; WebKit on iPhone and iPad; Chromium on Windows and Android | Delay 1.0 for a second engine on more platforms; none is ready |
| WT-D3 | CEF on the Mac | In-process, windowed, loaded on first use; official CEF builds, with video and DRM sent to WebKit. W0 confirms | A separate host process; a custom build with codecs |
| **WT-D4** | The core | **One Rust core for all five apps from the first commit, with the view models in it** | Apple-native logic first, ported to Rust later |
| WT-D5 | The contract | One protobuf contract over a four-function C ABI, plus two fast-path calls | UniFFI, whose C++ binding is third-party |
| WT-D6 | Shell stacks | Swift; C++/WinRT and WinUI 3; Kotlin and Compose | — |
| WT-D7 | Minimum OS | macOS 26, iOS and iPadOS 26, Windows 11 22H2, Android 10 with a current WebView | 27 on Apple: simpler, fewer users |
| **WT-D8** | Licence | **MPL-2.0**, contributions under the DCO, and a trademark policy for the name | GPL-3.0 (conflicts with the App Store unless every contributor signs a CLA); Apache-2.0 (forks may close) |
| WT-D9 | Spaces and logins | A new Space has its own; it may share another's; many-to-one in the schema | Strictly one each: simpler, and wrong for two work Spaces on one account |
| WT-D10 | Guard defaults | On. The lists in §5.8. A signed daily bundle built here | Off by default; fetch every list from its origin |
| **WT-D11** | Plugins | **QuickJS in the core plus content scripts.** Web extensions later, Apple first. The owner's, 2026-12-14: QuickJS-ng, through the `rquickjs` crate ([114](114-the-plugin-host.md) D1) | WebExtensions as the base: uneven, and nothing on Android |
| WT-D12 | Sync | No account; encrypted on the device; a self-hostable Go relay first, a folder second; Phase W9 | The user's own cloud storage only: no server, clumsier on phones |
| WT-D13 | Passwords and passkeys | The platform's service; entitlements requested in W0; no vault of our own; a provider interface with TigerPassword first | Build a vault: a second product |
| WT-D14 | Distribution | §5.12, with the Mac App Store build WebKit only | Direct only on the Mac |
| WT-D15 | First run | One Space. Two presets: Classic (strip, no tidying) and Tidy (sidebar, 12 hours) | Arc's behaviour as the only default |
| WT-D16 | Phasing | Parity per phase, the Mac leading; the Arc importer first | The Mac to 1.0, the others after |
| WT-D17 | Search and money | DuckDuckGo is the default search engine, shown at first run with the others to pick instead (Google and Bing among them); suggestions off; no search deal, no telemetry, opt-in crash reports. (The default is the owner's decision of 2026-11-20; before it, the user had to pick one at first run) | A default search partner: an engine that pays to be the default |
| WT-D18 | Names | Guard, Tweaks, Preview, Quick window, Link rules; "core" for Rust, "engine" for the web | — |
| WT-D19 | A certificate that is not trusted | A person may go on past one, after a warning, by two deliberate presses; the exception is one certificate, one site, one login set, until the app quits, and the page is marked not secure ([026](026-past-a-certificate.md)). The owner's decision, 2026-11-20 | No way past: a router or a device of one's own could not be reached at all |
| WT-D20 | Cookies | A cookie is sent to the site it belongs to and to no other, on every system, whoever moves the bytes. Where a shell fetches something itself it follows whoever sends it on by hand ([027](027-cookies-stay-with-their-site.md)). The owner's decision, 2026-11-20 | The system's downloader on Android, which hands one site's cookies to the next |
| WT-D21 | Searching from other apps | On Android, "Search with WebTiger" is in other apps' menu of selected text; the words are only ever searched for, with the engine the person chose ([028](028-search-from-other-apps.md)). The owner's decision, 2026-11-20 | Nothing of WebTiger's that other apps can start |
| WT-D22 | The mark beside the address | It speaks of a page that has arrived: nothing is said of an address on its way, or of one that failed ([029](029-the-mark-waits-for-the-page.md), [026](026-past-a-certificate.md)). The owner's word, 2026-11-20 ("use suggestions"), on a question put to them | A padlock from the address's scheme alone, before any connection is made |
| WT-D23 | Opening a download | The system opens it, not WebTiger: with whatever the device has for its kind on a Mac and on Android, and in the system's own preview on an iPhone and an iPad, which have no other way ([030](030-open-a-download.md)). The owner's, 2026-11-21 | Showing a downloaded file in a tab; an iPhone list with nothing to press |
| WT-D24 | Links from other apps | WebTiger answers the system's request to show an address of the web, on Android and the Mac, and so is among the browsers the system knows; only an address of the web is opened, and never mended or searched for ([031](031-links-from-other-apps.md)). Being the browser links go to stays the person's choice, in the system's settings | Leaving it until the first run asks about the default browser |
| WT-D25 | Bringing back a closed tab on a phone | The button for a new tab, held, offers "Reopen Closed Tab", on the iPhone, the iPad and Android ([033](033-a-closed-tab-comes-back.md) §6). The owner's, 2026-11-21, on what was built as provisional | A line across the window that says a tab was closed, with "Undo" |
| WT-D26 | What a private window is | A login set of its own, thrown away with the window; nothing of it is written or offered back, and nothing from history is offered in it; a closed private tab is not brought back; a download's entry is listed until the app quits and its file stays; two private windows share nothing; it says "Private" in words; on Android its profile is deleted at close and looked for again at start ([037](037-private-windows.md) §4). The owner's, 2026-11-21 | Offering the ordinary history in a private window; one login set for all private windows; no private windows on Android |
| WT-D27 | Where a private window is on a phone | The list of Spaces ends with "Private Window"; the window then says "Private" where a Space's chip is, and the page behind that chip says what private means, with Close Private Window and the way back to the other window ([037](037-private-windows.md) §5.3). The owner's, 2026-11-22, on what was built as provisional | A button of its own in the strip; a gesture |
| WT-D28 | An open tab offered while typing | A page that is open in another tab of the row is offered first, at most three such, and choosing one brings that tab in front; an empty tab that was typed in to get there is closed ([038](038-an-open-tab-is-offered.md) §6). The owner's, 2026-11-22: "close the empty tab", on what was built with the empty tab left open; the rest as it was built and reported | The places of history first; the empty tab left open |
| WT-D29 | What a Site is | A tab that is kept: first in its row; closed, it sleeps at its home and stays; brought in front, it wakes there; closing one never wakes another; it is of the row it was kept in; none in a private window. The words are "Site", "Keep as Site", "Stop Keeping"; the key is ⌘D on a Mac and Ctrl+D on Android; in the strip a Site has a mark, and is drawn fainter asleep ([039](039-sites.md) §6). The owner's, 2026-11-22, on the seven choices as recommended | A closed Site sleeping where it was, or Arc's two closes; "Pin Tab"; no key yet |
| WT-D30 | One catalogue of words, at build time | Every user-visible string is in one file; one Rust tool in `Core/` writes every platform's file from it, and `lint` fails on either machine when one is stale; Swift asks by generated name, so a deleted string stops the build; a string must take the same arguments in every language and on every platform. No shell asks the core for a word while it runs, and no word is fetched from anywhere ([040](040-one-catalogue-of-words.md)). The owner's, 2026-11-22: no cost in speed or in safety | Words asked of the core at run time; words fetched from a server |
| WT-D31 | A Site's home that moves | Where a load of a Site's home lands is its home: an address that sends the browser on to another is at that other ([039](039-sites.md) §7b). The owner's, 2026-11-22: "the site that is redirected to should be the decided home page for that site" | The Site is away at once, and its home is the address it was kept at for ever |
| WT-D32 | Where undo for the tree is asked from | On the Mac in the Edit menu, ⌘Z, when the keyboard is not in a field of words; on a touch screen in the menu of the thing nearest to what was done ([044](044-undo-for-the-tree.md) D5, D6). The owner's, 2026-11-23, when told these held up dragging: "use suggested choices for the blocked items" | The File menu with a key of its own; a line across the window with "Undo" after each thing done |
| WT-D33 | A page's icon where the engine hands none over | On Apple's systems the app fetches the icon a page names itself: one request, with no cookie and no login, nothing kept of what comes back but the picture ([046](046-a-sites-icon.md) D1). The owner's, 2026-11-23, in the same words | In the page, by a script; or no icons on Apple's systems |
| WT-D34 | The switcher's button on a phone | At the end of the toolbar, after the address field; and the strip stays on a phone ([047](047-the-phones-switcher.md) D2, D3). The owner's, 2026-11-23, in the same words, on what was built as provisional | In the strip, with Find, Zoom and History gone into one button's menu; or no strip on a phone |
| WT-D35 | What pages keep, in fake mode | In memory, on Apple's systems, as the core's store is: each login set a store of its own, written nowhere, so that nothing of one run of a suite is there in the next ([001](001-foundations.md) §7). The owner's, 2026-11-23: "i like the fake mode suggestion", of a suggestion made when a test's kept cookie failed the tests after it | On disk, with every test taking care to keep nothing |

### 11.1 Built on a recommendation, waiting for the owner

Four features of W2 are built on the recommendations of their own documents, the owner not yet having answered (the fourth, moving in the row, without dragging); a fifth, undo for the tree, in the core only. Each choice is one line here; its reasons and the other ways are in the feature's §6. An answer to any of them changes that feature, and nothing else.

**Groups** ([041](041-groups.md) §6, put on 2026-11-22):

1. One level of Groups first; Groups in Groups later.
2. A Group holds Sites only: putting a tab in one keeps it.
3. Shutting a Group hides its Sites and changes none of them: none is put to sleep.
4. Removing a Group leaves its Sites, in no Group.
5. A Group's colours are a Space's, or none.
6. In the strip a Group is a chip before its Sites; a press shuts or opens it; shut, it says how many it holds.
7. The commands: "Move to Group" (the Groups by name, "No Group", "New Group…") for a tab; "Edit Group…" and "Remove Group" for a Group. No command makes an empty Group.

**Favourites** ([042](042-favourites.md) §6, put on 2026-11-22):

1. A Favourite is a Site with a mark, not a bookmark that opens a new tab at each press.
2. A Favourite is in no Group.
3. Favourites are a Space's, not the same in every Space.
4. Until sites have icons, a tile shows the first letter of the Site's name. (On a phone the Space's chip is a letter in a square too: they look alike until there are icons.)
5. At most twelve in a row.
6. The command: "Add to Favourites" and "Remove from Favourites", where "Keep as Site" is.

**The sidebar** ([043](043-the-sidebar.md) §6, put on 2026-11-22):

1. The layout is each window's, and a new window has the one last chosen.
2. A new installation has the strip, not the sidebar.
3. The Mac first, then the iPad and Android's wide windows; a phone has no sidebar.
4. The sidebar on the leading side, at one width; the other side, resizing and collapsing later.
5. The toolbar and the address field at the top of the sidebar.
6. The command: "Tabs at the Side" and "Tabs at the Top"; on the Mac in the View menu, ⌃⌘S.
7. On a touch screen the switch is a button beside Find, Zoom and History; with a keyboard ⌃⌘S on an iPad and Ctrl+Shift+S on Android.

**Undo for the tree** ([044](044-undo-for-the-tree.md) §6, put on 2026-11-22; built, in the core and the shells; 5 and 6 are decided, WT-D32):

1. Two ways back, apart: "Reopen Closed Tab" as it is, and an undo of its own for what is done to arrange a row.
2. The whole arrangement is kept and put back, not the one thing that was done.
3. For the run only: nothing of the arrangement to undo after a quit.
4. The command says what it undoes ("Undo Remove Group").
5. ~~On the Mac in the Edit menu, ⌘Z, when the keyboard is not in a field of words.~~ Decided: WT-D32.
6. ~~On a touch screen in the menu of the thing nearest to what was done.~~ Decided: WT-D32.

**Moving in the row** ([045](045-moving-in-the-row.md) §6, put on 2026-11-22; 1 to 4 built in the core and 6 in the shells; 5, dragging, built on the Mac and not yet on a touch screen):

1. A tab that is moved becomes what its new neighbours are: among Sites a Site, in a Group that Group's, among Favourites a Favourite.
2. That goes both ways: a Site moved among the tabs that are no Sites is a Site no longer. (Which is why undo for the tree should be in the apps before dragging is.)
3. By the keyboard, a step moves a tab within its part of the row and never out of it.
4. A Group is moved whole among the Groups, and stays after the Sites that are in no Group.
5. Dragging in the sidebar and in the strip alike; on a touch screen after a long press.
6. The commands "Move Tab Left" and "Move Tab Right" in the tab's menu and the Mac's Window menu, with no key of their own yet.

**A site's icon** ([046](046-a-sites-icon.md) §6, put on 2026-11-23; built as recommended, on every system; the first is decided):

1. ~~**On Apple's systems the app fetches a page's icon itself** (WebKit hands none over): one request for the picture the page named, with no cookie and no login. It is a request the web engine did not make, and the picture is decoded in the app.~~ Decided: WT-D33.
2. An icon is kept for a host in the login set it came from, and is not shown in another.
3. A Site shows its home's icon, wherever it has wandered.
4. The page's own icon nearest 64 points; PNG, ICO, JPEG and GIF; no SVG yet.
5. Kept on disk: every Site's, and the thousand used most lately of the rest.
6. Drawn before a tab's name; on a tile, the icon alone; a Site keeps its mark.

**The phone's switcher** ([047](047-the-phones-switcher.md) §6, put on 2026-11-23; built as recommended, on the iPhone and on Android):

1. The sidebar's tree in a sheet first; cards when there are pictures of pages.
2. ~~Its button at the end of the toolbar, after the address field: a square with the number of tabs in it.~~ Decided: WT-D34.
3. ~~The strip stays on a phone.~~ Decided: WT-D34.
4. The number is of all the row's tabs, those of shut Groups among them.
5. The sheet covers the page, with the Space's name at its head.

**The command bar** ([048](048-the-command-bar.md) §6, put on 2026-11-23; built as recommended, in the core and in Apple's and Android's shells):

1. The address field is the command bar: one field, and no second one over the page.
2. A command's words are the shell's and its matching the core's: the shell sends the commands with the question.
3. A command is offered among the other rows whenever its words match; no mark is typed first.
4. Only what can be done now is offered.
5. The order: tabs, Spaces, commands, places.
6. Which commands: those that need nothing more than to be chosen.

**Tidying temporary tabs** ([049](049-tidying-temporary-tabs.md) §6, put on 2026-11-23; built as recommended in the core and in the shells of Apple's systems and Android):

1. A Space is made with no tidying, until the first run offers its two styles.
2. A tab's time is counted from when it was last in front.
3. The times: never, 12 hours, a day, a week, 30 days.
4. The time is the Space's.
5. Never the tab in front of a window; nor a tab with no page.
6. The Archive keeps a Space's thousand newest.
7. A tab brought back is at the end of the temporary tabs, in front, and loads its address.
8. Tidying is not undone by ⌘Z: bringing back is its undoing.
9. A Space's time is chosen where the Space is edited, and not where it is made.
10. The Archive is the Library's fourth list.
11. A row of the Archive pressed is a tab again, and the Library closes.
12. A private window's Library has no Archive.
13. On a phone the page that edits a Space does not raise the keyboard when it opens.

**A Space's icon** ([050](050-a-spaces-icon.md) §6, put on 2026-11-23; built as recommended in the core and in the shells of Apple's systems and Android):

1. A Space's icon is an emoji, drawn by the system.
2. The icons are a list the core has, of about two dozen.
3. A Space is made with no icon unless one is chosen.
4. In the chip the icon takes the place of the initial; beside a name it stands before it.
5. The chip is said to a screen reader by the Space's name, not its icon.

**What a sleeping tab keeps** ([051](051-a-tabs-kept-state.md) §6, put on 2026-11-23, the sixth on 2026-11-24; built in the core and both shells; the first of W3):

1. A tab's state is asked for when it leaves the front, and before its web view is destroyed.
2. It is kept in the store, with the session.
3. A state larger than 128 KB is not kept: the half of the budget of 250 KB on disk for a sleeping tab (§7), which its page's picture is to share. (512 KB until 2026-11-24.)
4. A Site sleeps at its home, with no state.
5. The tab in front at a quit wakes at its address.
6. Forgetting history drops the states of the tabs with those logins, and a tab that is open is asked for none until it has another web view.

**What keeps a tab awake** ([052](052-what-keeps-a-tab-awake.md) §6, put on 2026-11-24; built in the core and both shells; nothing is put to sleep by it, and nothing drawn; the second of W3, before any tab is put to sleep by the browser itself):

1. Typed text keeps a tab awake from the first key until the page goes, whatever became of the text.
2. The adapter learns of typing and of sound from a small script of the browser's own in the page, which says yes or no and nothing else.
3. A download keeps awake the tab whose page started it.
4. A tab with a question waiting, or on its way somewhere, is kept awake.
5. The marks are for later: this step tells the shells the reasons and draws nothing.

**A tab sleeps by itself** ([053](053-a-tab-sleeps-by-itself.md) §6, put on 2026-11-24; built; the third of W3):

1. Half an hour out of sight, on every system, with no setting yet.
2. The time is counted in the app's own minutes, not by the clock.
3. A tab with a reason to be awake starts its time again when the reason ends.
4. A private window's tabs do not sleep.
5. A Site sleeps by the time as it does when closed: at its home.

**The limit of live tabs** ([054](054-the-limit-of-live-tabs.md) §6, put on 2026-11-24; built; the fourth of W3):

1. Three live tabs on a phone and six on a tablet, as the plan has it.
2. On a desktop, one live tab for each half gigabyte of memory, and no fewer than eight.
3. The limit is passed when every other tab has a reason to be awake.
4. A private window's tabs are counted, and are never the ones put to sleep.
5. Fake mode has no limit unless a suite gives one.

**When the system is short of memory** ([055](055-the-system-short-of-memory.md) §6, put on 2026-11-24; built on these; the fifth of W3):

1. Short: every tab out of sight with no reason to be awake sleeps at once.
2. The tabs that have just come alive are not spared, as they are by the limit.
3. Very short: a tab that is only on its way sleeps too; a song, a call, a draft, a download and a question stay.
4. A private window's tabs stay.
5. A report is acted on once, and changes nothing after.
6. In fake mode the core is told every few seconds, by a knob of the suite's.
7. On Android 14 and later, where a running app is no longer told, the shell asks the system once a minute while the app is in front, and says short each time the answer is yes.
8. An iPhone's memory warning is short, and very short is left to the system's memory-pressure source: the warning comes with that source's warning too.
9. A shell in fake mode does not listen to its system: a suite's run must not go by how busy its machine is.

**What is awake, and "sleep all others"** ([056](056-what-is-awake.md) §6, put on 2026-11-24; built on these; the sixth of W3):

1. The list is of the whole app: every window, every Space.
2. A private window's tabs are counted, and named only in that window's own list.
3. "Sleep all others" leaves a tab with a reason awake.
4. No figure of memory until an engine gives one: neither engine built here does.
5. The list is one of the Library's parts, the fifth ([057](057-the-library.md)).
6. It is called "Awake", and its button "Sleep All Others".
7. A tab cannot be put to sleep by itself from the list yet.

**The Library** ([057](057-the-library.md) §6, put on 2026-11-24; built on these; the seventh of W3):

1. The Library is the sheet the four lists shared, kept as a sheet.
2. Its switch is on a line of its own, above the shown list's buttons, on every system; one line, moved sideways where the names are more than it holds. (On a narrow window a name can then be past the row's end: a menu would have none out of sight, and all but one out of sight.)
3. Awake is the last of the five.
4. The button keeps its words, "History and Downloads", and its key.

**Marks for what a tab is doing** ([058](058-marks-for-what-a-tab-is-doing.md) §6, put on 2026-11-24; built on these; the eighth of W3):

1. Two marks: a speaker for sound, a recording mark for the camera or the microphone. None for the other reasons.
2. One mark to a tab: the camera or the microphone before sound.
3. The mark is after the name, and is never the thing cut short: a long name gives up the room. (A tab with a short name is wider by the mark.)
4. A Favourite's tile shows no mark, and says the words.
5. The mark is not a button.

**A sleeping tab's picture** ([059](059-a-sleeping-tabs-picture.md) §6, put on 2026-11-24; built on these, on Apple's systems and Android, on the owner's word of that day to use what is suggested; the ninth of W3):

1. A picture is taken as the tab is put to sleep, not before (both engines can picture a web view that is out of sight: tried first).
2. It is kept in the store, in its state's row, and crosses the contract as bytes. A tab with no state has no picture.
3. Only a tab that sleeps has a picture.
4. At most 800 points wide, a JPEG, 96 KB: with a state of at most 128 KB, inside the budget of 250 KB for a sleeping tab.
5. The picture shows what was in sight, at the size it was.
6. Every page that sleeps is pictured, a page of a bank's as any other.
7. The picture is drawn plainly, and is not a thing to press.
8. When the system is very short of memory, no picture is taken; when it is short, one is.

**The budgets as tests** ([060](060-the-budgets-as-tests.md) §6, put on 2026-11-24; its first steps are built on these, on the owner's word of that day to use what is suggested; the tenth of W3):

1. A counted budget (bytes, pages loaded, timers) fails in the core's own suite, every run. A timed one is a measurement with its own command, outside `Tools/test.sh all`, that fails at the budget.
2. "A sleeping tab: ≤ 4 KB of memory" is held for what the core holds; a shell's copy of the tab's row is not counted by a test.
3. Where a measurement shows a budget is not met, the budget is not changed to fit: the code is, or the owner is asked.
4. The core counts its own timers' wake-ups, and a test reads the count.
5. The standard session is made by the test kit, and by the `webtiger` command line for an app to be started on. (As built, for the app: fake mode starts on it, and no command line makes a store; 060 D5 has why.)
6. A timed test's ceiling is the budget itself, on whatever machine it runs on; what it prints says which machine.

And one that the measuring raised (060 §8): a Space whose row was arranged in this run holds 549 KB when it is left with nothing live, against a budget of 100, because a row keeps itself as it was before each of the last fifty things done to arrange it (044).

**A Space that is not shown is put away** ([061](061-a-space-put-away.md) §6, put on 2026-11-25; built on these, in the core, on the owner's word of 2026-11-24 to use what is suggested; the eleventh of W3; that budget is met by it):

1. A Space is put away as soon as no window shows it and nothing of it is alive: the core keeps of it what the session keeps.
2. Its line of things to undo (044) goes with it: after coming back, there is nothing of its arrangement to undo.
3. Only the Spaces of the window that keeps the session: a second window's rows, and a private window's, are kept nowhere else.
4. Nothing is said to a shell.
5. A Space that is away is not tidied until it is shown, and is tidied then at once, before the window is told of its row.

**A row's line of things to undo keeps what changed** ([062](062-a-shorter-line-to-undo.md) §6, put on 2026-11-25; built on these, in the core, on the owner's word of 2026-11-24 to use what is suggested; the twelfth of W3). 060 found that the line of the Space that *is* shown was fifty copies of its row: 28.7 MB for a row of two thousand, as measured; 0.8 MB now:

1. A step keeps what the thing done changed, and not the whole row: the tabs it changed, the order when it changed, the Groups when they changed. Undo is what it was to a person.
2. The order is kept whole, as the tabs' numbers, when it changed.
3. A thing undone moves nothing it did not move (as it is, a tab opened since goes to the row's end at any undo).
4. The line has ceilings of this document's in a test: 1 MB for a row of two thousand moved fifty times, 32 to 48 KB for a row of forty.

**The published run** ([063](063-the-published-run.md) §6, put on 2026-11-25; the script is built on these, for the Mac, and was tried with the test site alone; the last of W3). **The run itself waits for the owner:** it loads other people's sites, on a list the owner chooses.

1. The run is in fake mode: nothing of a person's is read, written or left.
2. The list of sites is given to fake mode, and the core opens each as an address from outside is opened, a stated time apart (contract 1.52): no automation, the same on every system, and no second copy of the app can come of it.
3. The engine's processes are told by this: they began after the app and ended with it.
4. The app's own limit of live tabs and sleep times are in force, and the report says them (as built: an option of fake mode's for the device's own limit, contract 1.52).
5. The script measures this app and no other.
6. The list of sites is a file the run is given; the repository has no list of public sites until the owner has chosen one.

**Guard's request engine** ([064](064-guards-request-engine.md) §6, put on 2026-11-25; the first of W4; built on these, on the owner's word of 2026-11-24 to use what is suggested):

1. The blocker is `adblock` (Brave's), as 000 WT-D10 chose, at one exact version.
2. The core's own registrable domains are handed to the blocker with each request; the blocker's own resolver is left out of the build.
3. One blocker, shared by every thread that asks, swapped at a stroke when rules change.
4. It fails open: whatever goes wrong in deciding, the request is allowed.
5. A request for the top frame's own document is always allowed, until there is a page that says a page was blocked.
6. The corpus's rules are written here. **No public list is checked in until the owner has said which, and under what terms:** they are other people's work under their own licences.
7. Fake mode can be given rules by a suite.
8. The C header says what the fast path keeps to, and no longer that it never allocates.

**What a request is for, on Android** ([065](065-a-requests-kind-on-android.md) §6, put on 2026-11-25; built on these):

1. The adapter tells what the WebView's own headers tell of a request (a frame's page, a picture, a stylesheet; and, as it turned out, a film), and no more.
2. The core guesses the rest from the address's ending (a script, a font, a film), for any engine that cannot say.
3. What cannot be told or guessed is asked about as a kind that cannot be named: a wrong block breaks a page, a missed one is where every request is today.
4. The guess is used only where the engine could not name the kind.

**A person's own rules for Guard** ([066](066-a-persons-own-rules.md) §6, put on 2026-11-25; built on these, in the core alone: where a person writes rules is a shell's design, and is not made):

1. A person's rules are one text, kept whole as they wrote it.
2. They are for everywhere: every Space, every site.
3. They are in force at once, without a reload.
4. The new blocker is made on the core's own thread: a person's rules are few. (The public lists will need a thread of their own.)
5. A limit of 256 KB of text.
6. Private windows are under the same rules.

**Guard's switches** ([067](067-guards-switches.md) §6, put on 2026-11-25; built on these, in the core alone: the mark, its count and the panel are a shell's design, and are not made):

1. One switch at each of the three levels, for Guard as a whole, until there are lists to have kinds of.
2. A site and a Space can say nothing, and are then as the level above; everywhere is on or off.
3. A site's switch is kept for the login set: Spaces that share logins share it.
4. A site's switch set for a tab reloads that tab; a Space's and everywhere's reload nothing.
5. A frame of another site is under the page's switches.
6. A private window is under everywhere's switch, and a site's switch set in it holds for the window's life.
7. A window is told Guard's state for the tab in front in what it is already told of that tab.

**Link cleaning** ([068](068-link-cleaning.md) §6, put on 2026-11-25; built on these, its last step in [074](074-a-pressed-link-cleaned.md)):

1. A short list of the core's own, of the names the big advertising and mailing systems add to links.
2. Only across sites, and from outside the browser: never within one site.
3. Never what a person typed or pasted.
4. Under Guard's switches: where Guard is off, nothing is cleaned.
5. Nothing says that an address was cleaned.
6. A page's own navigation to another site was the last step: it needed each engine's adapter (074, below).
7. Copying a link clean (put on 2026-11-28; built on these, in the core and in every shell's menu): an item of its own, "Copy Clean Link", under "Copy Link", which stays; always offered where "Copy Link" is, whether or not the link has a tail; whatever Guard's switches say, since it is asked for by name; and cleaned by the core, asked when the item is chosen. As built, two things more are the owner's to look at: when the core does not answer, nothing is copied; and on the Mac a link that is none of the web's (one that writes a letter) has WebKit's "Copy Link" alone.

**Whose navigation it is** ([072](072-whose-navigation-it-is.md) §6, put on 2026-11-28; built on these, in the core and on both engines, after the engines were measured):

1. A load the core asks for is the person's own or a page's, and a page's is begun by a script in the document the web view has: for a new tab, the empty one every web view begins with.
2. When that script cannot be run, nothing is loaded and the load is said to have failed: it is not loaded the other way.
3. Not under Guard's switches: it is the web's own rule for such a visit, not a protection to turn off.
4. A link from another app stays the person's own, and arrives signed in, as in other browsers.
5. Only for a link that leads to another site than the page's, by name or by scheme: within a site the tab arrives signed in, as a click does. **It leaves one gap** (072 §8): the core knows the page a link was pressed in and not the frame, so a link in another site's frame that leads to the page's own site is taken for the site's own. The other way, every link opened in a tab as a page's, has no gap, and has a site that marks its session cookie so see its own links arrive signed out in a new tab. Closing the gap properly needs the adapters to say which frame a link is in.
6. No `Referer` goes with it, as before.

As built, one thing more is the owner's to look at: the header of Global Privacy Control (069) does not go with such a load, as it does not go with a clicked link; the page's scripts read the signal all the same.

**The frame a link is in** ([073](073-the-frame-a-link-is-in.md) §6, put on 2026-11-28; built on these, in the core and on both engines):

1. The shell says the origin of the document a link is in, and whether it is a frame's; the core decides.
2. A link whose document is not known is loaded as a page's: a frame that keeps the shell from knowing gains nothing by it.
3. A link in a frame is loaded as a page's, whatever the frame. The engines do not ask alike about a click in a frame, and a shell is not told what a frame is in; this way such a tab never carries more than a click would. It costs a site's own frames their links arriving signed in when opened in a tab.
4. A script of the adapter's, in every frame, says when a touch begins on a link: neither engine tells a link's menu which frame the link is in.
5. The adapter sees for itself when a finger comes down, and counts nothing said before it. On an iPhone that is a recogniser on the web view, which recognises nothing.
6. On a Mac a link in a frame clicked with ⌘ held opens in a tab of its own, as one in the page does.
7. What the script says is the addresses under the finger, and nothing else.

**A pressed link, cleaned** ([074](074-a-pressed-link-cleaned.md) §6, put on 2026-11-28; built on these, in the core and on both engines). It is link cleaning's last step:

1. The core answers on the fast path with the clean address; the adapter sees to it that the page goes there.
2. Only a link a person pressed that takes the whole page to another site: not a script's own navigation, a form, or a redirect.
3. The page goes there by a navigation that is the page's own, so that the visit carries the cookies the click would have.
4. It says where it came from as the click would have, and nothing where the link said nothing was to be said.
5. A link that says it is a download is left as it is.
6. When it cannot be done, the link goes as it was written.
7. Under Guard's switch for the page that has the link.
8. Each engine its own way, as the measuring left it: WebKit where it asks about a navigation (the link's own is refused and the page sent on), the System WebView at the click (the link is given the clean address for that click, and followed as itself).

**HTTPS first** ([075](075-https-first.md) §6, put on 2026-11-28; built on these, in the core and on both engines, for the loads the core begins):

1. First what the core loads (typed with `http://`, from another app, opened in a tab); a page's own navigations after, as a step of their own.
2. It asks before going on in the clear, in the failed page: it does not fall back silently.
3. The choice holds for the host until the app is quit, and is kept nowhere.
4. Certificate trouble on an upgraded load offers the plain address, and not a way past the certificate.
5. No clock of the core's on the secure attempt: the engine's own patience.
6. Hosts of this device and network, and addresses with a port written out, are never upgraded.
7. Not under Guard's switches.
8. The choice is of a host, in the logins it was made in: a private window's goes with the window.
9. A failure at another host than the one tried (the secure address answered, and sent the load on) is shown as it is.
10. A link that is tried securely first is loaded as a page's load: it crosses schemes from its document.
11. Trying again from the failed page is the core's load, the secure address first, with the offer there again.
12. A tab that wakes from the state its engine kept comes back as it was, in the clear if it was.
13. Fake mode has one host of this device that is tried securely first (`https-first.localhost`), and no option for it: Android's tests share one core.

**Guard on WebKit** ([076](076-guard-on-webkit.md) §6, put on 2026-11-28; all of it is built on these):

1. The blocker library's own conversion of its rules into WebKit's form, and no compiler of our own. As built: the library's for a rule's pattern and its sites, a rule at a time, each checked and mended by the core as it comes out, since the conversion as it comes is looser than the blocker (a rule for `t.co` refused `t.com`); a rule's kinds of request are named by the core, in WebKit's own words, of which the library knows fewer than WebKit.
2. The list crosses the contract as a host request; a file by its place on disk when the public lists come. As built: the request that sets rules is answered once the shell has the list in place.
3. The switches by attaching the list to a web view or not, asked of the core for each page: no compile when a switch is turned. As built: asked as a navigation is decided, which WebKit does for every way a page comes; and a window a page opened is given what is attached to it to itself, where WebKit would have it share its opener's.
4. A person's own rules are a second, small list. Its cost, as measured: a person's exception does not let through what the lists refuse, as it does on Android. And compiling turned out quick (a third of a second for the most rules a list may have, of one shape), which is what a second list was to save.
5. A rule WebKit cannot say is left out whole, and counted; one it can say for some of its kinds is kept for those (less is refused, never more).
6. The compiled list is kept by a name made from the rules: compiled once, found at the next start.

**HTTPS first for a page's own navigations** ([077](077-https-first-a-pages-navigations.md) §6, put on 2026-11-29; built on these, in the core and on both engines):

1. The adapter asks the core where the engine asks the shell about a navigation, refuses it, and the core loads the secure address: one rule for every engine, and the core knows what to offer when it fails. WebKit's own setting for this was measured and tells the app nothing where it refuses.
2. A question of its own on the fast path, and not a fourth answer of the one that is asked of every navigation.
3. New navigations only: not a step back or forward, a reload, or a tab that wakes.
4. A form that sends what was typed goes as written: the core cannot send it again.
5. A secure address that sends the load back to the clear, at the same host, is offered in the clear and not followed.
6. Sent on to the clear at another host, that host is tried securely first.
7. The load begun in the navigation's place is a page's load.
8. A page that came securely and then sends the tab back to the clear by itself is offered in the clear; a person who presses a link there to the clear is tried securely.

**The Guard mark and its panel** ([078](078-the-guard-mark-and-its-panel.md) §6, put on 2026-11-29; built on these, in the core and in both shells):

1. The mark is always there for a page of a site, in the address row, quiet when Guard is on.
2. One press for this site first ("Turn Off for This Site"); the Space's and everywhere's switches behind "More".
3. The panel is a sheet, as the app's other pages are, on every system.
4. No count of what was refused: there are no lists to count against, and WebKit says nothing of what it refused.
5. "Off" is drawn the same whichever switch says it; the panel's sentence says which.
6. A site's switch that only repeats the level above is kept.
7. The panel says in plain words what turning Guard off does.
8. The Space's switch and everywhere's are each a choice of one ("On", "Off", "Same as Everywhere"), and not a toggle.
9. On a phone the mark takes its 20 points from the address, in a row that is short already (on an iPhone 17 the address has 109 points where it had 133): the other way is the mark only when Guard is off, on a phone alone.

**A list a person adds** ([081](081-a-list-a-person-adds.md) §6, put on 2026-11-29 and 2026-11-30; all of it is built on them, in the core and in both shells):

1. A person adds lists by address, and WebTiger ships none until the owner has said which: it needs nobody's licence but the person's own choice, and is the machinery the shipped lists need.
2. Secure addresses only.
3. The shell fetches, as nobody; the core asks and keeps.
4. Once a day at most, and "Update now".
5. A list is no longer than 16 MB of text, and there are no more than 20.
6. A list's rules that hide for every site are not in force on Android, and are counted so, until hiding by what a page has is built (to be measured first). *Built since: 082.*
7. Rules only: nothing of a list runs, rewrites or replaces.
8. A list's text is kept in the store.
9. The page says, where a list is added, that its host will see this device ask for it once a day.
10. The fetch of a list says it is WebTiger's, and nothing of the device. (Put when the shells' fetching was built: what each system says by itself names the device's model and its system's build.)
11. A part of WebKit's list is no more than a hundred thousand rules and three megabytes, and every part that refuses anything has every exception. (Put when the list in parts was built.)
12. The page is called "Filter Lists", and is behind "More" in Guard's panel and in the command bar. (This and the three after it were put when the page was built.)
13. A list's on and off is a switch, the system's own: the first in either app. "Remove" takes a list away at once, and asks nothing.
14. Of a list that is off the page says no count.
15. A list's address is shown whole, on as many lines as it takes.

**Split view** ([084](084-split-view.md) §6, put on 2026-11-30; the core, the Mac, the iPad and Android are built on them):

1. A split is tabs of the row shown together, each still a tab (and not one thing in the row with pages inside it, as Arc has it).
2. Two first; the model allows more. *(Since built: three on a wide window, [093](093-three-pages.md); its own choices are below.)*
3. Half and half: no divider that moves. *(Since built otherwise: the line is dragged, [092](092-a-divider-that-moves.md); its own choices are below.)*
4. A link opened in a new tab from a split takes the window, as from any tab.
5. A phone shows no split, and offers none; a narrow window shows the page in use.
6. "Split View" opens an empty tab beside the tab in front.
7. Closing one tab of a split leaves the other in front, whichever was in use. *(Of three, when the page in use is closed, the page drawn after it comes in front, or the one before where it was the last: [093](093-three-pages.md).)*
8. A tab chosen while typing in a split's empty tab is shown in the empty tab's place (and does not come in front alone, ending the split).
9. The page in use has a frame in the accent colour (not a line along its top only, nor the other page dimmed).
10. A press in a page makes it the one in use and does what it does in the page (one press, not two).
11. A tab of a split has a small mark in the row; the tabs are not drawn joined.
12. There is room for a split when each page would be at least 320 points wide.
13. On a Mac the keyboard follows the page in use, when a page has it (and does not stay where it was until a page is pressed in).

**An imported file becomes Spaces** ([085](085-an-imported-file-becomes-spaces.md) §6, put on 2026-11-30; built on them on every shell that is built here):

1. The app reads the portable file, and nothing else (it does not read Arc's folder itself).
2. A read says counts and names; a second request makes the Spaces (and there is no undo: a Space can be deleted since, [088](088-deleting-a-space.md), one at a time and by a person).
3. An imported Space opens on an empty tab (not on its first Favourite, loaded).
4. A Space's colour is the nearest of WebTiger's nine by hue (not given in order, as to any new Space).
5. Imported Groups are shut.
6. A Group inside a Group becomes a Group after it, with its own name.
7. At most five thousand rows a Space.
8. Imported Spaces never share logins with a Space there was.
9. The file's Spaces are made together or not at all.
10. The command is "Import…", in the command bar and the Mac's File menu.
11. The file is chosen with the system's own picker.
12. Counts are lines of a name and a number; what was left out is in words, one line each.
13. After "Import" the page says how many Spaces were added, and the window stays where it was.
14. A making refused for a reason the shell has no words for is said as "The Spaces could not be added.", with the file still on the page (not as its code, and not back at "Choose File…").

**An imported file's archive** ([086](086-an-imported-files-archive.md) §6, put on 2026-12-01; built on them, in the core and on every shell that is built here):

1. An archived tab that names no Space goes to the first of the file's Spaces that is made (it is not left out, and gets no Space of its own).
2. A Space's Archive takes the newest thousand of the file's, as an Archive keeps; the rest are counted as left out.
3. An entry keeps the time the file gives it (not the time of the import).
4. The page says "Archived tabs: N", among the counts.
5. The archive of a Space that is not made is not kept, and the page says how many that is (it is not moved to another Space).

**Link rules** ([087](087-link-rules.md) §6, put on 2026-12-01; built on them: the core, every shell that is built here, and the import of a file's rules):

1. A rule names a Space, and nothing else yet (not an engine, not the Quick window).
2. Rules are for an address that comes from another app (not for links in pages, typed addresses or Sites).
3. The first rule that matches, in the order they were added.
4. "Contains" and "is", neither minding capitals; "is" does not mind the scheme, `www.` or a last `/`.
5. The window shows the rule's Space, with the new tab in front (the tab is not opened unseen).
6. A private window is not moved by a rule.
7. Two hundred rules at most.
8. A rule is added and taken away; not changed in place, and not moved.
9. The command is "Link Rules", in the command bar (no menu's item, and no settings window yet).
10. A rule is said as a sentence ("Addresses that contain “x” open in Work").
11. The Space is chosen from the list of Spaces, the one the window shows first.
12. A private window has no page for rules.
13. A file's rule for the small window, or for "the Space last used", is left out and counted.
14. The import page says one number for the rules not kept, whatever the reason.

**Deleting a Space** ([088](088-deleting-a-space.md) §6, put on 2026-12-01; built on them, on every system that is built here):

1. A Space's own logins go with it, always: what its pages kept on every engine, its history, its list of downloads and what is kept by site. **Narrower than §5.6 above,** which says the deleting is offered: kept logins would be logins no Space has, which nothing lets a person reach.
2. No undo; the person is asked first, on a page that says what goes.
3. The only Space cannot be deleted.
4. Downloaded files stay; the list of them goes with the logins.
5. A window that shows the Space is shown the one before it.
6. An engine's store that would not go is asked for again at the next start, and nothing reaches it meanwhile (the Space is not kept waiting on the engine).
7. A download still coming in logins that go is stopped.
8. A Space's number is never used again.
9. The answer does not wait for the engine's store to be deleted.
10. A store that would not go is asked for once at each start.
11. "Delete Space…" is on the page that edits the Space the window shows (not on each row of the list).
12. The question is the app's usual one, with one sentence of what goes.
13. The question says whether the logins go or stay, and names no other Space.

**Clearing a Space's data** ([089](089-clearing-a-spaces-data.md) §6, put on 2026-12-01; built on them, on every system that is built here):

1. It clears what sites kept (cookies, what they stored, caches), and nothing else: not history, the downloads' list, or what the person chose for a site.
2. Spaces that share the logins are cleared with it, and the question says so.
3. The pages that are open in those logins are loaded again.
4. It is on the page that edits the Space, above "Delete Space…".
5. A shell that could not clear has the request refused (its pages load again all the same).
6. No list to try again from, as deleting has.

**A tab moved to another Space** ([090](090-a-tab-moved-to-another-space.md) §6, put on 2026-12-01; built on them, on every system that is built here):

1. With the same logins the page goes with the tab, alive.
2. With other logins the tab arrives asleep at its address, and loads when it is looked at.
3. Its way back and forward is left behind with other logins.
4. The page that asks which Space says "Other logins: its page loads again there." under each such Space, before the choice.
5. The window stays on the Space it shows.
6. A Site arrives as a Site in no Group, and no Favourite.
7. It lands last in its part of the row, and not in front.
8. No undo in the first cut.
9. It is in a tab's own menu, under "Move to Group", and opens a page that lists the Spaces (a menu of them would show an old list, and has no room for the sentence).

**The Spaces in another order** ([091](091-the-spaces-in-another-order.md) §6, put on 2026-12-01; built on them, on every system that is built here):

1. A Space is moved a place at a time, by two presses, and is not dragged.
2. The presses are on the page that edits the Space the window shows.
3. At an end of the list it stays, and that is no error.
4. The page stays open after a move, and says the Space's place.
5. No undo: the other press undoes it.
6. One order for the app, the same in every window.

**A divider that moves** ([092](092-a-divider-that-moves.md) §6, put on 2026-12-04; built on them, on every system that is built here):

1. The share is the split's, and is kept with the session; a split made anew is half and half.
2. Each page at least a fifth of the width (the core), and at least 320 points where it is drawn (the shell).
3. A double-click on the line puts it back in the middle.
4. The core is asked once, when the line is let go.
5. A screen reader moves the line a twentieth at a time, and hears the two shares: to it the line is a slider.
6. No undo.

**Three pages** ([093](093-three-pages.md) §6, put on 2026-12-04; built on them, on every system that is built here):

1. Three at most.
2. "Split View", asked again, gives a split of two a third page, drawn after the page in use.
3. A split given a third page is shared evenly anew.
4. A page that leaves a split of three leaves the other two sharing the width as they shared it between them.
5. When the page in use leaves, the page drawn after it comes in front; where it was the last, the one before it.
6. A window with room for two pages and not three shows a split of three as a window with no room shows a split: the page in use alone.
7. Each line moves only the two pages either side of it; a double-click on either puts every page back to an even share.
8. A screen reader tells the lines apart by the pages they are between, and hears the two shares either side of each.
9. The Mac's View menu keeps its one item; a third page is asked for from the command bar.

**Keys for split view** ([094](094-keys-for-split-view.md) §6, put on 2026-12-05; Apple's shell and Android's are built on them):

1. ⌘\ (Ctrl+\ on Android) for "Split View" and "Close Split".
2. ⌥⌘← and ⌥⌘→ (Ctrl+Alt+Left and Ctrl+Alt+Right on Android) for the page on the left and on the right.
3. Left and right as the pages are drawn, whichever way the language reads.
4. No going round at the ends.
5. The keys for the pages beside act on a split that is shown.
6. No key for an even share each, a third page, or a line.

**A tab dragged to a side of the window** ([095](095-a-tab-dragged-beside.md) §6, put on 2026-12-05; the core and Apple's shell, on the Mac, are built on them):

1. A band at either side of the place for pages, each a quarter of its width; the half between takes nothing.
2. The tab let go is the one in use.
3. Of a split of two with room for three, the tab let go is its third page at that end.
4. No band for the tab in front, a tab of a split, a split of three, or a window with no room.
5. Undone as a split made: "Undo Split View".
6. Left and right as the pages are drawn.
7. The Mac first; touch screens with their dragging.

**Every window kept** ([096](096-every-window-kept.md) §7, put on 2026-12-05; the core and the Mac are built on them):

1. Every window that is not private is kept, with every Space it has shown.
2. A window closed while another is open closes its tabs; the last window open keeps its tabs, as now.
3. The Mac opens a window for each kept window, and the system no longer puts browser windows back itself. (As built: the system goes on putting back what it keeps, each taking a kept window, and the first window opens a second later a window for each that none took; stopped, the system left the app with no window at all.)
4. Where a window was and how big is not kept.
5. A Space is put away from every kept window's rows.
6. Kept windows come back in the order they were opened.

**A tab moved to another window** ([097](097-a-tab-moved-to-another-window.md) §6, put on 2026-12-05; the core and the Mac are built on them, but for dragging between windows, which another window's row does not hear):

1. Dragging, and "Move Tab to New Window"; no menu of windows.
2. A tab goes to the row of the Space the other window shows.
3. It is the tab in front where it arrives.
4. "Move Tab to New Window" only where the window has another tab.
5. A window left with no tab has an empty one, as 090's row does.
6. No undo.
7. The Mac first.

**Importing from Chrome, Edge and Brave** ([098](098-importing-from-chromium-browsers.md) §6, put on 2026-12-05; built on them):

1. Each profile a Space with its own logins.
2. The bookmarks bar the Space's Sites, its folders Groups.
3. The other and the mobile bookmarks a Group each.
4. Bookmarks only: no passwords, cookies, history or open tabs.
5. One reader for Chrome, Edge and Brave.
6. The command line first, as 002 did; a page in the app later.
7. A profile's bookmarks kept in the browser's account after its own, in each part.
8. Bookmarks the browser keeps encrypted are not read, and said.
9. A profile with no bookmarks is no Space, and counted.

**A file of bookmarks another browser exported** ([099](099-a-file-of-bookmarks.md) §6, put on 2026-12-05; built on them):

1. The file one Space, with logins of its own.
2. The Space named by the file's title.
3. The toolbar's bookmarks the Space's Sites, its folders Groups.
4. Bookmarks in no folder one Group, named by the file's heading, last.
5. The page reads the file; no command.
6. A file known by its first line, and no other.
7. Exported files, not Safari's and Firefox's own.

**Preview** ([100](100-preview.md) §6, put on 2026-12-06; built on them on every system):

1. A Site's and a Favourite's links alone.
2. A link to another site, as 073 tells one.
3. The Preview a tab of the core's own, with no place in the row and kept nowhere.
4. "Open as Tab", ⌘O (Ctrl+O on Android); "Close Preview", Esc.
5. A Preview comes back to its Site when its page goes to the site the link was pressed in.
6. One Preview, over the tab it came from, closed by whatever changes or loads that tab, by sleep, by a quit and by the window's close.
7. A panel over the page on the Mac, the iPad and Android's wide windows; a sheet on a phone.
8. The page behind takes no press while a Preview is shown: a press on it closes the Preview.
9. While a Preview is shown, zoom, Find and the window's bar for what a page asks are the Preview's, as Back, Forward, Reload and Stop are.

**The Quick window** ([101](101-the-quick-window.md) §6, put on 2026-12-06; the core and the Mac's window built on them):

1. On a Mac every link from another app that no rule sends to a Space opens in a Quick window.
2. Its logins are those of the Space the window it was handed to shows.
3. A window of the core's with one tab, in no row, kept nowhere: a quit closes it.
4. ⌘O moves it into its Space: in the window it was handed to, after the tab in front, in front, alive; that window comes forward.
5. What its page opens in a tab or a window of its own opens in a Quick window of its own.
6. Its address shown, not typed in.
7. Each link its own Quick window, in the order they came.
8. A small window, 760 by 600 points on a Mac, placed by the system.
9. No setting yet to open links from other apps in tabs.

**Shortcuts from outside the app** ([103](103-shortcuts-from-outside.md) §6, put on 2026-12-07; Android's are built on them):

1. Four things the system can ask: show a Space, a new tab, a private window, an address.
2. Android: dynamic shortcuts only (static ones close every page), "New Tab", "New Private Window" and the first two Spaces in the person's order.
3. Android: the shortcuts' intents name an alias of the window's activity that other apps cannot start.
4. Apple: the intents in the package, as an App Intents package the apps include, and the App Shortcuts in the apps, as Apple's sample of 2026 has them; all in the apps, if the system does not find them in the package.
5. The window: the one that takes a link from another app (031).
6. A Space that is gone: refused, with words; Android disables a pinned shortcut of it.
7. Android: no drawings for the shortcuts while the app has no icon of its own (003 A10).

**Importing from Firefox** ([102](102-importing-from-firefox.md) §6, put on 2026-12-07; built on them):

1. Each profile a Space with its own logins; the bookmarks toolbar its Sites, its folders Groups; the bookmarks menu, the other bookmarks and the mobile bookmarks a Group each.
2. Firefox's `places.sqlite` and its write-ahead file copied into a folder of the importer's own, and the copy read: nothing of Firefox's folder is written, and what it changed lately is read.
3. The three Groups Firefox does not name are named by whoever runs the importer: the command line, in English.
4. Bookmarks only: no passwords, cookies, history or open tabs; no tags or keywords, and keywords and separators counted.
5. Profiles in the order `profiles.ini` numbers them.
6. The command line first, as 098 did.

**Importing from Safari** ([104](104-importing-from-safari.md) §6, put on 2026-12-07; built on them):

1. One Space with its own logins; the favourites bar its Sites, its folders Groups; the Bookmarks Menu, the Reading List and each other folder at the top a Group each; the bookmarks at the top that are in no folder a Group.
2. The Reading List comes, as a Group.
3. The places Safari keeps no names for, and the Space, are named by whoever runs the importer: the command line, in English.
4. Bookmarks and the Reading List only: no history, passwords, cookies, Tab Groups, open tabs or icons.
5. Where macOS refuses Safari's folder, the command says so, and names Full Disk Access and Safari's own export as the two ways.
6. A reader of Apple's binary property lists, written in the core: no new dependency.

**Printing and PDF** ([105](105-printing-and-pdf.md) §6, put on 2026-12-07; built on them on every system):

1. Save as PDF puts the file in Downloads, as a download, without asking where.
2. A page's own `print()` is honoured: from the page the window shows, from its top frame or a frame of its own site, with nothing else open in the window, and with Chromium's waits between a page's asks.
3. A private window's print job is named "WebTiger", never by the page's title.
4. On Android, a PDF is made through the system's printing only, whose printers include "Save as PDF".
5. An ask from a frame of another site is dropped.
6. A page that is still loading may be printed.
7. A PDF saved from a private window is named by the page's title, as in any other: the person keeps the file or not, and only the system's list of jobs is kept from a private page's title (chosen while building, 2026-12-07).
8. While a Preview is shown over a Site, Print… and Save as PDF are its page's, as zoom and Find are ([100](100-preview.md) D9); the design had a Preview's page printed only once kept as a tab (chosen while building, 2026-12-07).
9. On Android, Print… is in the command bar, and Ctrl+P with a keyboard, as on the iPhone: the window has no menu of commands, and a phone's row of buttons has no room for another. Not chosen: a button of its own in the window's row (chosen while building, 2026-12-08).

**Sharing a page** ([106](106-sharing-a-page.md) §6, put on 2026-12-08; built on them on every system):

1. The address shared is without the parts of its query that follow a click (068's list), under Guard's switches for the page's site; where Guard is off there, it is the page's address to the letter. Not chosen: the address as it is, as Safari and Chrome share it.
2. The page's title goes with the address, as its subject.
3. On a Mac, Share… is one item of the File menu, which shows the system's picker, and is in the command bar. Not chosen: Safari's submenu of the system's ways to share, which would be made again with each title the page says ([034](034-the-macs-menus.md) D5).
4. On a phone, an iPad and Android, Share… is in the command bar; no button of its own.
5. A private window's page may be shared: it is the person's act, and nothing of it is kept.

**Sharing in** ([107](107-sharing-in.md) §6, put on 2026-12-08; built on them on Android):

1. Text another app shares that has an address of the web among other words opens the first such address; the rest of the text is not used. Not chosen: searching for the whole text unless it is nothing but an address, or asking the person.
2. Only a whole address of the web counts, as for a link from another app (031): `example.com` shared alone is searched for, as another app's words are (028). Not chosen: mending a host into an address, as typed text is.
3. The core finds the address and chooses between opening it and searching (`OpenShared`). Not chosen: the shell choosing, and sending one of the two requests there are.
4. On Android, the share sheet names it "WebTiger", with the app's icon, once. Not chosen: a name of its own, or a second entry for a private window.

**The Mac's Services menu** ([108](108-the-macs-services.md) §6, put on 2026-12-08; the Mac's services built on them):

1. Two services: "Open in WebTiger", with sharing in's rule (107), and "Search With WebTiger", with the rule for another app's words (028). Not chosen: one service with sharing in's rule, or "Search With WebTiger" alone.
2. "Open in WebTiger" is offered where the selection has an address in it, and "Search With WebTiger" for any text, as Safari offers its own. Not chosen: both for any text.
3. Both are offered from the start, as Apple's documents ask. Not chosen: registered only, until the person turns them on in the system's settings.
4. An iPhone's and an iPad's share sheet: a share extension of the app's, whose way to the app's window is the owner's to choose. Nothing is designed for it yet.

**The default browser** ([109](109-the-default-browser.md) §6, put on 2026-12-08; built on them in the core, on Android and on a Mac):

1. Asked once, at the first run, after the question of where searches go, where WebTiger is not the default and the system lets it ask (§6.3's fourth choice). Not chosen: at every start until it is the default; never, leaving it to the system's settings.
2. After Not Now, never asked again by the app; the command bar's Make WebTiger the Default Browser stays, for the person to find. Not chosen: asked again after some weeks, or at a later start.
3. The question closed any other way is Not Now: the system's browser is left as it is unless the person presses Make Default. Not chosen: Make Default as the marked default.
4. On Android, the command opens the system's settings for default apps, which always let the person choose; the first run's question asks by the system's own question for the browser role. Not chosen: the role's question from the command too, which Android may refuse without showing anything.
5. Fake mode's stand-in for the system says WebTiger is the default unless a suite says otherwise, and answers yes when asked. Not chosen: not the default unless a suite says, which every suite of a first run would then have to answer.

**What is playing** ([110](110-what-is-playing.md) §6, put on 2026-12-09; built on them on every system):

1. A window's own tabs, in any of its Spaces: one row, for the tab whose sound began last. Not chosen: a row for every tab that plays; the whole app's, in every window.
2. A pause in the page itself takes the row away: only a pause from the window keeps it, until Play, another of the window's tabs beginning to play, the page going on, or the tab sleeping or closing. Not chosen: a row for any player paused after it played, which would keep the pages' own pauses too.
3. The row's name goes to the tab, its Space shown. Not chosen: nothing; a menu.
4. The row is at the sidebar's foot (a Mac, an iPad, Android's wide window); elsewhere the command bar's Pause Playback and Resume Playback only. Not chosen: a button at the strip's end; a row in a phone's switcher.
5. A tab paused from the window may sleep as any tab that plays nothing; asleep, its row goes. Not chosen: kept awake while paused.
6. No muting. Not chosen: turning the page's players off from inside the page, which the page sees.

**Picture in picture** ([111](111-picture-in-picture.md) §6, put on 2026-12-12; its core is built on them, on 2026-12-13, with 1 and 2 made more exact as it was built, and 8 changed as Apple's part was begun, and 9 put as Android's was, and 10 as its window's close was designed; the trials of its §3.1 are made, but the Mac's, which waits for the owner's word):

1. On Apple's systems a video that plays, heard, goes into picture in picture by itself when its tab is shown no more: another tab in front, another Space shown. One that plays without sound, as a page's moving background does, is left in its page. Not chosen: only when asked; a setting.
2. Its tab shown again brings back a video the core put in picture in picture, and so does a person who came straight back, before the system's window had opened. Not chosen: leaving it there until the person closes the system's window.
3. On Android, only a video full screen, when the app is left, as Chrome does, once a page can go full screen there ([112](112-a-page-full-screen.md)). Not chosen: nothing on Android.
4. The person asks from the command bar: Picture in Picture, and Leave Picture in Picture, for the tab in front. Not chosen: a button in 110's row; an item of a Mac's menus.
5. A video the person brought back while its tab is in front is not sent again until the tab is left again. Not chosen: sent again at every leaving.
6. A private window's tab as any other. Not chosen: never in picture in picture.
7. On an iPhone, a film plays in the page where the page asks for that, as Safari plays it, and full screen where it does not. Not chosen: full screen only, as WebKit's default is.
8. The adapter's picture in picture is tested against WebKit with a stand-in of the adapter's for the system's window, in the gate, on the Mac and the iPhone simulator; and with the system's real window by hand on the iPad simulator, outside the gate: the iPhone simulator has none, no test puts the system's window on a Mac's screen, and a stage of the iPad simulator's would grow its data with every gate, with nothing to clear it. Changed on 2026-12-13; it was the iPad simulator, in the gate. Not chosen: that. With it a question: may the iPad simulator's data be erased when it grows large, as the iPhone simulator's is between gates?
9. Where the engine has no picture in picture of its own, as Android's System WebView has none, the person is offered nothing of it and the core asks nothing as a tab is left: the shell says of its engine whether it has (contract 1.97), and Android's app goes into picture in picture itself, with a film full screen (3). Put on 2026-12-14, as Android's part was begun. Not chosen: the commands everywhere, the engine refusing them; judging by the engine's kind.
10. On Android, the person's close of the system's window is their pause: what the tab whose page it showed plays that can be heard is paused, as 110's pause does, and the page stays full screen, out of sight. A film with no sound is the WebView's, which pauses it while its page is out of sight. Put on 2026-12-14, as step 3d was designed. Not chosen: nothing paused, the film heard with the app left; the page leaving full screen too.

**A page full screen** ([112](112-a-page-full-screen.md) §6, put on 2026-12-12; the trials of its §3.1 are made, and it is built on them, in the core and on every system but Windows, before 111):

1. Every page that asks in answer to a gesture may go full screen, as the engines let it, in every window. Not chosen: only in a normal window's tabs.
2. A notice of the site and of how to leave, for three seconds, where the engine draws none (a Mac, Android); on an iPhone and an iPad, WebKit draws its own. Not chosen: none where the engine draws none; until the pointer or a finger moves.
3. A tab that is no longer shown leaves full screen: the core asks its engine. Not chosen: left as the engine leaves it.
4. On Android the system's bars are hidden while a page is full screen. Not chosen: shown.
5. The screen's orientation is as the device is held. Not chosen: turned to the film's, as Chrome turns it.

**Sites in the system's search** ([113](113-sites-in-search.md) §6, put on 2026-12-14; built on them, in the core and on Apple's systems):

1. A Site is named outside the app by a key of the core's, given as it becomes a Site, kept with it across a quit and wherever it goes, and never given twice. Not chosen: its Space and its home (a home changes as a site sends the browser on, WT-D31, and two Sites may share one); its tab's number, which is another at each run.
2. The system's search is given a Site's name, the name of its Space, and its home's host as a word it is found by; not its address, nor its icon. Not chosen: its name only; its whole address.
3. The system is told every Site at once, as the app starts and each time it goes behind. Not chosen: at every change, the core telling the shells when the Sites change; at a quit only.
4. A Site picked is shown in the window whose row holds it, which comes forward; one that is gone is said so, and nothing opens. Not chosen: its home opened as a tab in the window that takes an ask (103).
5. No setting of WebTiger's own: the system's own settings say whether an app's things are found in its search. Not chosen: a setting to keep Sites out.
6. Nothing on Android: its launcher's shortcuts stay 103's four. Not chosen: Sites as dynamic shortcuts, which a launcher's search may find; documents of AppSearch's that the system may show.
7. Fake mode, a profile and the suites tell a stand-in, never the system's search; nothing is put in the system's search by a test, nor by a trial on a Mac. Not chosen: the system's search in the suites, on the simulators.
8. The Shortcuts app offers "Open Site", the action the system's search runs for a Site; no phrase for Siri. Not chosen: a phrase too, "Open ‹a Site› in WebTiger".

**The plugin host** ([114](114-the-plugin-host.md) §6, put on 2026-12-14; the first, the engine, is the owner's; the core is built on the rest, but for the eighth, which is the shells' (step 2, 2026-12-14)):

1. **Chosen by the owner on 2026-12-14, and no longer open:** QuickJS-ng, through the `rquickjs` crate. Not chosen: Boa, written in Rust.
2. A plugin's code runs on a thread of the plugins' own, one for every plugin, started the first time one runs; a plugin's runtime is dropped after 30 seconds without an event. Not chosen: the core's thread; a thread for each plugin.
3. A runtime has 16 MB and 256 KB of stack; an event may run 250 ms at a stretch, make 100 calls, and last 5 seconds in all; the script has 1 second to run first. Not chosen: no limit on the calls; a time limit on the whole event only.
4. The shell reads the folder the person picks, and hands the core its files. Not chosen: the core reads it, by a path.
5. A manifest's key or permission the core does not know is refused. Not chosen: passed over, as browsers' extensions pass it over.
6. No plugin runs for a private window, and none of their commands is offered there. Not chosen: a switch for each plugin.
7. A plugin is granted all it asks for when the person says yes to loading it. Not chosen: some asked for when first used.
8. What a plugin shows is a line at the foot of its window, with its name, for 4 seconds; at most 3 to an event. Not chosen: the system's notifications.
9. **Not a choice of the design, and the owner's to weigh:** whether to send an iPhone's build with plugins to Apple's review as they are. Apple's guidelines (2.5.2, 4.7) do not ask for WebKit's JavaScript, but bar running code that changes what an app does, and put rules on plug-ins an app offers (114 §8).

**What Guard refused** ([083](083-what-guard-refused.md) §6, put on 2026-11-30; measured first; built on every system; the second is chosen, and the rest wait):

1. The count is of requests refused for the page a tab shows, since its own document was asked for; in the panel; asked, and not pushed.
2. **Chosen by the owner on 2026-11-30, and no longer open:** the panel says the count on a Mac and an iPhone too, in Android's words, as the plain number, though WebKit's number is lower than what was refused (it is of what can be heard of: 083 §3.3). Not chosen: "at least N" on WebKit; no count there; no count on either system.
3. The mark carries no number (the plan has it show one).
4. Nothing of what was refused is kept or shown but how many.

**Hidden by what a page has** ([082](082-hidden-by-what-a-page-has.md) §6, put on 2026-11-30; measured first, and built on them, in the core and on Android):

1. On Android a list's rules for every site are given to a document by the classes and ids it has, asked for as it comes to have them.
2. A selector is found by the first class or id outside every bracket; with commas, by one for each part, or by nothing. (Guard's own reading, and not the blocker's library's.)
3. Rules found by nothing are given to every document, no more than two thousand of any one list; the rest are left out, and counted so.
4. A document gathers names as elements arrive, and asks once as each frame is about to be drawn, where there is anything new. (As measured on 2026-11-30: 082 §5.1.)
5. A name is no longer than 256 letters, a question no longer than sixteen thousand, and a document asks about no more than 20,000 names.
6. Nothing of a page's names is kept, logged, or in a message.

**What a rule hides** ([080](080-what-a-rule-hides.md) §6, put on 2026-11-29; built on them, in the core and in both shells):

1. Hiding only, by a plain selector: no rule that reads a page's text or changes it, and no script of a list's, yet.
2. A rule is for pages of a site by the page's own address, and hides in the frames within it too.
3. Under Guard's switches, with everything else Guard does.
4. On Android the page waits for the answer as its document starts, so that what is hidden is never shown first.
5. A selector the core cannot vouch for is left out, and counted among the lines Guard cannot use.
6. An exception with no rule to take from does nothing.
7. No limit beyond the rules' own length, for now.
8. The core reads selectors with the blocker's own reader of CSS, which brings eighteen more crates into the core's lock file (a CSS tokeniser and a selector reader, one browser engine's, and what they are built on).
9. A list for WebKit says, in its rules for every site, at most a hundred thousand sites they are not for (as first built: so many sites named in all its rules that hide; changed in 081); a rule past that is left out, and counted. (Put when the core was built: exceptions are said in every rule they take from, and a pasted text could otherwise make a list of gigabytes at every start.)
10. The page of rules says a line can hide: a second example line (`example.com##.banner hides what .banner names on example.com.`), and "blocked or hid" in its last sentence. (Put when the shells were built: nothing else in the app says such a line is taken.)

**The page of your rules** ([079](079-the-page-of-your-rules.md) §6, put on 2026-11-29; the owner said the same day to build the page as designed, and these were not gone through one by one; built on them, in the core and in both shells):

1. One text in one field, saved whole, and not a row to a rule.
2. Reached from Guard's panel, behind "More", and from the command bar.
3. The page says how many lines are rules in force, and how many it cannot use.
4. That count is of what is in force on this device's engine: on WebKit a rule its form cannot say is counted as not used.
5. Saving reloads nothing, and the page says so.
6. "Cancel" throws away what was not saved without asking.
7. The page is offered in a private window too.
8. Nothing in the field is corrected or completed by the system.

**Global Privacy Control** ([069](069-global-privacy-control.md) §6, put on 2026-11-25; built on these, in the core and on both engines):

1. On, for everybody, from the first run.
2. The header only where a shell can add it (the loads the browser itself begins), and the property to scripts everywhere.
3. The core says whether, for each web view: a switch later is then the core's alone.
4. Not under Guard's switches: the signal blocks nothing and breaks nothing.

**Third-party cookies** ([070](070-third-party-cookies.md) §6, put on 2026-11-28; built on these, on both engines):

1. Blocked always, with no switch yet: WebKit has no public way to stop its own blocking, and the System WebView's setting is a web view's and not a page's. Under Guard's switches is a later step, with a design of its own.
2. No contract: each adapter holds its engine to it. When there is a switch it is the core's, and comes with its own message.
3. The adapter suite tries both kinds of cookie: one that says nothing of where it may go, and one that says it may go anywhere.
4. A page's storage in a frame is looked at, said, and left as each engine has it.
5. Android's adapter sets the WebView's setting though it is the default.

And one that building it raised (070 §5.1, §8), mended since by 071 as far as a script can: **on Android a third party's storage is not kept apart.** A site in a frame of another site's page reads there what it stored as itself: the System WebView does not do what Chrome and WebKit do, and gives an app no setting for it. So on Android a site that is in many pages as a frame cannot follow a person by a cookie, and can by its storage. Recommended: both of the two things that can be done. A script of the adapter's own, in every frame before the page's, that gives a frame of another site no storage of the site's own, as a feature of its own with its limits said (it stops the plain use, and is not a wall); and Guard's lists, which keep the known followers' frames from loading, when there are lists.

**A third party's storage, on Android** ([071](071-a-third-partys-storage-on-android.md) §6, put on 2026-11-28; built on these):

1. Mended with a script of the adapter's, run before a page's in every frame, though that is not a wall: a worker has stores of its own, and a script that looks for a way round a script may find one. It stops the plain use.
2. The core says which frames are kept apart, asked through the fast path as each frame's document starts: by its rule for sites. As built, a frame is let at its storage only where the top frame its document has is the page the adapter knows: an adapter is a moment behind its engine, and a page may say anything.
3. Under Guard's switches: where Guard is off for the page, the WebView is as it is. A page this breaks has that remedy.
4. The page's storage in such a frame is a store that goes with the document; databases, caches, workers that serve pages and the private file system are refused.
5. When the question fails, the frame is kept apart.
6. Only on Android: the other engines keep storage apart themselves, and theirs lasts.
7. Two ways round it were found, and are said and tested as they are, and not closed (071 §8): an empty frame a site makes for itself, in which the WebView runs no script of the adapter's; and a worker, which has the site's databases. Closing what a script can close would leave the rest, and look like a wall.

And one that measuring the Mac app raised (060 §5.2, §8): its start is about 200 ms, but the first start after it was built was 395 ms once and 673 ms once, against the 500 allowed. Whether a cold start (after the Mac is turned on) is within the budget is not known: it cannot be measured here without the owner, since emptying the system's memory of files asks for a password. Recommended: the owner runs `Tools/perf/mac.sh` once after turning the Mac on, and the first line it prints is the number.

Also the owner's to say, from earlier: the words, the keys and the mark for a Site that has wandered ([039](039-sites.md) §7b: "Return to" and the Site's name; ⇧⌘H and Alt+Home; an outline for its mark).


---

## 12. Risks

| Risk | Mitigation |
|---|---|
| "WebKit or Chromium" disappoints off the Mac | Said plainly in §0 and in the app. The adapter keeps each gap closable. WT-D2 is the owner's to accept |
| System web views lack something a daily browser needs | §4.7 is the list. W0 verifies the uncertain rows. Web push is the visible loss on Apple and Android |
| Password managers on the desktop | W0 Q8. The provider interface and TigerPassword in W8. This is the top request in every Arc-like's tracker |
| The Chromium pack falls behind on security | It tracks CEF's stable line in CI. The signed minimum version stops an old pack loading pages |
| CEF in-process costs memory or stability | Loaded only on use. W0 measures. The separate-host design is the fallback |
| Two engines, two sets of bugs | The adapter suite. Capabilities are reported, never assumed. One engine per Site, remembered |
| WebKit blocking is weaker than uBlock Origin | The corpus tracks the difference. Scripts cover what rules cannot. The per-site switch is one click |
| WinUI 3's baseline breaks the Windows budget | W0 Q9 measures before any Windows screen is built |
| App Review: the browser entitlement, downloaded plugins | Requests go in during W0. Plugins are interpreted and permissioned; content scripts run in WebKit. Fallbacks: a JavaScriptCore runtime behind the same interface, or bundled plugins only on iOS |
| A malicious plugin | Permissions in plain words; per-Space switches; no cookie API; a signed block list; the runtime's limits; the W10 review |
| An address-field or prompt flaw | §5.13; spoofing tests from W1; an outside review before 1.0 |
| Arc users expect every Arc feature | §3.3 is the contract. The rest is plugin territory or "after 1.0" |
| Filter-list licences and hosting | Lists are data fetched at run time. A human check in §13 before bundling any |
| Old or vendor-modified Android WebViews | The version is checked at start. Profiles are feature-tested. A plain message asks for an update |
| One maintainer of an open-source browser | System engines carry the patching. A narrow scope per platform. Contributor documents and tests that let others help |
| Agent-written tests that test nothing | Mutation spot-checks and human review of test intent |

---

## 13. Human-side checklist

**Before 22 December 2026**

1. **Copy Arc's data** from any machine that still has it: `~/Library/Application Support/Arc/` on a Mac, and Arc's data folder under `%LOCALAPPDATA%` on Windows. This Mac has no such folder. Arc's own export is a list of links, and account data requests close on 15 December.
2. Keep one copy for fixtures: the importer is written against real data.

**To start W0**

3. ~~Decide WT-D1, D2, D4, D8 and D11.~~ Done: all eighteen decisions accepted on 2026-11-18.
4. Create the public repository with the chosen licence, `SECURITY.md`, a code of conduct and a trademark note.
5. **Apple:** App IDs under `com.tigercodes.webtiger`. Request the default-browser entitlement and the browser passkey entitlement; both are granted by Apple on request and can take time.
6. **Windows PC:** Visual Studio 2026 Build Tools with the C++ and Windows App SDK workloads, the Rust toolchain, and the WebView2 SDK.
7. **Devices:** an Android foldable or its emulator images; an iPhone Duo or time in Device Hub, since the Duo simulator cannot be folded from a test.

**Before the phases that need them**

8. **Signing keys:** an offline root, with separate keys for list bundles, the Chromium pack, plugin packages and the block list; a Sparkle key; the Android upload key.
9. **Hosting** for the static files, and bandwidth for a pack of about 135 MB per architecture (measured in W0: 001 §10, Q1) (W4, W6).
10. **A licence check** on bundling filter lists, and a codec-licensing review before any custom CEF build (W4, after 1.0).
11. **Store records:** App Store Connect, Play Console, Partner Center, F-Droid metadata (W10).
12. **The relay:** whether TigerCodes runs one (W9).

---

## 14. Repository conventions (for the agent)

- One `docs/features/NNN-<feature>.md` per feature, written before the code: user story, UX, data and sync impact, tests, done checklist. This file is `000`.
- **The repository is public.** Its documents stand alone and never point into a private repository.
- Conventional commits: `feat(guard): …`, `fix(tabs): …`, `test(adapter): …`.
- `CLAUDE.md` at the root records commands, module rules and the definition of done once W0 lands.
- Generated files are checked in, and `lint` fails when they are stale.
- No secrets in the repository. No private API in any shell.

---

## 15. Sources checked (2026-11-18)

**Platform constraints**

- Apple, BrowserEngineKit and alternative browser engines: <https://developer.apple.com/documentation/browserenginekit>
- No alternative engine shipped on iOS; the Edge team's Blink prototype: <https://macrumors.com/2026/06/17/webkit-rule-costs-ios-users-browser-performance>, <https://open-web-advocacy.org/blog/28-percent-faster--the-blink-prototype-that-shows-why-apples-ios-browser-engine-ban-must-end/>
- Japan, iOS 26.2: <https://9to5mac.com/2025/12/17/apple-announces-sweeping-app-store-and-iphone-changes-in-japan>
- Kagi ends Orion for Windows and Linux: <https://alternativeto.net/news/2026/10/kagi-ends-development-of-orion-for-linux-and-windows-open-sources-code-to-community/>
- WebKit's Windows port: <https://iangrunert.pages.dev/2025/11/06/webkit-windows-port-update-november-2025.html>, <https://docs.webkit.org/Ports/Introduction.html>
- WPE WebKit for Android: <https://github.com/Igalia/wpe-android>
- CEF: sandbox and packaging <https://chromiumembedded.github.io/cef/sandbox_setup>; codecs <https://support.google.com/webdesigner/answer/10043691>; Mac App Store <https://developer.apple.com/forums/thread/807949>
- WebView2: profiles <https://learn.microsoft.com/microsoft-edge/webview2/concepts/multi-profile-support>; extensions <https://github.com/MicrosoftEdge/WebView2Feedback/blob/main/specs/Extensions.md>; the WinUI 3 overload <https://learn.microsoft.com/windows/windows-app-sdk/api/winrt/microsoft.ui.xaml.controls.webview2.ensurecorewebview2async>
- Android WebView: profiles <https://developer.android.com/reference/androidx/webkit/ProfileStore>; process model <https://chromium.googlesource.com/chromium/src.git/+/main/android_webview/SECURITY.md>
- WebKit: `WKWebExtensionController` <https://developer.apple.com/documentation/webkit/wkwebextensioncontroller>; the 150,000-rule limit <https://developer.apple.com/forums/thread/734111>; web push in WKWebView <https://developer.apple.com/forums/thread/760767>
- Android WebView and web push: <https://pushpad.xyz/blog/can-i-use-the-web-push-api-with-hybrid-mobile-apps>
- WebUSB support by engine: <https://developer.mozilla.org/docs/Web/API/WebUSB_API>
- `adblock-rust`: <https://github.com/brave/adblock-rust>, <https://brave.com/privacy-updates/36-adblock-memory-reduction>
- `rquickjs`: <https://docs.rs/crate/rquickjs/latest>
- Android 17 large-screen rules: <https://developer.android.com/about/versions/17/changes/ff-restrictions-ignored>
- iPhone Duo: <https://developer.apple.com/documentation/technologyoverviews/preparing-your-app-for-iphone-duo>

**Browsers**

- Arc's shutdown: <https://9to5mac.com/2026/10/22/arc-browser-gets-a-sunset-date-and-users-have-two-months-to-move-on/>, <https://cyberinsider.com/arc-browser-to-stop-working-on-december-22-as-team-shifts-to-dia/>
- Arc's usage figures: <https://browsercompany.substack.com/p/letter-to-arc-members-2025>. Boosts: <https://nvd.nist.gov/vuln/detail/CVE-2024-45489>
- Zen: <https://github.com/zen-browser/desktop>, <https://docs.zen-browser.app/user-manual/workspaces>, <https://docs.zen-browser.app/faq>
- Nook: <https://github.com/nook-browser/Nook>. Ora: <https://github.com/the-ora/browser>. Crest: <https://github.com/pauljoda/Crest>
- Brave: its benchmark <https://brave.com/blog/brave-outperforms-other-browsers/>; Origin <https://www.privacyguides.org/news/2026/06/07/brave-launches-paid-minimalist-brave-origin-browser/>
- Vivaldi 8.3: <https://ppc.land/vivaldi-8-3-blocks-ads-and-trackers-at-three-strengths-set-site-by-site/>
- DuckDuckGo's blocker: <https://piunikaweb.com/2026/07/08/duckduckgo-introduces-built-in-ad-blocker/>
- Chrome: vertical tabs <https://techcrunch.com/2026/04/07/chrome-is-finally-getting-vertical-tabs/>; uBlock Origin delisted <https://cyberinsider.com/google-removes-ublock-origin-from-chrome-web-store-in-final-manifest-v2-purge/>
- Safari 27.3: <https://9to5mac.com/2026/11/03/ios-27-3-and-macos-27-3-add-vertical-tabs-adaptive-dark-mode-and-more-to-safari/>
- Firefox and `adblock-rust`: <https://www.privacyguides.org/news/2026/04/24/firefox-quietly-adds-braves-rust-based-adblocker/>
- Helium: <https://github.com/imputnet/helium>. ChatGPT Atlas: <https://www.eweek.com/news/openai-atlas-browser-shutdown-chatgpt/>. Ladybird: <https://ladybird.org/newsletter/2026-10-31/>

**Not verified, and marked for W0:** the size of the CEF pack; whether a CEF pack loads from outside the app bundle; DRM video in WKWebView for a third-party browser; password AutoFill in WKWebView on the Mac; WebSerial and WebHID in WebView2; the lowest Android WebView with profiles; every number in §7.
