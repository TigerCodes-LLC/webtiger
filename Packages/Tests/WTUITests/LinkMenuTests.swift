// A link's menu (018), the shell's part on Apple's systems: the words a session gives its
// engine, and where "Copy Link" copies to. And "Copy Clean Link" (068): the session asks the
// core what the link is without what follows a click, and copies what it answers.
#if os(macOS)
    import AppKit
#else
    import UIKit
#endif
import WTContract
import WTCoreClient
@testable import WTUI
import WTWebKit
import XCTest

@MainActor
final class LinkMenuTests: XCTestCase {
    /// What was copied, kept where a clipboard's closure can put it.
    private final class Copied: @unchecked Sendable {
        private let lock = NSLock()
        private var links: [URL] = []

        func add(_ link: URL) {
            lock.withLock { links.append(link) }
        }

        var all: [URL] {
            lock.withLock { links }
        }
    }

    /// A link with what follows a click in it, and the same link without.
    private let followed = "https://example.com/next?utm_source=mail&page=2&fbclid=AbC123#part"
    private let clean = "https://example.com/next?page=2#part"

    /// The links a core was asked for clean, as they were asked.
    private func askedClean(_ core: ScriptedCore) -> [String] {
        core.requests.compactMap {
            if case let .cleanLink(asked) = $0 {
                asked.url
            } else {
                nil
            }
        }
    }

    /// Waits, for a few seconds at most, until something is so.
    private func until(_ what: String, _ isSo: () -> Bool) async {
        for _ in 0 ..< 500 where !isSo() {
            try? await Task.sleep(for: .milliseconds(10))
        }
        XCTAssertTrue(isSo(), what)
    }

    /// What is in the app's own clipboard.
    private func inTheAppsOwnClipboard() -> String? {
        #if os(macOS)
            NSPasteboard(name: NSPasteboard.Name(LinkClipboard.ownName)).string(forType: .string)
        #else
            UIPasteboard(name: UIPasteboard.Name(LinkClipboard.ownName), create: false)?.url?.absoluteString
        #endif
    }

    func testASessionGivesItsEngineTheMenusWordsAndWhereToCopy() throws {
        let copied = Copied()
        let engine = WebKitEngine()
        XCTAssertNil(engine.linkMenu, "an engine by itself shows WebKit's own menu")

        let session = BrowserSession(core: ScriptedCore { _ in .ack(WTAck()) }, engine: engine, clipboard: LinkClipboard { copied.add($0) })

        let menu = try XCTUnwrap(session.engine.linkMenu)
        #if os(macOS)
            // Beside WebKit's own items, which name the link each time.
            XCTAssertEqual(menu.openInNewTab, "Open Link in New Tab")
        #else
            XCTAssertEqual(menu.openInNewTab, "Open in New Tab")
        #endif
        XCTAssertEqual(menu.copyLink, "Copy Link")
        XCTAssertEqual(menu.copyCleanLink, "Copy Clean Link")
        // A picture's item on a Mac, and what a link's menu saves (022).
        XCTAssertEqual(menu.openImageInNewTab, "Open Image in New Tab")
        XCTAssertEqual(menu.downloadLinkedFile, "Download Linked File")
        let link = try XCTUnwrap(URL(string: "https://example.com/next?page=2"))
        menu.copy(link)
        XCTAssertEqual(copied.all, [link])
    }

    func testCopyCleanLinkAsksTheCoreAndCopiesWhatItAnswers() async throws {
        let copied = Copied()
        let answers = clean
        let core = ScriptedCore { request in
            guard case let .cleanLink(asked) = request else { return .ack(WTAck()) }
            var cleaned = WTCleanedLink()
            // The core's word, whatever it is: no rule of the shell's is in what is copied.
            cleaned.url = asked.url.contains("utm_source") ? answers : asked.url + "&said=the-core"
            return .cleanedLink(cleaned)
        }
        let session = BrowserSession(core: core, engine: WebKitEngine(), clipboard: LinkClipboard { copied.add($0) })
        let menu = try XCTUnwrap(session.engine.linkMenu)
        let link = try XCTUnwrap(URL(string: followed))

        menu.copyClean(link)
        // The core has been asked by the time the item's work returns: about the link as the
        // page has it.
        XCTAssertEqual(askedClean(core), [followed])
        await until("the core's answer to be copied") { !copied.all.isEmpty }
        XCTAssertEqual(copied.all.map(\.absoluteString), [clean])

        // "Copy Link" is the link, with all it has, and asks the core nothing.
        menu.copy(link)
        XCTAssertEqual(copied.all.map(\.absoluteString), [clean, followed])
        XCTAssertEqual(askedClean(core), [followed])

        // And what is copied clean is the core's answer, not the link's own address.
        let plain = try XCTUnwrap(URL(string: "https://example.com/next?page=2"))
        menu.copyClean(plain)
        await until("the core's answer to be copied") { copied.all.count == 3 }
        XCTAssertEqual(copied.all.last?.absoluteString, "https://example.com/next?page=2&said=the-core")
    }

