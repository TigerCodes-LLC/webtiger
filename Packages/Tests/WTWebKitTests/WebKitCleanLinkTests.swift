// The adapter suite's WebKit run, for a link copied clean (068). The adapter's part is the
// menu's item and the link it hands on: what clean is, is the core's to say, and where it is
// copied the shell's. On a Mac the item stands under WebKit's own "Copy Link", for a link of
// the web the adapter's script named; on an iPhone the menu is the shell's, and the item is
// one of its own. No menu is opened here: the Mac's is one the test made, handed to the web
// view as WebKit hands its own, and the iPhone's items are asked for and chosen directly.
import WebKit
import WTContract
import WTCoreClient
@testable import WTWebKit
import XCTest

@MainActor
final class WebKitCleanLinkTests: AdapterTestCase {
    /// What a menu's closures were handed, kept where a closure can put it.
    private final class Handed {
        var copied: [URL] = []
        var cleaned: [URL] = []
    }

    /// The shell's words for a link's menu on this system, without the item that copies clean.
    private func words(_ handed: Handed) -> LinkMenu {
        LinkMenu(
            openInNewTab: "Open in New Tab", openImageInNewTab: "Open Image in New Tab",
            downloadLinkedFile: "Download Linked File", copyLink: "Copy Link"
        ) { handed.copied.append($0) }
    }

    /// The same, with the item that copies clean.
    private func wordsThatCopyClean(_ handed: Handed) -> LinkMenu {
        var words = words(handed)
        words.copyCleanLink = "Copy Clean Link"
        words.copyClean = { handed.cleaned.append($0) }
        return words
    }

    /// The link of the test site's page whose address has what follows a click in it.
    private var followed: URL {
        get throws { try XCTUnwrap(URL(string: site.url("/landed?utm_source=mail&id=7&fbclid=AbC123#part"))) }
    }

    #if os(macOS)
        /// WebKit's menu for a link, as a test makes it: its items by the names WebKit gives
        /// them.
        private func webKitsMenu(copiesLink: Bool = true) -> NSMenu {
            let menu = NSMenu()
            var items = [("Open Link", "WKMenuItemIdentifierOpenLink"), ("Open Link in New Window", MenuWebView.opensLinkInNewWindow)]
            if copiesLink {
                items.append(("Copy Link", MenuWebView.copiesLink))
            }
            items.append(("Share…", "WKMenuItemIdentifierShareMenu"))
            for (title, identifier) in items {
                let item = NSMenuItem(title: title, action: nil, keyEquivalent: "")
                item.identifier = NSUserInterfaceItemIdentifier(identifier)
                menu.addItem(item)
            }
            return menu
        }

        func testUnderWebKitsItemThatCopiesALinkStandsTheShellsThatCopiesItClean() throws {
            let handed = Handed()
            let link = try followed

            // A link of the web under the click, and words for the item: it stands under
            // WebKit's "Copy Link", which stays, and is WebKit's still.
            let whole = webKitsMenu()
            MenuWebView.arrange(whole, pressed: Pressed(picture: nil, link: link), words: wordsThatCopyClean(handed)) { _ in }
            XCTAssertEqual(whole.items.map(\.title), ["Open Link", "Open in New Tab", "Copy Link", "Copy Clean Link", "Share…"])
            guard whole.items.count == 5 else { return }
            XCTAssertEqual(whole.items[3].identifier?.rawValue, MenuWebView.copiesCleanLink)
            XCTAssertNil(whole.items[2].target, "WebKit's item is WebKit's")
            XCTAssertEqual(whole.items[2].identifier?.rawValue, MenuWebView.copiesLink)
            XCTAssertEqual(handed.cleaned, [], "nothing is copied until the item is chosen")

            // Chosen: the shell is handed the link as the page has it. What clean is, is not
            // the adapter's to say; and "Copy Link" was not chosen.
            whole.performActionForItem(at: 3)
            XCTAssertEqual(handed.cleaned, [link])
            XCTAssertEqual(handed.copied, [])
            // No other item is the adapter's.
            for index in [0, 1, 2, 4] {
                XCTAssertNil(whole.items[index].target, "\(whole.items[index].title)")
            }
        }

