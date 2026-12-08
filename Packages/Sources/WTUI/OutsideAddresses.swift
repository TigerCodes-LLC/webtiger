// A link pressed in another app (031): the system hands the app its address, and the window's
// model hands it to the core as it was given. Whether it is an address to open, and where it
// opens, is the core's to say: only an address of the web is opened; on a Mac in a Quick window
// (101), where no link rule sends it to a Space (087), whose tab it then is. Text another app
// shared, by the Mac's Services menu (108), is handed on whole in the same way: which address in
// it is opened, if any, is the core's too. Nothing is made of either here.
import SwiftUI
import WTContract
import WTCoreClient

/// A window hears of a link pressed in another app (031). On a Mac the system hands the app
/// the address; the window that is there takes it, and says it takes what comes from outside,
/// so that the system opens no second window for a link. An iPhone hands links only to an app
/// with Apple's browser entitlement: nothing is heard there.
struct OutsideLinks: ViewModifier {
    let model: BrowserModel

    func body(content: Content) -> some View {
        #if os(macOS)
            if model.isPrivate {
                // Nothing from outside the browser opens in a private window (037): it takes
                // none of what the system hands the app.
                content.handlesExternalEvents(preferring: [], allowing: [])
            } else {
                content
                    .onOpenURL { model.openFromOutside($0.absoluteString) }
                    .handlesExternalEvents(preferring: ["*"], allowing: ["*"])
            }
        #else
            content
        #endif
    }
}

public extension BrowserModel {
    /// The system handed the app an address from outside it. The core is told, with the
    /// window it is for. Before the window is open the address waits, with any others, in
    /// the order they came: each is a link somebody pressed. Where the app draws Quick windows
    /// (101) it says so, and opens the one the core answers with: each in the order the core
    /// answers, which is the order they were sent in.
    func openFromOutside(_ address: String) {
        _ = openingFromOutside(address)
    }

    /// The same, with the core's answer where the window is open and the core is asked now: what
    /// an ask from outside (103) says it was answered.
    internal func openingFromOutside(_ address: String) -> CoreAnswer? {
        guard let windowID else {
            addressesWaiting.append(address)
            return nil
        }
        var open = WTOpenAddress()
        open.windowID = windowID
        open.url = address
        open.drawsQuickWindow = drawsQuickWindows
        return opensTheQuickWindow(session.core.send(.openAddress(open)))
    }

    /// Text another app shared, as the Mac's "Open in WebTiger" asks it (108): the core is told
    /// the text as it was given, the window it is for, and whether the app draws Quick windows;
    /// the Quick window it answers with is opened, as for a link (101). Nil where the window is
    /// not open: an ask waits for one that is.
    internal func openingShared(_ text: String) -> CoreAnswer? {
        guard let windowID else { return nil }
        var open = WTOpenShared()
        open.windowID = windowID
        open.text = text
        open.drawsQuickWindow = drawsQuickWindows
        return opensTheQuickWindow(session.core.send(.openShared(open)))
    }

    /// Where the app draws Quick windows (101), opens the one the core answers with, if it does:
    /// each in the order the core answers, which is the order they were asked in.
    private func opensTheQuickWindow(_ answer: CoreAnswer) -> CoreAnswer {
        if drawsQuickWindows {
            Task { [weak self] in
                guard case let .quickWindowOpened(opened) = try? await answer.value else { return }
                self?.askForQuickWindows([opened.windowID])
            }
        }
        return answer
    }

    /// The window is open: what waited for it is handed over, once.
    internal func openWhatWaited() {
        let waited = addressesWaiting
        addressesWaiting = []
        waited.forEach(openFromOutside)
    }
}
