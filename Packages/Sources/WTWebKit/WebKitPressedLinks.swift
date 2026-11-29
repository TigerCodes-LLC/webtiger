// A pressed link, cleaned (074). A link somebody presses in a page, which takes the page to
// another site, is followed by WebKit itself: the core does not load it, and what its
// address has to follow the click would go with it. Where WebKit asks whether the
// navigation may go, the adapter asks the core where the link is to lead instead. When the
// core says, the page is sent there as a page sends it, by a link of the adapter's own
// making in the page's document, and the pressed link's own navigation is then refused.
//
// To WebKit, and so to the site, it is the visit the click would have been: the cookies a
// visit from another site may carry, the page behind it, the page asked once whether it may
// be left (a navigation refused here had not yet asked), and of where it came from exactly
// what the click was to say, which WebKit tells with the navigation. The site is never
// asked for the address as the page wrote it. The adapter suite holds WebKit to each.
//
// When the page cannot be sent on, the link goes as it was written: a protection that fails
// must not break the page.
import Foundation
import WebKit

enum PressedLink {
    /// What a navigation was to say of where it came from, as the page's own link is told
    /// to say it again.
    enum Says: String {
        /// Nothing: the link said nothing was to be said, or the page's rule is so.
        case nothing = "no-referrer"
        /// The page's site, and no more of its address.
        case site = "origin"
        /// The page's whole address.
        case address = "unsafe-url"

        /// What a navigation from the page at `page` was to say, by the header it was to
        /// carry: none, the page's site, or anything longer, which is the address.
        init(header: String?, page: URL?) {
            guard let header, !header.isEmpty else {
                self = .nothing
                return
            }
            let site = page.flatMap { URL(string: "/", relativeTo: $0)?.absoluteString }
            self = header == site ? .site : .address
        }
    }

    /// Sends the document's web view to an address by a link made for it, which says of
    /// where it came from what it is told to. The address and the rule are the script's
    /// arguments, and never part of its text. An address the engine does not take for one
    /// of the web's is not followed: the script fails, and says so.
    static let script = """
    var link = document.createElement('a');
    link.referrerPolicy = says;
    link.href = url;
    if (link.protocol !== 'http:' && link.protocol !== 'https:') { throw new Error('no address of the web'); }
    link.click();
    """

    /// Sends a web view's page on to an address, as the page's own navigation. True when
    /// the script ran: the page is on its way. False when it did not, and then nothing was
    /// begun. Only an address of the web is sent so: any other, followed by a script, could
    /// be run as one.
    @MainActor
    static func send(_ webView: WKWebView, on url: URL, saying says: Says) async -> Bool {
        guard let scheme = url.scheme?.lowercased(), scheme == "http" || scheme == "https" else { return false }
        do {
            // In the adapter's own world: nothing of the page's own script is run, or can
            // stand in the way.
            _ = try await webView.callAsyncJavaScript(
                script, arguments: ["url": url.absoluteString, "says": says.rawValue], in: nil, contentWorld: .defaultClient
            )
            return true
        } catch {
            return false
        }
    }
}

extension Page {
    /// Whether a navigation is a link somebody pressed that WebKit is about to follow in
    /// the page itself: the whole page's, from the page's own document, and not a
    /// download. What a script does by itself, a form, a link in a frame and a link that
    /// opens a window are none of them.
    private func isAPressedLink(_ action: WKNavigationAction) -> Bool {
        action.navigationType == .linkActivated && action.sourceFrame.isMainFrame && action.targetFrame?.isMainFrame == true
            && !action.shouldPerformDownload
    }

    /// Sends the page on to where the core says a pressed link is to lead instead (074).
    /// True when it is on its way there, and the link's own navigation is to be refused;
    /// false when the link is to be followed as it is written: the core had nothing to
    /// say of it, or the page could not be sent on.
    func sentOnClean(_ webView: WKWebView, for action: WKNavigationAction) async -> Bool {
        guard isAPressedLink(action), let engine, let link = action.request.url else { return false }
        // What the adapter has just sent the page to is not asked about again.
        guard link != sentOn else { return false }
        guard let clean = engine.cleaned(link, inPage: webView.url, webViewID: id) else { return false }
        let says = PressedLink.Says(header: action.request.value(forHTTPHeaderField: "Referer"), page: webView.url)
        sentOn = clean
        guard await PressedLink.send(webView, on: clean, saying: says) else {
            sentOn = nil
            return false
        }
        return true
    }
}
