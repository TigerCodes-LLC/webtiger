# 072 — Whose navigation it is (W4)

| | |
|---|---|
| **Status** | **Designed; not built.** The engines are to be measured first (§5, step 1): what is said below of what they do today is what is expected, and is marked so until it has been seen. The choices of §6 are recommendations, to be built on by the owner's word of 2026-11-24 (use what is suggested where something waits on a choice, and go on), and stay the owner's to change |
| **Phase** | W4 of [000](000-master-plan.md) §9: privacy. It comes of the owner's word that cookies must not leak across sites, on any system; and it comes before the last step of link cleaning ([068](068-link-cleaning.md) §5, step 4), which needs the same answer |
| **Contract** | Designed: 1.59, `WebViewLoad.as_a_page` (§4) |
| **Builds on** | [018](018-link-in-new-tab.md): a link of a page opened in a tab of its own, which the core loads. [022](022-picture-menu.md): a picture opened the same way. [068](068-link-cleaning.md): which links lead to another site, and its last step. [070](070-third-party-cookies.md): the test site's two names, which are two sites to an engine |
| **Last updated** | 2026-11-28 |

## 1. User story

I am signed in at my bank. The bank has marked the cookie it knows me by so that it goes only with visits that begin at the bank itself (`SameSite=Strict`): a link on somebody else's page must not arrive at the bank as me.

When I click such a link, the engine sees to it: the navigation is the page's, and the cookie stays behind. When I press and hold the link and choose "Open in New Tab", it is WebTiger that loads the address, in a new tab, and it loads it the way it loads what I type. I want the tab I asked for to arrive as what it is: a visit that another site's page sent me on.

## 2. What is in it, and what is not

**In:** a link of a page that WebTiger itself loads, when it leads to another site than the page's, is loaded as a navigation that came from another site. Today that is a link opened in a tab of its own (018: by the link's menu on an iPhone and on Android, and by ⌘-click on Apple's systems) and a picture opened the same way (022). The way it is done is the way the last step of link cleaning will send a tab to a link's clean address.

**Not in, each with why:**

- **A link from another app** (031). It comes from outside the browser, and every browser loads it as the person's own (D4).
- **What a person types, a Site's home, a tab that comes back, a search:** the person's own, as now.
- **A window a page opens by itself** (006), and a link that is clicked: the engine's own navigations, which are the page's already. On a Mac the menu's "Open Link in New Tab" is one of these (018).
- **A link within one site.** Opened in a tab of its own it is loaded as now: a visit that begins at the site itself carries the site's cookies, whoever loads it.
- **A file a menu saves** (022). It is fetched for the person, by the engine or by the system: looked at in §8, and not changed here.

## 3. The rule

**A load is the person's own, or a page's.** The core says which with each load it asks a shell for.

- **The person's own:** as now. The engine is handed the address, as when one is typed.
- **A page's:** the web view is sent there the way a page sends it: by a script, run in the document the web view has. For a tab that has just been made, that is the empty document every web view begins with. To the engine, and so to the site, this is a navigation that another document began: the cookies a site keeps for visits begun at itself stay behind, and the request says that it came from another site.

**When the core says "a page's":** for a link of a page (or a picture) that is opened in a tab of its own and leads to another site than the page's. Which links lead to another site is as 068 has it: by site, and a page of no site leads to another site wherever it leads.

**Whatever Guard's switches say** (D3). This is not one of Guard's protections, which a person turns off for a page that breaks. It is what the web's own rules say such a visit is.

**What a person sees:** nothing new. The tab opens where it opened and shows what it showed, but for a site that withholds something from a visit sent by another site: there the person is, for that one page, not signed in, as they are when the link is clicked.

**Expected of the engines, to be measured** (step 1): that a load begun by script in an empty document is sent without the cookies marked `SameSite=Strict`, with `Sec-Fetch-Site: cross-site`, and with no `Referer`; that it leaves no empty page behind it in the tab's history; and that the adapter hears the same of it as of any load.

## 4. The contract

**Designed: 1.59.**

