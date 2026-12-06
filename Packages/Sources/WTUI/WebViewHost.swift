// Shows the web view the core named. The view is the engine's; this only gives it a place.
//
// While the page waits for an answer to what it said (016), its process answers nothing: not
// the page's own script, and not an assistive technology that asks what is on it. So for that
// long the page is not offered to assistive technologies at all, as it is not while a sheet
// is over a window: what there is to read and to answer is the bar.
//
// A window that shows two pages side by side (084) has two of these. Each says when a press
// begins in its page, and the page has the press all the same: the window asks the core to
// make that page the one in use. On a Mac the keyboard follows the page in use, when a page
// has it: a key typed after another tab of the split was chosen goes to the page that is
// marked, and not to the one that was. Nor is the keyboard lost with a page that goes: it is
// the page's that comes in its place (another tab chosen), or, where none comes, the page in
// use's (a Preview closed, 100).
import SwiftUI
import WebKit
import WTWebKit

#if os(macOS)
    struct WebViewHost: NSViewRepresentable {
        let engine: WebKitEngine
        let webViewID: UInt64
        /// How many web views the engine has made: when it changes, the web view the core
        /// named is looked for again. It may not have been made when the window was told.
        var made = 0
        /// The page waits for an answer to what it said.
        var pageWaits = false
        /// The page is the one in use (084): where a window shows one page, always.
        var inUse = true
        /// A press began in the page (084).
        var onPress: (() -> Void)?

        func makeNSView(context _: Context) -> WebViewContainer {
            WebViewContainer()
        }

        func updateNSView(_ container: WebViewContainer, context _: Context) {
            container.show(engine.webView(for: webViewID))
            container.pageWaits = pageWaits
            container.onPress = onPress
            container.use(inUse)
        }
    }

    final class WebViewContainer: NSView {
        private(set) weak var shown: WKWebView?
        /// The page waits for an answer to what it said: nothing of it is offered to
        /// assistive technologies meanwhile.
        var pageWaits = false
        /// A press began in the page.
        var onPress: (() -> Void)?
        private var inUse = false
        private var presses: Any?
        /// The page in use of the window this is leaving, from when it is told until it has
        /// gone: the keyboard may be left to it.
        private weak var heir: WebViewContainer?

        isolated deinit {
            if let presses {
                NSEvent.removeMonitor(presses)
            }
        }

        override func accessibilityChildren() -> [Any]? {
            pageWaits ? [] : super.accessibilityChildren()
        }

        func show(_ webView: WKWebView?) {
            guard shown !== webView else { return }
            // The keyboard was in the page that goes: it is in the page that comes, in the same
            // place (another tab chosen; a Preview kept as a tab, 100).
            let keyboard = pageHasTheKeyboard
            // What is taken away is what is still here: a web view another place of the
            // window has been given since is that place's.
            if let shown, shown.superview === self {
                shown.removeFromSuperview()
            }
            shown = webView
            guard let webView else { return }
            webView.frame = bounds
            webView.autoresizingMask = [.width, .height]
            addSubview(webView)
            if keyboard, let window, !(window.firstResponder is NSView) {
                window.makeFirstResponder(webView)
            }
            followTheKeyboard()
        }

        /// Whether the keyboard is in the page this place shows.
        private var pageHasTheKeyboard: Bool {
            guard let shown, shown.superview === self, let has = window?.firstResponder as? NSView else { return false }
            return has.isDescendant(of: shown)
        }

        /// Says whether the page is the one in use. When it comes to be, the keyboard
        /// follows it.
        func use(_ inUse: Bool) {
            let came = inUse && !self.inUse
            self.inUse = inUse
            if came {
                followTheKeyboard()
            }
        }

        /// Gives the page in use the keyboard when another page of the window has it: asked
        /// when the page comes into use, when its web view is put here, and when this comes
        /// into a window, and at no other time. A press in the other page gives that page
        /// the keyboard a moment before the core says it is the one in use, and must keep it.
        private func followTheKeyboard() {
            guard inUse, let shown, let window, let has = window.firstResponder as? NSView else { return }
            var above = has.superview
            while let place = above, !(place is WebViewContainer) {
                above = place.superview
            }
            if let other = above, other !== self {
                window.makeFirstResponder(shown)
            }
        }

        /// Notes the page in use of the window this is leaving, if it is leaving one that stays:
        /// once this has gone, its page may have taken the keyboard with it. A window that is
        /// going has no content by the time it says so, and nothing of it is kept.
        override func viewWillMove(toWindow newWindow: NSWindow?) {
            super.viewWillMove(toWindow: newWindow)
            heir = nil
            guard newWindow !== window, let content = window?.contentView else { return }
            heir = Self.places(in: content).first { $0.inUse && $0.shown?.superview === $0 }
        }

        /// Hears the presses of the window it is in. One that begins in the page is said,
        /// and is the page's to have: nothing is taken from it.
        override func viewDidMoveToWindow() {
            super.viewDidMoveToWindow()
            if let presses {
                NSEvent.removeMonitor(presses)
                self.presses = nil
            }
            if let heir {
                self.heir = nil
                heir.takeTheKeyboardFromNobody()
            }
            guard window != nil else { return }
            presses = NSEvent.addLocalMonitorForEvents(matching: [.leftMouseDown, .rightMouseDown, .otherMouseDown]) { [weak self] event in
                self?.pressed(event)
                return event
            }
            followTheKeyboard()
        }

        /// A place that has gone from the window took the keyboard with it if its page had it (a
        /// Preview closed, 100; a page of a split let go, 084): when no view of the window has
        /// the keyboard, it is the page in use's, this page's. Where some view has it, it is that
        /// view's still.
        private func takeTheKeyboardFromNobody() {
            guard let shown, let window, !(window.firstResponder is NSView) else { return }
            window.makeFirstResponder(shown)
        }

        /// Every place for a page within `view`.
        private static func places(in view: NSView) -> [WebViewContainer] {
            view.subviews.flatMap { inside in
                (inside as? WebViewContainer).map { [$0] } ?? places(in: inside)
            }
        }

        /// Says a press that began in the page: in this window, and on nothing that is drawn
        /// over the page (what is offered under the address field is).
        func pressed(_ event: NSEvent) {
            guard let window, event.window === window, let content = window.contentView else { return }
            let point = content.superview?.convert(event.locationInWindow, from: nil) ?? event.locationInWindow
            if let hit = content.hitTest(point), hit === self || hit.isDescendant(of: self) {
                onPress?()
            }
        }
    }
