// HTTPS first for a page's own navigations (077). WebKit asks the adapter about every
// navigation; the adapter asks the core whether one to an address in the clear is to be tried
// at its secure address first, and where the core says so refuses it and tells the core,
// which loads the secure address in its place (075). The adapter loads nothing, and decides
// nothing.
//
// WebKit has a setting of its own for trying a secure address first. Where it refuses, it
// tells an app nothing to act on (077 §3.1), and it is not used.
import WebKit
import WTContract

extension Page {
    /// Whether a navigation of this web view's main frame is one the core says is to be
    /// tried at its secure address first: the core has then been told, and the navigation
    /// is to be refused.
    ///
    /// Only a navigation that is new and asks for a page is asked about. A step back or
    /// forward (a state restored is one, to WebKit) and a reload are the web view's own
    /// list, at the addresses it holds; and a form that sends what is in it cannot be sent
    /// again by the core, which does not have what was to be sent.
    func heldForItsSecureAddress(_ action: WKNavigationAction, userGesture: Bool) -> Bool {
        guard let engine, let url = action.request.url, Self.isNewAndAsksForAPage(action) else { return false }
        guard engine.isSecureFirst(url, webViewID: id) else { return false }
        var asked = WTSecureFirstRequested()
        asked.url = url.absoluteString
        asked.userGesture = userGesture
        // Said before WebKit says anything of a load that this ends: where a server sent a
        // load on to this address, that load ends as interrupted, and the core has by then
        // asked for the secure address in its place.
        engine.report(id, .secureFirstRequested(asked))
        return true
    }

    private static func isNewAndAsksForAPage(_ action: WKNavigationAction) -> Bool {
        switch action.navigationType {
        case .linkActivated, .formSubmitted, .other: (action.request.httpMethod ?? "GET").uppercased() == "GET"
        case .backForward, .reload, .formResubmitted: false
        @unknown default: false
        }
    }
}