- **`WebViewLoad.as_a_page`** (a flag): the load is a page's, not the person's own. The shell sends the web view to the address by a script in the document it has, and not by handing the engine the address. A shell that cannot (the script could not be run) loads nothing and says the load failed (D2). A shell that does not know the flag loads as it always did.

Nothing else changes: how the load goes arrives as it does for any load.

## 5. In what order

1. **Measure.** With the test site's two names, and a cookie of each kind kept at one of them: what goes with a link that is clicked; with the browser's own load; with a script's navigation from the empty document of a new web view; and with a script's navigation from the page that has the link (for 068, step 4). For each: the cookies, `Sec-Fetch-Site`, `Referer`, what the tab's history has after, and what the adapter reports. On WebKit (Mac and iPhone simulator) and on the System WebView (emulator). What is found is written here, as it is.
2. **The core** says `as_a_page` for a link opened in a tab that leads to another site.
3. **Each adapter** loads such an address by script.
4. **Link cleaning's last step** (068) is then built on the same: a link pressed in a page that leads to another site with something to take out is stopped, and the page is sent to the clean address as a page sends it.

## 6. Decisions

**All of these are recommendations.** The first column is the recommendation.

| # | Recommendation | Why | Other ways |
|---|---|---|---|
| D1 | By a script in the document the web view has | It needs nothing of a page: no window opened by the page that had the link, no setting that lets pages open windows, and a tab that opens behind as now. One way serves a new tab and, later, the same tab | The page that had the link opens the window (`window.open`): the engine blocks it without a gesture unless pages may open windows by themselves, and the core opens such a window in front. Or left as it is, which is what browsers built on these web views are understood to do |
| D2 | When the script cannot be run, nothing is loaded, and the load is said to have failed | To load it the other way would be to do, now and then, the very thing this is here to stop | Fall back to the browser's own load: never a failed page, and now and then the cookie goes |
| D3 | Not under Guard's switches | It is the web's own rule for such a visit, not a protection that breaks pages and is turned off for them. A person cannot turn off what a click does either | Under the switch, with the rest |
| D4 | A link from another app stays the person's own | It is what browsers do, and what a person expects of a link in a letter: to arrive signed in | A page's: safer against a link sent in a message, and the person is not signed in where they follow such a link |
| D5 | Only when the link leads to another site | Within a site the cookies go whoever begins the visit: a tab opened from a page of the site should arrive signed in, as a click does | Always: simpler, and a site that marks its session cookie this way has its own links arrive signed out |
| D6 | No `Referer` goes with it, as now | The browser's own load has never sent one; the empty document has no address to send. It tells the site less | The page's address, as a click sends it: some sites expect it |

## 7. Tests

To be written with each step. Foreseen:

| Where | What |
|---|---|
| The engines as they are (the adapter suites, real WebKit and the real WebView) | Step 1's measurements, kept as tests: what each kind of load is sent with, so that an engine that changes is noticed |
| The core, through the contract | A link opened in a tab is asked for as a page's when it leads to another site, and as the person's own within the site; what is typed, a link from another app, a tab that comes back and a Site's home are the person's own |
| Each adapter | A load asked for as a page's arrives without the cookie the site keeps for itself, in a tab that has just been made and in one that has a page; the tab's history has no empty page; the load is reported as any load is; a script that cannot be run loads nothing |
| The apps | A link opened in a new tab, from a page of another site, arrives without that cookie; within the site, with it |

## 8. What is not verified

- **Everything of §3 that is said of the engines** is expected, and not yet seen.
- **The choices of §6** are recommendations; the owner has not looked at them.
- **A file a menu saves** (022) is fetched as the browser's own: where the engine fetches it (WebKit), with whatever cookies the engine sends its own loads; where the system fetches it (Android), with the cookies the adapter is given for the address, which do not say how they are marked. A site's `SameSite=Strict` cookie is expected to go with such a fetch. Not measured, and not changed here.
- **A tab that is closed before its first load,** and comes back at the next start, is loaded then as a tab that comes back: the person's own.
- **What other browsers do** is said from what is generally known of them, and was not measured here.

## 9. Done checklist

- [ ] The owner's word on §6.
- [ ] The engines measured, and what is found written here.
- [ ] The core.
- [ ] The adapters.
- [ ] The gate.
