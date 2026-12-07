// The app's intents (103 §3.4), against a scripted core: what each asks of the session, and so
// of the core; what each says of the answer, in the app's words; the Spaces an intent offers,
// the core's in its order, with the app's word for the one nobody has named; and that the words
// the system shows of them are the catalogue's. An intent is run here as the system runs it,
// asking the session the app gives the intents; that the system finds and runs them is seen by
// hand (103 §7).
import AppIntents
import Foundation
import Synchronization
import WTContract
import WTCoreClient
@testable import WTUI
import WTWebKit
import XCTest

@MainActor
final class IntentTests: XCTestCase {
    /// A session over a core that numbers the windows it opens from 1; lists two Spaces, the
    /// first with no name; refuses Space 9 as gone, and an address that is not of the web; and
    /// says Ack to the rest. Its asks give up soon.
    private func session() -> (BrowserSession, ScriptedCore) {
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
            case let .switchSpace(show) where show.spaceID == 9:
                throw CoreError.refused(code: "space.unknown", field: "space_id")
            case let .openAddress(open) where !open.url.hasPrefix("https://"):
                throw CoreError.refused(code: "address.not_web", field: "url")
            case .openAddress, .openTab:
                return .tabOpened(WTTabOpened())
            default:
                return .ack(WTAck())
            }
        }
        let session = BrowserSession(core: core, engine: WebKitEngine())
        session.outside.moment = .milliseconds(300)
        session.outside.patience = .seconds(2)
        return (session, core)
    }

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

    func testEachIntentAsksTheSessionWhatItsNameSays() {
        XCTAssertEqual(NewTabIntent().ask, .newTab)
        XCTAssertEqual(NewPrivateWindowIntent().ask, .privateWindow)
        XCTAssertEqual(OpenSpaceIntent(space: SpaceEntity(id: 4, name: "Work")).ask, .showSpace(4))
        XCTAssertEqual(OpenSpaceIntent(space: SpaceEntity(id: -1, name: "Made by hand")).ask, .showSpace(0))
        let address = URL(string: "https://example.com/story?id=7#top")
        XCTAssertEqual(address.map { OpenAddressIntent(address: $0).ask }, .address("https://example.com/story?id=7#top"))
    }

    func testAnAnswerIsSaidInTheAppsWordsByTheCoresCode() {
        XCTAssertNoThrow(try IntentAnswer.say(.done))
        let said = { (answer: OutsideAnswer) -> String? in
            do {
                try IntentAnswer.say(answer)
                return nil
            } catch {
                return (error as? IntentRefusal)?.words
            }
        }
        XCTAssertEqual(said(.refused("space.unknown")), Words.errorSpaceUnknown.string())
        XCTAssertEqual(said(.refused("address.not_web")), Words.errorAddressNotWeb.string())
        // A code the catalogue has no words for, and an ask that failed: the app's words for that.
        XCTAssertEqual(said(.refused("space.something_newer")), Words.intentsFailed.string())
        XCTAssertEqual(said(.failed), Words.intentsFailed.string())
        XCTAssertNotEqual(Words.intentsFailed.string(), Words.errorSpaceUnknown.string())

        // What the system shows of a refusal: its words, as the app said them.
        let refusal = IntentRefusal(words: Words.errorSpaceUnknown.string())
        XCTAssertEqual(String(localized: refusal.localizedStringResource), Words.errorSpaceUnknown.string())
    }

    func testTheSpacesOfferedAreTheCoresInItsOrderWithTheAppsWordForTheOneNobodyNamed() async {
        let (session, _) = session()
        let spaces = await session.spacesToChoose()
        XCTAssertEqual(spaces, [SpaceEntity(id: 1, name: Words.spaceHome.string()), SpaceEntity(id: 4, name: "Work")])

        // A core that does not answer offers none.
        let refusing = ScriptedCore { _ in throw CoreError.refused(code: "store.closed", field: "") }
        let silent = BrowserSession(core: refusing, engine: WebKitEngine())
        let none = await silent.spacesToChoose()
        XCTAssertEqual(none, [])
    }

    func testTheWordsTheSystemShowsAreTheCataloguesEachByAKeyOfItsOwn() {
        let keys = [
            NewTabIntent.title.key,
            NewPrivateWindowIntent.title.key,
            OpenSpaceIntent.title.key,
            OpenAddressIntent.title.key,
            SpaceEntity.typeDisplayRepresentation.name.key,
        ]
        XCTAssertEqual(Set(keys).count, keys.count, "each its own key")
        for key in keys {
            XCTAssertTrue(key.hasPrefix("intents."), key)
            let word = Word(named: key)
            XCTAssertNotNil(word, key)
            XCTAssertNotEqual(word?.string(), key, "the catalogue has words for \(key)")
        }
    }

    func testAnIntentRunAsTheSystemRunsItAsksTheAppsSessionAndSaysWhatTheCoreAnswered() async throws {
        let (session, core) = session()
        // As the app gives it as it starts.
        BrowserSession.forIntents = session
        defer { BrowserSession.forIntents = nil }
        let window = BrowserModel(session: session)
        await window.open()
        session.outside.cameInFront(window)
        let windowID = try XCTUnwrap(window.windowID)

        let newTab = await Self.run(NewTabIntent())
        XCTAssertNil(newTab)
        let work = await Self.run(OpenSpaceIntent(space: SpaceEntity(id: 4, name: "Work")))
        XCTAssertNil(work)
        let gone = await Self.run(OpenSpaceIntent(space: SpaceEntity(id: 9, name: "Gone")))
        XCTAssertEqual(gone, Words.errorSpaceUnknown.string())
        let address = try XCTUnwrap(URL(string: "mailto:someone@example.com"))
        let mail = await Self.run(OpenAddressIntent(address: address))
        XCTAssertEqual(mail, Words.errorAddressNotWeb.string())
        let asked = core.requests.compactMap { request -> String? in
            switch request {
            case let .openTab(open): "tab in \(open.windowID)"
            case let .switchSpace(show): "space \(show.spaceID) in \(show.windowID)"
            case let .openAddress(open): "\(open.url) in \(open.windowID)"
            default: nil
            }
        }
        XCTAssertEqual(asked, [
            "tab in \(windowID)",
            "space 4 in \(windowID)",
            "space 9 in \(windowID)",
            "mailto:someone@example.com in \(windowID)",
        ])

        // The Spaces offered to choose from, as the system asks for them.
        let suggested = try await SpaceQuery().suggestedEntities()
        XCTAssertEqual(suggested.map(\.id), [1, 4])
        let chosen = try await SpaceQuery().entities(for: [4, 9])
        XCTAssertEqual(chosen, [SpaceEntity(id: 4, name: "Work")])
        window.close()
    }

    func testWhereTheCoreDidNotStartEveryIntentFailsInTheAppsWordsAndNoSpaceIsOffered() async throws {
        BrowserSession.forIntents = nil
        let failed = Words.intentsFailed.string()
        let newTab = await Self.run(NewTabIntent())
        XCTAssertEqual(newTab, failed)
        let privateWindow = await Self.run(NewPrivateWindowIntent())
        XCTAssertEqual(privateWindow, failed)
        let space = await Self.run(OpenSpaceIntent(space: SpaceEntity(id: 4, name: "Work")))
        XCTAssertEqual(space, failed)
        let address = try XCTUnwrap(URL(string: "https://example.com/"))
        let opened = await Self.run(OpenAddressIntent(address: address))
        XCTAssertEqual(opened, failed)
        let suggested = try await SpaceQuery().suggestedEntities()
        XCTAssertEqual(suggested, [])
        let chosen = try await SpaceQuery().entities(for: [4])
        XCTAssertEqual(chosen, [])
    }
}
