// Whose document a link is in (073). A link the person asks for in a tab of its own is held,
// by the core, against the document that has it: the page's own, or a frame's. WebKit says
// which frame a click came from, with the navigation it asks about; to the menu an iPhone
// shows for a long press it names only the link's address. So there the adapter learns the
// frame from a script of its own, in every frame, which says what a touch began on; whose
// document that script spoke in is WebKit's word, never the script's. A link nothing was
// said of is nobody's: the core loads it as a visit another site sent (072).
import Foundation
import WebKit
import WTContract
#if os(iOS)
    import UIKit.UIGestureRecognizerSubclass
#endif

/// Whose document a link is in, as WebKit said: its origin, as `https://example.com`, and
/// whether it is a frame's and not the page's own.
public struct InDocument: Equatable, Sendable {
    public var origin: String
    public var framed: Bool

    public init(origin: String, framed: Bool) {
        self.origin = origin
        self.framed = framed
    }

    /// The document of a frame, as WebKit names the frame. Nil for a document of no origin
    /// (one a page wrote itself, one shut in a sandbox): it is nobody's.
    @MainActor
    init?(_ frame: WKFrameInfo) {
        let who = frame.securityOrigin
        guard !who.protocol.isEmpty, !who.host.isEmpty else { return nil }
        self.init(origin: Permissions.origin(scheme: who.protocol, host: who.host, port: who.port), framed: !frame.isMainFrame)
    }
}

/// What the adapter knows of the touch that is on a page now: where the link it began on
/// leads, as a document's script said, and whose document WebKit said that was.
struct PressedIn {
    /// What was last said, of the touch that is on the page. Nil when nothing was.
    private var said: (link: String, document: InDocument?)?

    /// A finger came down on the web view, as the adapter saw for itself. What was said
    /// before was of another touch: it counts for nothing from now, whatever it was on.
    mutating func touched() {
        said = nil
    }

    /// A document's script said where the link a touch began on leads (nowhere, when it
    /// began on none). The last to speak stands, whether or not its document has an origin.
    mutating func heard(link: String, document: InDocument?) {
        said = (link, document)
    }

    /// Whose document has the link that was pressed and held: the one that said, since the
    /// finger came down, that the touch began on a link to that very address. Nil when none
    /// did, and when the one that did is of no origin. Not known is never guessed to be the
    /// page's.
    func document(of link: URL) -> InDocument? {
        guard let said, !said.link.isEmpty, said.link == link.absoluteString else { return nil }
        return said.document
    }
}

#if os(iOS)
    /// The adapter's ear for what a touch began on. Its script is in every page and every
    /// frame, in a world of the adapter's own: a page's scripts cannot see it, call what it
    /// calls, keep it from hearing, or change what it reads. It hears a touch begin before
    /// any listener of the page's, takes only an event the engine made, and says where the
    /// link it began on leads, and no more: nothing of the page's words. It speaks of every
    /// touch, with no address for one that began on no link, so that the last thing said is
    /// of the last touch.
    @MainActor
    final class TouchReports: NSObject, WKScriptMessageHandler {
        static let world = WKContentWorld.world(name: "WebTigerTouches")
        static let name = "touched"

        static let script = """
        (function () {
            'use strict';
            var tell = window.webkit.messageHandlers.\(name);
            window.addEventListener('touchstart', function (event) {
                if (!event.isTrusted) { return; }
                var link = '';
                var path = event.composedPath();
                for (var i = 0; i < path.length && !link; i += 1) {
                    var node = path[i];
                    if (!node || node.nodeType !== 1) { continue; }
                    if ((node.localName === 'a' || node.localName === 'area') && typeof node.href === 'string') {
                        link = node.href;
                    }
                }
                tell.postMessage(link);
            }, { capture: true, passive: true });
        }());
        """

        private final class Told {
            var pressed = PressedIn()
        }

        /// What is known of the touch on each web view. A web view that has gone takes its
        /// own away.
        private let told = NSMapTable<WKWebView, Told>.weakToStrongObjects()

        private func known(of webView: WKWebView) -> Told {
            if let known = told.object(forKey: webView) {
                return known
            }
            let known = Told()
            told.setObject(known, forKey: webView)
            return known
        }

        /// Puts the script, and this ear, in what a web view's pages are given. Web views a
        /// page opens are given the same by WebKit.
        func listen(in controller: WKUserContentController) {
            controller.addUserScript(
                WKUserScript(source: Self.script, injectionTime: .atDocumentStart, forMainFrameOnly: false, in: Self.world)
            )
            controller.add(self, contentWorld: Self.world, name: Self.name)
        }

        /// Has the adapter see for itself when a finger comes down on a web view, so that
        /// nothing said of an earlier touch is taken for the one that follows.
        func watch(_ webView: WKWebView) {
            let down = TouchDown { [weak self, weak webView] in
                guard let self, let webView else { return }
                touched(webView)
            }
            webView.addGestureRecognizer(down)
        }

        /// A finger came down on a web view.
        func touched(_ webView: WKWebView) {
            known(of: webView).pressed.touched()
        }

        func userContentController(_: WKUserContentController, didReceive message: WKScriptMessage) {
            guard let webView = message.webView, let link = message.body as? String else { return }
            known(of: webView).pressed.heard(link: link, document: InDocument(message.frameInfo))
        }

        /// Whose document has the link that a web view's menu is asked for, as far as is
        /// known.
        func document(of link: URL, in webView: WKWebView) -> InDocument? {
            told.object(forKey: webView)?.pressed.document(of: link)
        }
    }

    /// Sees a finger come down on a web view, and nothing else. It recognises nothing, says
    /// at once that it has failed to, and keeps no touch from WebKit or from the page.
    final class TouchDown: UIGestureRecognizer {
        private let began: @MainActor () -> Void

        init(began: @escaping @MainActor () -> Void) {
            self.began = began
            super.init(target: nil, action: nil)
            cancelsTouchesInView = false
            delaysTouchesBegan = false
            delaysTouchesEnded = false
        }

        override func touchesBegan(_: Set<UITouch>, with _: UIEvent) {
            began()
            state = .failed
        }
    }
#endif
