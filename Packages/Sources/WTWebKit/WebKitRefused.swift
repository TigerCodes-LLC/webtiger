// What Guard refused for a page, as far as WebKit lets anybody hear of it (083). WebKit holds
// a page against Guard's rules by itself (076), and tells nobody what it refused. What can be
// heard is that an element's load failed: a picture's, a script's, a style sheet's, a film's
// or a sound's, and what a page's link asks for ahead of its use (as measured, 083 §5.1). A
// refused frame, a font, what a page fetches by script, and a picture a script asks for and
// never puts in the page say nothing to anybody.
//
// So the adapter's script, in every page and every frame, hears of loads that failed and says
// what was asked for; and the adapter asks the core whether Guard's rules refuse that. A load
// that failed by itself looks the same, and the core says no of it. What the core says it
// refuses, it counts for the page; and it begins the count again when it is asked about the
// page's own document, which the adapter does as a page commits. The count is of some kinds
// of thing, and is never too high.
import WebKit
import WTCoreClient

/// The adapter's ear for loads that failed. Its script is in a world of the adapter's own: a
/// page's scripts cannot see it, call what it calls, or say anything in its name. It hears
/// only what the engine itself said (a failure a script made up is not one), and says what
/// kind of thing was asked for and its address: nothing of what the page is or holds. It
/// says only of addresses of the web that the element itself names, and of none longer than
/// an address is: what a page carries within itself (`data:`) is refused by no rule, and an
/// element that names nothing asked for nothing.
///
/// What it is told is taken as it comes, for a number and for nothing else: whatever a page's
/// process were to say here could make a count wrong, and can do no more.
@MainActor
final class RefusedReports: NSObject, WKScriptMessageHandler {
    static let world = WKContentWorld.world(name: "WebTigerRefused")
    static let name = "failed"
    /// The longest address that is asked about.
    static let longestAddress = 8192

    static let script = """
    (function () {
        'use strict';
        var tell = window.webkit.messageHandlers.\(name);
        var kinds = { IMG: 'image', SCRIPT: 'script', VIDEO: 'media', AUDIO: 'media', SOURCE: 'media' };
        // What an element's attribute names, where it names anything: an attribute that is
        // empty reads as the page's own address, which nobody asked for.
        function named(on, attribute, address) {
            var said = on.getAttribute(attribute);
            return said !== null && said.trim() !== '' ? address : '';
        }
        document.addEventListener('error', function (event) {
            if (!event.isTrusted) { return; }
            var on = event.target;
            if (!on || on.nodeType !== 1) { return; }
            var kind = kinds[on.tagName];
            if (on.tagName === 'LINK') { kind = /(^|\\s)stylesheet(\\s|$)/i.test(on.rel || '') ? 'style' : 'other'; }
            if (!kind) { return; }
            var asked = on.currentSrc || named(on, 'src', on.src) || named(on, 'href', on.href);
            if (!/^https?:/i.test(asked) || asked.length > \(longestAddress)) { return; }
            tell.postMessage({ kind: kind, url: asked });
        }, true);
    }());
    """

    /// The page each web view is, to be told what its frames say. A web view that has gone
    /// takes its own away.
    private let pages = NSMapTable<WKWebView, Page>.weakToWeakObjects()

    /// Puts the script, and this ear, in what a web view's pages are given. Web views a page
    /// opens are given the same by WebKit.
    func listen(in controller: WKUserContentController) {
        controller.addUserScript(
            WKUserScript(source: Self.script, injectionTime: .atDocumentStart, forMainFrameOnly: false, in: Self.world)
        )
        controller.add(self, contentWorld: Self.world, name: Self.name)
    }

    /// What a page's frames say is told to that page from now.
    func attend(_ page: Page) {
        pages.setObject(page, forKey: page.webView)
    }

    func userContentController(_: WKUserContentController, didReceive message: WKScriptMessage) {
        guard let webView = message.webView, let body = message.body as? [String: Any], let address = body["url"] as? String
        else { return }
        pages.object(forKey: webView)?.wasNotFetched(address, kind: Self.kind(named: body["kind"] as? String))
    }

    /// What a thing was for, by the script's name for it.
    static func kind(named name: String?) -> RequestKind {
        switch name {
        case "image": .image
        case "script": .script
        case "style": .stylesheet
        case "media": .media
        default: .other
        }
    }
}

extension Page {
    /// A thing the page asked for was not fetched: the core is asked whether Guard's rules
    /// refuse it, for the page the web view shows (a frame's are the page's), and counts it
    /// if they do.
    func wasNotFetched(_ address: String, kind: RequestKind) {
        guard let page = webView.url?.absoluteString else { return }
        _ = engine?.guardRefuses(address, inPage: page, webViewID: id, kind: kind)
    }

    /// The page has committed: the core is asked about its own document, which is never
    /// refused, and with which the page's count begins again.
    func beginsItsCount() {
        guard let page = webView.url?.absoluteString else { return }
        _ = engine?.guardRefuses(page, inPage: page, webViewID: id, kind: .document)
    }
}
