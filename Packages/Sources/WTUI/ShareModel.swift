// Sharing a page with another app (106), the window's part: Share… in the Mac's File menu and in
// the command bar. What would be shared is the core's word (`WindowSnapshot.share`): the page the
// window shows (a Preview's over a Site, a split's page in use, a Quick window's one page), its
// address without what follows a click where Guard is on for its site, and its title. How it is
// shared is the session's: the system's own way, or in fake mode the app's own clipboard.
import Foundation
import WTContract

extension BrowserModel {
    /// Share… has something to share: the core says what the page the window shows would be
    /// shared as.
    var canShare: Bool {
        share != nil
    }

    /// Shares the page the window shows as the core said it, over its page. Nothing is asked of
    /// the core, and nothing comes back to it: which app took the page, or that the person
    /// thought better of it, is the person's (106 §3.1).
    func shareThePage() {
        guard let share, let url = URL(string: share.url) else { return }
        session.sharing.share(url, share.title, session.engine.webView(for: pageShown.webViewID))
    }
}
