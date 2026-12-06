// Where a page's navigations are decided, and a link the person asks for in a new tab (018):
// by ⌘-click, which WebKit reports with the navigation; by the menu an iPhone shows for a long
// press on a link, which is the shell's; and by WebKit's own menu on a Mac, whose item for it
// is given the shell's words (WebKitMenus.swift). The adapter reports the wish; whether a tab
// opens is the core's. A link's menu also copies it, as it is or clean (068): where to, and
// what clean is, are the shell's to say.
public import Foundation
import WebKit
import WTContract

/// A link's menu, and a picture's: the shell's words, where "Copy Link" copies to, and what
/// "Copy Clean Link" does.
public struct LinkMenu {
    /// "Open in New Tab", as this system says it.
    public var openInNewTab: String
    /// "Open Image in New Tab": the Mac's item for a picture, which WebKit names for a window.
    public var openImageInNewTab: String
    /// "Download Linked File" (022), in a menu that is the shell's.
    public var downloadLinkedFile: String
    /// "Copy Link".
    public var copyLink: String
    /// "Search with …", naming the engine the person chose (023): the words of the item
    /// that searches for what is selected. Nil until the shell knows where searches go:
    /// until then no such item is shown.
    public var searchWords: String?
    /// "Copy Clean Link" (068): the words of the item that copies a link without what is
    /// there to follow a click from one site to another. Nil where the shell has no such
    /// item: none is shown.
    public var copyCleanLink: String?
    /// Puts a link's address where it can be pasted from.
    public var copy: @MainActor (URL) -> Void
    /// Copies a link's address clean. What clean is, is not the adapter's to say, nor the
    /// shell's: the shell asks the core, and copies what it answers.
    public var copyClean: @MainActor (URL) -> Void = { _ in }

    public init(
        openInNewTab: String,
        openImageInNewTab: String,
        downloadLinkedFile: String,
        copyLink: String,
        copy: @escaping @MainActor (URL) -> Void
    ) {
        self.openInNewTab = openInNewTab
        self.openImageInNewTab = openImageInNewTab
        self.downloadLinkedFile = downloadLinkedFile
        self.copyLink = copyLink
        self.copy = copy
    }
}

public extension WebKitEngine {
    /// The person asked for a link of a web view's page in a new tab. The core is told:
    /// whether a tab opens is its to say. With whose document has the link (073), as WebKit
    /// said: what the core holds the link against. Nothing is said of a document that is
    /// not known, and the page's is never said in its place.
    func openLink(webViewID: UInt64, url: URL, background: Bool, document: InDocument? = nil) {
        var asked = WTLinkOpenRequested()
        asked.url = url.absoluteString
        asked.background = background
        asked.userGesture = true
        asked.from = document?.origin ?? ""
        asked.framed = document?.framed ?? false
        report(webViewID, .linkOpenRequested(asked))
    }
}

