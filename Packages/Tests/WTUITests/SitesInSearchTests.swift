// Sites in the system's search (113), against a scripted core: each Site as the system's search
// keeps it, by the core's key, named by its name or its home's host, with its Space's name as the
// app shows it; the session telling a stand-in every Site as it starts and as the app goes
// behind, and nothing where the core did not answer; the intent that opens a Site asking for it,
// and its window coming forward; an ask for a Site waiting for the kept windows; fake mode's word
// for one. That the system's search keeps them, and runs the intent for one picked, is seen by
// hand on the iPhone simulator (§7): no test tells the system's search anything.
import AppIntents
import Foundation
import Synchronization
import WTContract
import WTCoreClient
@testable import WTUI
import WTWebKit
import XCTest

@MainActor
final class SitesInSearchTests: XCTestCase {
    /// What the scripted core lists of the Sites, and whether it answers: a test changes them as
    /// it goes.
    private final class Listed: Sendable {
        let sites: Mutex<[WTSiteEntry]>
        let refusing = Mutex(false)

        init(_ sites: [WTSiteEntry]) {
            self.sites = Mutex(sites)
        }
    }

    /// A Site as the core lists one.
    private static func site(_ key: UInt64, _ name: String, _ home: String, in space: UInt64) -> WTSiteEntry {
        var entry = WTSiteEntry()
        entry.siteKey = key
        entry.name = name
        entry.home = home
        entry.spaceID = space
        return entry
    }

    /// A session over a core that numbers the windows it opens from 1, saying that `waiting` kept
    /// windows wait as each opens, one fewer each time; lists two Spaces, the first with no name,
    /// and the Sites `listed` holds, or refuses to while it says so; shows Site 9 in window 2 and
    /// refuses Site 8 as gone; and says Ack to the rest. Its asks give up soon.
    private func session(_ listed: Listed, waiting: UInt32 = 0) -> (BrowserSession, ScriptedCore) {
        let numbers = Mutex<UInt64>(0)
        let core = ScriptedCore { request in
            switch request {
            case .openWindow:
                var opened = WTWindowOpened()
                opened.windowID = numbers.withLock { number in
                    number += 1
                    return number
                }
                opened.tabID = 100 + opened.windowID
                opened.keptWaiting = waiting > UInt32(opened.windowID - 1) ? waiting - UInt32(opened.windowID - 1) : 0
                return .windowOpened(opened)
            case let .subscribe(subscribe):
                var subscribed = WTSubscribed()
                subscribed.subscriptionID = 200 + subscribe.window.windowID
                return .subscribed(subscribed)
            case .querySpaces:
                var home = WTSpaceSummary()
                home.spaceID = 1
                var work = WTSpaceSummary()
                work.spaceID = 4
                work.name = "Work"
                var page = WTSpacesPage()
                page.spaces = [home, work]
                return .spacesPage(page)
            case .querySites:
                if listed.refusing.withLock({ $0 }) {
                    throw CoreError.refused(code: "store.closed", field: "")
                }
                var page = WTSitesPage()
                page.sites = listed.sites.withLock { $0 }
                return .sitesPage(page)
            case let .openSite(open) where open.siteKey == 8:
                throw CoreError.refused(code: "site.unknown", field: "site_key")
            case .openSite:
                var opened = WTSiteOpened()
                opened.windowID = 2
                return .siteOpened(opened)
            default:
                return .ack(WTAck())
            }
        }
        let session = BrowserSession(core: core, engine: WebKitEngine())
        session.outside.moment = .milliseconds(300)
        session.outside.patience = .seconds(2)
        return (session, core)
    }

    private static let twoSites = [
        site(3, "Inbox", "https://mail.example.com/inbox", in: 1),
        site(9, "", "https://board.example.com/", in: 4),
    ]

    /// Runs an intent as the system runs it, off the main actor, and says the words it threw:
    /// nothing where it threw none.
    private nonisolated static func run(_ intent: some AppIntent) async -> String? {
        do {
            _ = try await intent.perform()
            return nil
        } catch let refusal as IntentRefusal {
            return refusal.words
        } catch {
            return "\(error)"
        }
    }