        func testWhereThereIsNoLinkOfTheWebOrNoWordsForItNoItemCopiesClean() throws {
            let handed = Handed()
            let link = try followed
            let asWebKitMadeIt = ["Open Link", "Open in New Tab", "Copy Link", "Share…"]

            // Nothing was said of the click, or no link of the web was under it (a link that
            // writes a letter is none the adapter's script names): "Copy Link" is all there is.
            for pressed in [nil, Pressed(picture: nil, link: nil), Pressed(picture: link, link: nil, media: link, words: "words")] {
                let menu = webKitsMenu()
                MenuWebView.arrange(menu, pressed: pressed, words: wordsThatCopyClean(handed)) { _ in }
                XCTAssertEqual(menu.items.map(\.title), asWebKitMadeIt, "\(String(describing: pressed))")
            }

            // A shell with no words for the item, and no shell's words at all.
            let unworded = webKitsMenu()
            MenuWebView.arrange(unworded, pressed: Pressed(picture: nil, link: link), words: words(handed)) { _ in }
            XCTAssertEqual(unworded.items.map(\.title), asWebKitMadeIt)
            let webKits = webKitsMenu()
            MenuWebView.arrange(webKits, pressed: Pressed(picture: nil, link: link), words: nil) { _ in }
            XCTAssertEqual(webKits.items.map(\.title), ["Open Link", "Open Link in New Window", "Copy Link", "Share…"])

            // A menu of WebKit's with no item that copies a link has none that copies it clean:
            // the item goes where "Copy Link" is.
            let without = webKitsMenu(copiesLink: false)
            MenuWebView.arrange(without, pressed: Pressed(picture: nil, link: link), words: wordsThatCopyClean(handed)) { _ in }
            XCTAssertEqual(without.items.map(\.title), ["Open Link", "Open in New Tab", "Share…"])
            XCTAssertEqual(handed.cleaned, [])
        }

        /// With a real web view and the mouse's own events: the item is handed the link of
        /// the click that opened the menu, as the page has it.
        func testTheItemIsHandedTheLinkOfTheClickThatOpenedTheMenu() async throws {
            let handed = Handed()
            await create(1)
            await load(1, site.url("/followed-links?menu=own"))
            await wait(1, "the page to load") { self.finished($0) && self.hasTitle("Followed links")($0) }
            engine.linkMenu = wordsThatCopyClean(handed)
            let window = try window(for: 1)
            let webView = try XCTUnwrap(engine.webView(for: 1) as? MenuWebView)
            let event = try XCTUnwrap(NSEvent.mouseEvent(
                with: .rightMouseDown, location: .zero, modifierFlags: [], timestamp: 0, windowNumber: 0, context: nil, eventNumber: 0,
                clickCount: 1, pressure: 1
            ))

            // A right-click on the link, with the mouse; then the menu WebKit would open for
            // it. (The page keeps WebKit's own from opening, and says it had the click.)
            try await rightClick("followed", in: 1, of: window)
            await wait(1, "the page to have had the click") { self.hasTitle("own menu")($0) }
            try? await Task.sleep(for: .milliseconds(200))
            let opened = webKitsMenu()
            webView.willOpenMenu(opened, with: event)
            XCTAssertEqual(opened.items.map(\.title), ["Open Link", "Open in New Tab", "Copy Link", "Copy Clean Link", "Share…"])
            guard opened.items.count == 5 else { return window.close() }
            opened.performActionForItem(at: 3)
            XCTAssertEqual(handed.cleaned, try [followed], "the link, with all it has: the shell asks the core what clean is")

            // A menu that opens with nothing said of its click has no such item: there is no
            // link to hand on.
            let unsaid = webKitsMenu()
            webView.willOpenMenu(unsaid, with: event)
            XCTAssertEqual(unsaid.items.map(\.title), ["Open Link", "Open in New Tab", "Copy Link", "Share…"])
            window.close()
        }
    #else
        /// The links a web view's page was reported as asked for in a new tab, in order.
        private func asked(_ id: UInt64 = 1) -> [WTLinkOpenRequested] {
            reports(id).compactMap {
                if case let .linkOpenRequested(asked) = $0 {
                    asked
                } else {
                    nil
                }
            }
        }

        func testTheShellsMenuForALinkHasTheItemThatCopiesCleanUnderCopyLink() async throws {
            let handed = Handed()
            await create(1)
            let link = try followed

            // A shell with no words for it has the three items there were.
            let before = Page.items(of: words(handed), for: link, in: 1, engine: engine)
            XCTAssertEqual(before.map(\.title), ["Open in New Tab", "Download Linked File", "Copy Link"])

            // With words for it: the item, last, under "Copy Link".
            let items = Page.items(of: wordsThatCopyClean(handed), for: link, in: 1, engine: engine)
            XCTAssertEqual(items.map(\.title), ["Open in New Tab", "Download Linked File", "Copy Link", "Copy Clean Link"])
            guard items.count == 4 else { return }
            XCTAssertEqual(handed.cleaned + handed.copied, [], "nothing is copied until an item is chosen")

            // Chosen: the shell is handed the link as the page has it, and "Copy Link" was
            // not chosen. What clean is, is not the adapter's to say.
            items[3].performWithSender(nil, target: nil)
            XCTAssertEqual(handed.cleaned, [link])
            XCTAssertEqual(handed.copied, [])
            // "Copy Link" copies the link, and is not the item that copies clean.
            items[2].performWithSender(nil, target: nil)
            XCTAssertEqual(handed.copied, [link])
            XCTAssertEqual(handed.cleaned, [link])
            // And the first is still the one that asks for a tab, behind.
            items[0].performWithSender(nil, target: nil)
            XCTAssertEqual(asked().map(\.url), [link.absoluteString])
            XCTAssertEqual(asked().map(\.background), [true])
        }
    #endif
}
