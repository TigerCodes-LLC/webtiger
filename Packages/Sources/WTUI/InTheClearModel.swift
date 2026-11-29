// Going on in the clear (075), the model's part: whether the core offers the address in the
// clear for the load in front, and the request that goes on. The shell decides nothing about
// which sites have a secure address: it says what the core said, and asks the core.
import WTContract

public extension BrowserModel {
    /// The load in front was of a secure address that was tried first and could not be had,
    /// and the core offers the address in the clear.
    var canGoOnInTheClear: Bool {
        hasFailed && !tab.plainFallbackHost.isEmpty
    }

    /// The person goes on in the clear: the core is asked, and what comes of it is the core's
    /// to say. Where the core offers nothing, nothing is asked.
    func goOnInTheClear() {
        guard let frontTabID, canGoOnInTheClear else { return }
        var load = WTLoadInTheClear()
        load.tabID = frontTabID
        send(.loadInTheClear(load))
    }
}

extension BrowserModel {
    /// What the failed page offers of going on in the clear: nothing, unless the core does.
    var inTheClear: InTheClear? {
        guard canGoOnInTheClear else { return nil }
        return InTheClear(host: tab.plainFallbackHost) { [weak self] in self?.goOnInTheClear() }
    }
}