    /// The index the session tells.
    private func told(_ session: BrowserSession) throws -> StandInSiteIndex {
        try XCTUnwrap(session.siteIndex as? StandInSiteIndex)
    }

    /// Waits, two seconds at most, until the stand-in has been told so many times.
    private func until(_ index: StandInSiteIndex, toldTimes times: Int) async {
        for _ in 0 ..< 40 where index.times < times {
            try? await Task.sleep(for: .milliseconds(50))
        }
    }

    func testEachSiteIsKeptByItsKeyNamedByItsNameOrItsHomesHostWithItsSpacesNameAndItsHomesHost() async {
        let (session, _) = session(Listed(Self.twoSites))

        let sites = await session.sitesToChoose()

        XCTAssertEqual(sites, [
            SiteEntity(id: 3, name: "Inbox", space: Words.spaceHome.string(), host: "mail.example.com"),
            SiteEntity(id: 9, name: "board.example.com", space: "Work", host: "board.example.com"),
        ])
        XCTAssertEqual(sites[0].attributeSet.keywords, ["mail.example.com"])
        // A core that does not answer offers none.
        let refusing = Listed(Self.twoSites)
        refusing.refusing.withLock { $0 = true }
        let (silent, _) = self.session(refusing)
        let none = await silent.sitesToChoose()
        XCTAssertEqual(none, [])
    }

    func testTheSessionTellsEverySiteAsItStartsAndAsTheAppGoesBehindAndNothingWhereTheCoreDidNotAnswer() async throws {
        let listed = Listed(Self.twoSites)
        let (session, _) = session(listed)
        let index = try told(session)
        let centre = NotificationCenter()

        session.tellTheSystemsSearchFromNowOn(centre: centre)
        await until(index, toldTimes: 1)
        XCTAssertEqual(index.times, 1, "told as it starts")
        XCTAssertEqual(index.told.map(\.id), [3, 9])

        // A Site let go, and the app goes behind: the system's search is told what there is.
        listed.sites.withLock { $0 = [Self.site(3, "Inbox", "https://mail.example.com/inbox", in: 1)] }
        centre.post(name: BrowserSession.appGoesBehind, object: nil)
        await until(index, toldTimes: 2)
        XCTAssertEqual(index.times, 2, "told as the app went behind")
        XCTAssertEqual(index.told.map(\.id), [3])

        // The app goes behind with the Sites as they were told: nothing is told again.
        centre.post(name: BrowserSession.appGoesBehind, object: nil)
        await session.tellTheSystemsSearch()
        try? await Task.sleep(for: .milliseconds(300))
        XCTAssertEqual(index.times, 2, "nothing changed")

        // Where the core does not answer, what the system has is left as it was.
        listed.refusing.withLock { $0 = true }
        listed.sites.withLock { $0 = [] }
        await session.tellTheSystemsSearch()
        XCTAssertEqual(index.times, 2)
        XCTAssertEqual(index.told.map(\.id), [3])

        // Listened for once, however often it is asked: a Site renamed, and the app goes behind.
        listed.refusing.withLock { $0 = false }
        listed.sites.withLock { $0 = [Self.site(3, "Mail", "https://mail.example.com/inbox", in: 1)] }
        session.tellTheSystemsSearchFromNowOn(centre: centre)
        await until(index, toldTimes: 3)
        XCTAssertEqual(index.told.map(\.name), ["Mail"])
        listed.sites.withLock { $0 = [] }
        centre.post(name: BrowserSession.appGoesBehind, object: nil)
        await until(index, toldTimes: 4)
        try? await Task.sleep(for: .milliseconds(300))
        XCTAssertEqual(index.times, 4, "told once as the app went behind")
        XCTAssertEqual(index.told, [], "every Site let go")
    }

    func testFakeModeAndAProfileTellAStandInAndTheAppTheSystemsSearch() {
        #if WEBTIGER_CORE
            XCTAssertTrue(BrowserSession.siteIndex(fake: true, environment: [:]) is StandInSiteIndex)
            XCTAssertTrue(BrowserSession.siteIndex(fake: false, environment: ["WEBTIGER_PROFILE": "suite"]) is StandInSiteIndex)
            XCTAssertTrue(BrowserSession.siteIndex(fake: false, environment: [:]) is SystemSiteIndex)
        #endif
        // A session a test makes tells a stand-in.
        let (session, _) = session(Listed([]))
        XCTAssertTrue(session.siteIndex is StandInSiteIndex)
    }

