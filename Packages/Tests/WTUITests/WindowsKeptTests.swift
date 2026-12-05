// Every window kept across a quit (096), against a scripted core: the first window of a run that
// is not private opens a window for each kept window that waits still a moment after it opened;
// a window the system put back in that moment has a kept window of its own, and is counted out.
// No window after the first opens any, nor a private one.
import Synchronization
import WTContract
import WTCoreClient
@testable import WTUI
import WTWebKit
import XCTest

@MainActor
final class WindowsKeptTests: XCTestCase {
    /// A session over a core that says, as each window that is not private opens, how many kept
    /// windows wait still: two as the first opens, and one fewer as each after it does, as each
    /// has one of its own; and seven as a private window opens, which has none.
    private func session() -> BrowserSession {
        let waiting = Mutex<UInt32>(2)
        let core = ScriptedCore { request in
            switch request {
            case let .openWindow(open):
                var opened = WTWindowOpened()
                opened.windowID = open.privateWindow ? 9 : 1
                opened.tabID = 2
                opened.keptWaiting = open.privateWindow ? 7 : waiting.withLock { count in
                    defer { count = count > 0 ? count - 1 : 0 }
                    return count
                }
                return .windowOpened(opened)
            case .subscribe:
                var subscribed = WTSubscribed()
                subscribed.subscriptionID = 3
                return .subscribed(subscribed)
            default:
                return .ack(WTAck())
            }
        }
        return BrowserSession(core: core, engine: WebKitEngine())
    }

    func testTheFirstWindowOfARunOpensAWindowForEachKeptWindowThatWaits() async {
        let session = session()
        // A private window opened first opens none.
        let secret = BrowserModel(session: session)
        secret.opensPrivate = true
        await secret.open()
        XCTAssertEqual(secret.keptToOpen, 0, "a private window opens none")

        // The first ordinary window, alone: a moment after it opens, the two that wait.
        let first = BrowserModel(session: session)
        await first.open()
        XCTAssertEqual(first.keptToOpen, 2, "the first window of the run opens the two that wait")
        first.keptWindowsOpened()
        XCTAssertEqual(first.keptToOpen, 0, "and once it has, none")

        // A window opened after it opens none, whatever the core says waits.
        let next = BrowserModel(session: session)
        await next.open()
        XCTAssertEqual(next.keptToOpen, 0, "no window after the first opens any")
    }

    func testAWindowTheSystemPutBackHasAKeptWindowOfItsOwnAndIsNotOpenedAgain() async {
        let session = session()
        let first = BrowserModel(session: session)
        async let opened: Void = first.open()
        // While the first waits its moment, a window the system put back opens: it has a kept
        // window of its own.
        try? await Task.sleep(for: .milliseconds(200))
        let putBack = BrowserModel(session: session)
        await putBack.open()
        await opened
        XCTAssertEqual(putBack.keptToOpen, 0, "a window the system put back opens none")
        XCTAssertEqual(first.keptToOpen, 1, "the first opens the one kept window no window took")
    }
}