    func testWhenTheCoreDoesNotSayWhatALinkIsCleanNothingIsCopied() async throws {
        let copied = Copied()
        let link = try XCTUnwrap(URL(string: followed))
        // A core that refuses; one that answers something else; and one whose answer is no
        // address. An item called "Copy Clean Link" does not copy the link as it is.
        let scripts: [ScriptedCore.Script] = [
            { _ in throw CoreError.refused(code: "request.unsupported", field: "") },
            { _ in .ack(WTAck()) },
            { _ in .cleanedLink(WTCleanedLink()) },
        ]
        for script in scripts {
            let core = ScriptedCore(script: script)
            let session = BrowserSession(core: core, engine: WebKitEngine(), clipboard: LinkClipboard { copied.add($0) })
            try XCTUnwrap(session.engine.linkMenu).copyClean(link)
            XCTAssertEqual(askedClean(core), [followed])
            try? await Task.sleep(for: .milliseconds(150))
            XCTAssertEqual(copied.all, [])
        }

        // A core that has stopped.
        let stopped = ScriptedCore { _ in .cleanedLink(WTCleanedLink()) }
        let session = BrowserSession(core: stopped, engine: WebKitEngine(), clipboard: LinkClipboard { copied.add($0) })
        stopped.stop()
        try XCTUnwrap(session.engine.linkMenu).copyClean(link)
        try? await Task.sleep(for: .milliseconds(150))
        XCTAssertEqual(copied.all, [])
    }

    #if WEBTIGER_CORE
        /// With the real core, as the app starts it in fake mode: the link's address without
        /// what follows a click is in the app's own clipboard, and the system's is untouched.
        func testWithTheRealCoreALinkIsCopiedCleanToTheAppsOwnClipboard() async throws {
            let session = try BrowserSession.live(environment: ["WEBTIGER_FAKE": "1"])
            defer { session.core.stop() }
            let menu = try XCTUnwrap(session.engine.linkMenu)
            XCTAssertEqual(menu.copyCleanLink, "Copy Clean Link")
            #if os(macOS)
                let before = NSPasteboard.general.changeCount
            #else
                let before = UIPasteboard.general.changeCount
            #endif

            try menu.copyClean(XCTUnwrap(URL(string: followed)))
            await until("the clean link to be in the app's own clipboard") { self.inTheAppsOwnClipboard() == self.clean }

            // A link with nothing to take out is copied as it is; and so is one that is none
            // of the web's.
            for asIs in ["https://example.com/next?page=2&colour=sea%20green#part", "mailto:ada@example.com?subject=utm_source"] {
                try menu.copyClean(XCTUnwrap(URL(string: asIs)))
                await until("\(asIs) to be in the app's own clipboard") { self.inTheAppsOwnClipboard() == asIs }
            }
            #if os(macOS)
                XCTAssertEqual(NSPasteboard.general.changeCount, before, "what somebody had copied is still theirs")
            #else
                XCTAssertEqual(UIPasteboard.general.changeCount, before, "what somebody had copied is still theirs")
            #endif
        }
    #endif

    func testTheAppsOwnClipboardIsNotTheSystems() throws {
        let link = try XCTUnwrap(URL(string: "https://example.com/next?page=2"))
        #if os(macOS)
            // How often the system's clipboard has changed: looked at, never read.
            let before = NSPasteboard.general.changeCount

            LinkClipboard.ownOfTheApp.copy(link)

            XCTAssertEqual(NSPasteboard.general.changeCount, before, "what somebody had copied is still theirs")
            XCTAssertEqual(NSPasteboard(name: NSPasteboard.Name(LinkClipboard.ownName)).string(forType: .string), link.absoluteString)
        #else
            let before = UIPasteboard.general.changeCount

            LinkClipboard.ownOfTheApp.copy(link)

            XCTAssertEqual(UIPasteboard.general.changeCount, before, "what somebody had copied is still theirs")
            XCTAssertEqual(UIPasteboard(name: UIPasteboard.Name(LinkClipboard.ownName), create: false)?.url, link)
        #endif
    }
}
