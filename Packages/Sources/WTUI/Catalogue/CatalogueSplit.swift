// Split view (084) in the design catalogue: what a core would say of a window that shows two
// pages side by side, or three (093). Nothing here draws.
import WTContract

enum CatalogueSplit {
    /// Makes the window one that shows a split of the tab in front and another, as a core
    /// would say it: the two in the row, each marked as of the split, and the two pages in
    /// the order they are drawn. `new`: as "Split View" leaves a window, the page there was
    /// first, and the tab in front an empty one beside it. Otherwise the tab in front first,
    /// and beside it a tab whose page is on its way and has nothing to draw yet. `third`: and
    /// after those, the row's next tab, out of use and with no web view of its own (093).
    /// `shares`, in thousandths, as the pages are drawn: how the width is shared between them
    /// (092), or none, as a core before 1.82 says, for an even share each.
    static func arrange(_ window: inout WTWindowSnapshot, front: WTTabSummary, new: Bool, third: Bool = false, shares: [UInt32] = []) {
        var inUse = front
        inUse.splitID = 1
        var other = WTTabSummary()
        other.tabID = 40
        other.title = new ? "Notes" : "Example Domain"
        other.host = new ? "notes.example.com" : "example.com"
        other.loading = !new
        other.splitID = 1
        var news = WTTabSummary()
        news.tabID = 41
        news.title = "News"
        news.host = "news.example.com"
        news.splitID = third ? 1 : 0

        var shownInUse = WTPane()
        shownInUse.tabID = inUse.tabID
        shownInUse.webViewID = window.tab.webViewID
        shownInUse.title = window.tab.title
        shownInUse.address = window.tab.address
        shownInUse.loadState = window.tab.loadState
        var shownOther = WTPane()
        shownOther.tabID = other.tabID
        // The page there was has its web view; the one on its way has none yet.
        shownOther.webViewID = new ? 5 : 0
        shownOther.title = other.title
        shownOther.address.host = other.host
        shownOther.loadState = new ? .idle : .loading

        window.tabs = new ? [other, inUse, news] : [inUse, other, news]
        window.panes = new ? [shownOther, shownInUse] : [shownInUse, shownOther]
        if third {
            var shownNews = WTPane()
            shownNews.tabID = news.tabID
            shownNews.title = news.title
            shownNews.address.host = news.host
            shownNews.loadState = .idle
            window.panes.append(shownNews)
        }
        for (place, share) in shares.enumerated() where place < window.panes.count {
            window.panes[place].share = share
        }
    }
}