    func testTheIntentAsksForTheSiteByItsKey() {
        let inbox = SiteEntity(id: 3, name: "Inbox", space: "Home", host: "mail.example.com")
        XCTAssertEqual(OpenSiteIntent(target: inbox).ask, .site(3))
        let byHand = SiteEntity(id: -1, name: "Made by hand", space: "", host: "")
        XCTAssertEqual(OpenSiteIntent(target: byHand).ask, .site(0))
    }

    func testFakeModesWordForASiteIsItsKey() {
        XCTAssertEqual(OutsideAsk(fake: "site:7"), .site(7))
        XCTAssertNil(OutsideAsk(fake: "site:0"))
        XCTAssertNil(OutsideAsk(fake: "site:"))
        XCTAssertNil(OutsideAsk(fake: "site:seven"))
    }

    func testASiteAskedForIsAskedOfTheCoreAndItsWindowComesForwardAndOneGoneIsSaidSo() async throws {
        let (session, core) = session(Listed(Self.twoSites))
        BrowserSession.forIntents = session
        defer { BrowserSession.forIntents = nil }
        let window = BrowserModel(session: session)
        await window.open()
        session.outside.cameInFront(window)
        var broughtForward = 0
        session.drawn(2) { broughtForward += 1 }

        let shown = await session.ask(.site(9))
        XCTAssertEqual(shown, .done)
        XCTAssertEqual(broughtForward, 1, "the window that shows it, which is not the one asked")
        let gone = await session.ask(.site(8))
        XCTAssertEqual(gone, .refused("site.unknown"))
        XCTAssertEqual(broughtForward, 1)
        let asked = core.requests.compactMap { request -> UInt64? in
            switch request {
            case let .openSite(open): open.siteKey
            default: nil
            }
        }
        XCTAssertEqual(asked, [9, 8])

        // Run as the system runs it: the words of a Site that is gone are the app's.
        let inbox = SiteEntity(id: 8, name: "Inbox", space: "Home", host: "mail.example.com")
        let said = await Self.run(OpenSiteIntent(target: inbox))
        XCTAssertEqual(said, Words.errorSiteUnknown.string())
        // The Sites offered to choose from, as the system asks for them.
        let suggested = try await SiteQuery().suggestedEntities()
        XCTAssertEqual(suggested.map(\.id), [3, 9])
        let chosen = try await SiteQuery().entities(for: [9, 8])
        XCTAssertEqual(chosen.map(\.id), [9])
        window.close()
    }

    func testAnAskForASiteWaitsUntilEveryKeptWindowHasItsWindow() async throws {
        let (session, core) = session(Listed(Self.twoSites), waiting: 1)
        session.outside.patience = .seconds(20)
        let first = BrowserModel(session: session)
        await first.open()
        session.outside.cameInFront(first)
        let asked = Task { await session.ask(.site(9)) }
        try await Task.sleep(for: .milliseconds(500))
        let sent = {
            core.requests.contains { request in
                switch request {
                case .openSite: true
                default: false
                }
            }
        }
        XCTAssertFalse(sent(), "a kept window waits for its window")

        let second = BrowserModel(session: session)
        await second.open()
        let answer = await asked.value
        XCTAssertEqual(answer, .done)
        XCTAssertTrue(sent(), "asked once every kept window had its window")
        first.close()
        second.close()
    }

    func testTheWordsTheSystemShowsOfASiteAreTheCataloguesEachByAKeyOfItsOwn() {
        let keys = [
            OpenSiteIntent.title.key,
            SiteEntity.typeDisplayRepresentation.name.key,
        ]
        XCTAssertEqual(Set(keys).count, keys.count)
        for key in keys {
            XCTAssertTrue(key.hasPrefix("intents."), key)
            XCTAssertNotEqual(Word(named: key)?.string(), key, "the catalogue has words for \(key)")
        }
        XCTAssertNotEqual(Words.errorSiteUnknown.string(), Words.errorSpaceUnknown.string())
    }
}