/// What WebKit asks the page's delegate about where the page goes (the rest of the delegate
/// is beside the page, in WebKitEngine.swift).
extension Page {
    func webView(_ webView: WKWebView, decidePolicyFor action: WKNavigationAction) async -> WKNavigationActionPolicy {
        // A navigation with no target frame opens a new window; it is decided as a top-level one.
        let mainFrame = action.targetFrame?.isMainFrame ?? true
        let userGesture = action.navigationType == .linkActivated || action.navigationType == .formSubmitted
        let verdict = engine?.verdict(for: action.request.url, webViewID: id, mainFrame: mainFrame, userGesture: userGesture)
        if verdict == .external {
            // An address for the system, not for a browser: refused here like any other, and
            // reported first, for a frame as for the page. Whether it is handed to the system
            // is the core's to say (007); the adapter opens nothing.
            var asked = WTOutsideLinkRequested()
            asked.url = action.request.url?.absoluteString ?? ""
            asked.userGesture = userGesture
            engine?.report(id, .outsideLinkRequested(asked))
        }
        switch verdict {
        case .allow:
            // A link pressed with ⌘ held is the person asking for it in a new tab (018):
            // behind, or with ⇧ in front. The page stays where it is, and nothing of its
            // own was going anywhere, so nothing is said to have ended. A link in a frame
            // too, wherever it would have taken the frame or the page (073); WebKit says
            // which frame the click came from, and the core is told whose document that is.
            if action.targetFrame != nil, action.navigationType == .linkActivated, action.modifierFlags.contains(.command),
               let link = action.request.url {
                engine?.openLink(
                    webViewID: id, url: link, background: !action.modifierFlags.contains(.shift), document: InDocument(action.sourceFrame)
                )
                return .cancel
            }
            // A link a person pressed in a Site's page, to another site, opens a Preview over
            // the Site; and a Preview's page sent back to the site its link was pressed in
            // comes back to the Site (100). The core says which, and is told; the page stays
            // where it is. Before the link is cleaned: the Preview is loaded clean by the core.
            if mainFrame, action.targetFrame != nil, goesToAPreview(webView, for: action, userGesture: userGesture) {
                return .cancel
            }
            // A link somebody pressed, whose address has what is there to follow the click
            // to another site (074): the page is sent to the address without it, and the
            // link's own navigation is then refused. Nothing of the page's own was begun,
            // so nothing is said to have ended.
            if await sentOnClean(webView, for: action) {
                return .cancel
            }
            // A navigation in the clear that is to be tried at its secure address first
            // (077) is refused, and the core told, which loads the secure address in its
            // place. After the link has been cleaned: the address the page was sent on to
            // in its place is asked about as it comes round.
            if mainFrame, action.targetFrame != nil, heldForItsSecureAddress(action, userGesture: userGesture) {
                return .cancel
            }
            // The page is going somewhere: its web view is put under Guard's rules, or under
            // none, for the page that is to be (076), before anything of it is fetched.
            // WebKit asks here for every way a page comes: a load the shell begins, one a
            // page begins, a reload, each address a server sends a load on to, a window's
            // first page, a tab that wakes, and a step back or forward (the adapter suite
            // holds it to each).
            if mainFrame, action.targetFrame != nil {
                engine?.guardPage(self, at: action.request.url)
            }
            // A link that says "download" is one (013), once the core has allowed its address.
            return action.shouldPerformDownload ? .download : .allow
        case .cancel, .external, nil:
            // A refused navigation with no target frame was for a new window: nothing of this
            // web view's own was going anywhere, and nothing is said about it.
            if mainFrame, action.targetFrame != nil {
                // WebKit reports nothing about a navigation refused here, so the adapter says
                // it ended: otherwise a tab the user sent somewhere would wait for ever.
                var failed = WTNavigationFailed()
                failed.code = "net.cancelled"
                failed.url = action.request.url?.absoluteString ?? ""
                // A refusal that leaves the web view loading nothing is said to be one: a
                // window a page opened then has nothing to show (006). With a load on its
                // way, it is that load's end that will say.
                refusedWhileProvisional = provisional
                failed.refused = !provisional && !webView.isLoading
                engine?.report(id, .navigationFailed(failed))
            }
            return .cancel
        }
    }
}

#if os(iOS)
    /// What a long press on a link shows on an iPhone or an iPad: the shell's menu, when it has
    /// one. No preview: a preview loads a page nobody chose to load. Anything that is not a
    /// link, and every link when the shell has no menu, is left to WebKit.
    extension Page {
        func webView(
            _ webView: WKWebView,
            contextMenuConfigurationFor element: WKContextMenuElementInfo
        ) async -> UIContextMenuConfiguration? {
            guard let engine, let menu = engine.linkMenu, let link = element.linkURL else { return nil }
            let webViewID = id
            // Whose document has the link (073), as far as was said of the touch that the
            // menu is for: read now, while that touch is the last there was.
            let document = engine.touches.document(of: link, in: webView)
            return UIContextMenuConfiguration(identifier: nil, previewProvider: nil) { _ in
                UIMenu(children: Self.items(of: menu, for: link, in: webViewID, engine: engine, document: document))
            }
        }

        /// The items of the shell's menu for a link, in their order, each with its work.
        /// `document` is whose document has the link, where that is known: it goes to the
        /// core with a link that is opened in a tab.
        static func items(
            of menu: LinkMenu, for link: URL, in webViewID: UInt64, engine: WebKitEngine, document: InDocument? = nil
        ) -> [UIAction] {
            var items = [
                UIAction(title: menu.openInNewTab, image: UIImage(systemName: "plus.square.on.square")) { _ in
                    engine.openLink(webViewID: webViewID, url: link, background: true, document: document)
                },
                // What the link leads to, saved (022): a download the person asked for.
                UIAction(title: menu.downloadLinkedFile, image: UIImage(systemName: "arrow.down.circle")) { _ in
                    engine.saveFile(webViewID: webViewID, url: link)
                },
                UIAction(title: menu.copyLink, image: UIImage(systemName: "doc.on.doc")) { _ in
                    menu.copy(link)
                },
            ]
            // Under "Copy Link", where the shell has words for it: the link copied clean (068).
            if let clean = menu.copyCleanLink {
                items.append(UIAction(title: clean, image: UIImage(systemName: "doc.on.clipboard")) { _ in
                    menu.copyClean(link)
                })
            }
            return items
        }
    }

    /// The web view the adapter makes: WebKit's own.
    typealias MenuWebView = WKWebView
#endif
