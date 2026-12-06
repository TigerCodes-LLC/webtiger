// A Preview, as the window has it (100): the page a link pressed in a Site opened over the
// Site, which the core holds as a tab of its own and says in the window's snapshot. The window
// draws it, sends it the page's commands while it is shown, and asks the core to keep it as a
// tab or to close it; which link opens one, and when one closes by itself, are the core's.
public import WTContract

public extension BrowserModel {
    /// The page the window's commands for a page act on (100): the Preview's while one is
    /// shown, the tab in front's otherwise.
    var pageShown: WTTabView {
        preview ?? tab
    }

    /// The tab whose page the window's commands for a page act on: none before the window
    /// knows its first tab.
    var pageShownTabID: UInt64? {
        preview?.tabID ?? frontTabID
    }

    /// Whether the page the window's commands for a page act on is loading.
    var pageShownIsLoading: Bool {
        pageShown.loadState == .loading
    }

    /// The Preview is a sheet over the window (D7): on a phone, and in an iPad's narrow window,
    /// which have no room for a panel, as they have none for a sidebar (043). The sheet asks
    /// what the Preview's page asks, and the window's own bar, under it, asks nothing meanwhile.
    var previewIsASheet: Bool {
        preview != nil && !hasRoomForSidebar
    }

    /// Keeps the window's Preview as a tab of its row, in front, as it is (100).
    func keepPreview() {
        guard preview != nil, let windowID else { return }
        var keep = WTKeepPreview()
        keep.windowID = windowID
        send(.keepPreview(keep))
    }

    /// Closes the window's Preview: the Site behind it is as it was (100).
    func closePreview() {
        guard preview != nil, let windowID else { return }
        var close = WTClosePreview()
        close.windowID = windowID
        send(.closePreview(close))
    }
}