#else
    struct WebViewHost: UIViewRepresentable {
        let engine: WebKitEngine
        let webViewID: UInt64
        /// How many web views the engine has made: when it changes, the web view the core
        /// named is looked for again. It may not have been made when the window was told.
        var made = 0
        /// The page waits for an answer to what it said.
        var pageWaits = false
        /// The page is the one in use (084). Nothing follows it on a touch screen: a touch
        /// in a page gives that page the keyboard by itself.
        var inUse = true
        /// A press began in the page (084).
        var onPress: (() -> Void)?

        func makeUIView(context _: Context) -> WebViewContainer {
            WebViewContainer()
        }

        func updateUIView(_ container: WebViewContainer, context _: Context) {
            container.show(engine.webView(for: webViewID))
            container.accessibilityElementsHidden = pageWaits
            container.onPress = onPress
        }
    }

    final class WebViewContainer: UIView, UIGestureRecognizerDelegate {
        private(set) weak var shown: WKWebView?
        /// A tap was made in the page.
        var onPress: (() -> Void)?

        override init(frame: CGRect) {
            super.init(frame: frame)
            // Hears a tap in the page and takes nothing from it: the page's own gestures
            // have every touch as they had, and the tap is the page's too.
            let taps = UITapGestureRecognizer(target: self, action: #selector(tapped))
            taps.cancelsTouchesInView = false
            taps.delaysTouchesBegan = false
            taps.delaysTouchesEnded = false
            taps.delegate = self
            addGestureRecognizer(taps)
        }

        @available(*, unavailable)
        required init?(coder _: NSCoder) {
            nil
        }

        @objc private func tapped() {
            onPress?()
        }

        func gestureRecognizer(_: UIGestureRecognizer, shouldRecognizeSimultaneouslyWith _: UIGestureRecognizer) -> Bool {
            true
        }

        func show(_ webView: WKWebView?) {
            guard shown !== webView else { return }
            // What is taken away is what is still here: a web view another place of the
            // window has been given since is that place's.
            if let shown, shown.superview === self {
                shown.removeFromSuperview()
            }
            shown = webView
            guard let webView else { return }
            webView.frame = bounds
            webView.autoresizingMask = [.flexibleWidth, .flexibleHeight]
            addSubview(webView)
        }
    }
#endif
