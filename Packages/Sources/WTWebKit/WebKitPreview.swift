// A link from a Site opens over it (100). Where the shell draws a Preview, the adapter asks the
// core, of each navigation of the whole page that the core has allowed, whether it goes to a
// Preview or back out of one, and says so to the core. The Preview, a tab of the core's own,
// is the core's to open, keep and close; the panel it is shown in is the shell's.
import WebKit
import WTContract

extension Page {
    /// Whether a navigation of the whole page goes to a Preview, or back out of one, as the
    /// core says (100); reported to the core when it does. Such a navigation is then to be
    /// refused: the page stays where it is, nothing of its own was begun, and nothing is said
    /// to have ended. A press on a link is a link the person pressed; anything else (a form, a
    /// script, an address a server sends a load on to) is asked about as no link, which can
    /// only go back out of a Preview.
    func goesToAPreview(_ webView: WKWebView, for action: WKNavigationAction, userGesture: Bool) -> Bool {
        guard let engine, let url = action.request.url else { return false }
        let link = action.navigationType == .linkActivated
        switch engine.preview(for: url, inPage: webView.url, webViewID: id, userGesture: userGesture, link: link) {
        case .none:
            return false
        case .open:
            // With whose document had the link (073), as WebKit said: the site it was pressed
            // in, which a page that comes back to it is held against.
            var asked = WTPreviewRequested()
            asked.url = url.absoluteString
            asked.from = InDocument(action.sourceFrame)?.origin ?? ""
            engine.report(id, .previewRequested(asked))
        case .back:
            var back = WTPreviewCameBack()
            back.url = url.absoluteString
            engine.report(id, .previewCameBack(back))
        }
        return true
    }
}
