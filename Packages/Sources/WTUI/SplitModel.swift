import WTContract

// Split view (084), the model's part: which pages the window draws side by side, whether it
// has room for them, and what it asks of the core to make a split and to end one. Which tabs
// are shown together, and which of them is in use, are the core's: the window says how much
// room it has, and draws what it is told.
import CoreGraphics

/// A page as the window draws it: the one in use, or one shown beside it.
struct ShownPage: Identifiable, Equatable {
    /// What stands in a page's place.
    enum Drawn: Equatable {
        /// Its web view.
        case page
        /// The page that says a load failed, with its buttons: for the one in use.
        case failed
        /// The empty tab's words: for the one in use.
        case empty
        /// Its name, quietly: for one that is not in use and has no page to draw.
        case named
    }

    /// Where it is drawn among the pages, from 0. A place keeps what it is across a change of
    /// tab: the page's web view is put in it, and nothing of the place is made again.
    let id: Int
    let tabID: UInt64
    /// The web view the engine has for it; 0 while it has none.
    let webViewID: UInt64
    /// The window's bars and keys act on it.
    let inUse: Bool
    let drawn: Drawn
    /// What it is called where it has nothing to draw: its title, or else its site; empty for
    /// a tab with neither, which is called what a tab with no page is called.
    var name = ""
}

public extension BrowserModel {
    /// The tab in front is of a split: the core says the pages shown together, the one in
    /// front among them.
    var isSplit: Bool {
        panes.count > 1 && panes.contains { $0.tabID == tab.tabID }
    }

    /// The window has room for so many pages side by side: each would be as wide as the
    /// narrowest page is, with a line between. A short window has none, however wide: a
    /// phone on its side.
    func hasRoom(forPages count: Int) -> Bool {
        guard !isShort, count > 0 else { return false }
        let lines = Self.lineBetweenPages * CGFloat(count - 1)
        return widthForPages - lines >= Self.narrowestPage * CGFloat(count)
    }

    /// The window draws its pages side by side: the tab in front is of a split, and there
    /// is room. With no room it draws the page in use alone, and nothing is ended.
    var showsSplit: Bool {
        isSplit && hasRoom(forPages: panes.count)
    }

    /// "Split View" has something to do: the tab in front is of no split, or of a split of
    /// fewer pages than the most (093 D1), and there is room for a page more.
    var canOpenSplit: Bool {
        let pages = isSplit ? panes.count : 1
        return windowID != nil && pages < Self.mostPages && hasRoom(forPages: pages + 1)
    }

    /// Asks the core for a split of the tab in front and an empty tab beside it (084 D6); of
    /// a tab of a split of two, for a third page (093 D2). Which tab that is, where it is
    /// drawn, and that it is in front, are the core's.
    func openSplit() {
        guard canOpenSplit, let frontTabID else { return }
        var split = WTSplitTab()
        split.tabID = frontTabID
        send(.splitTab(split))
    }

    /// Asks the core to end the split the tab in front is of. Its tabs stay.
    func closeSplit() {
        guard isSplit, let frontTabID else { return }
        var end = WTEndSplit()
        end.tabID = frontTabID
        send(.endSplit(end))
    }

    /// The one command with two names, as a menu has it: it ends the split the tab in front
    /// is of, or makes one.
    func openOrCloseSplit() {
        if isSplit {
            closeSplit()
        } else {
            openSplit()
        }
    }
}

extension BrowserModel {
    /// The narrowest a page is drawn beside another, in points (084 D12): the width of the
    /// narrowest phone, which pages are made to fit.
    static let narrowestPage: CGFloat = 320
    /// The most pages a split shows (093 D1): the core's bound, past which "Split View" is
    /// not offered.
    static let mostPages = 3
    /// The line between two pages, in points.
    static let lineBetweenPages: CGFloat = 1

    /// The pages the window draws, in the order it draws them: those of the split where it
    /// shows one, and otherwise the page in use alone.
    var pagesShown: [ShownPage] {
        let front: ShownPage.Drawn = hasFailed ? .failed : hasPage ? .page : .empty
        guard showsSplit else {
            return [ShownPage(id: 0, tabID: tab.tabID, webViewID: tab.webViewID, inUse: true, drawn: front)]
        }
        return panes.enumerated().map { place, pane in
            if pane.tabID == tab.tabID {
                return ShownPage(id: place, tabID: pane.tabID, webViewID: tab.webViewID, inUse: true, drawn: front)
            }
            let hasPage = pane.webViewID != 0 && pane.loadState != .failed
            return ShownPage(
                id: place, tabID: pane.tabID, webViewID: pane.webViewID, inUse: false, drawn: hasPage ? .page : .named,
                name: pane.title.isEmpty ? pane.address.host : pane.title
            )
        }
    }
}

/// A side of the page in use, as the pages are drawn (094 D3).
enum PageSide {
    case left
    case right
}

extension BrowserModel {
    /// The tab whose page is drawn on that side of the one in use, in a split that is shown
    /// (094 D5); none at either end, which does not go round to the other (D4). Left is as
    /// the pages are drawn (D3): in a window whose language reads from the right they are
    /// drawn from the right, the first page rightmost.
    func tabBeside(_ side: PageSide, rightToLeft: Bool) -> UInt64? {
        guard showsSplit, let here = panes.firstIndex(where: { $0.tabID == tab.tabID }) else { return nil }
        let after = (side == .right) != rightToLeft
        let there = after ? here + 1 : here - 1
        return panes.indices.contains(there) ? panes[there].tabID : nil
    }

    /// Makes the page drawn on that side of the one in use the one in use (094), as a press
    /// in it does: the core is asked to bring its tab in front. Nothing where there is none.
    func usePageBeside(_ side: PageSide, rightToLeft: Bool) {
        guard let beside = tabBeside(side, rightToLeft: rightToLeft) else { return }
        activate(beside)
    }
}

extension BrowserModel {
    /// Whether a tab let go at a side of the place for pages would be put beside the pages
    /// there (095 §3.2): a tab of the row that is not the tab in front and is of no split (D4),
    /// where "Split View" has something to do: the split the tab in front is of, if any, has
    /// fewer pages than the most, and the window has room for one more. Elsewhere no band is
    /// offered, and nothing is dropped.
    func canPutBeside(_ tabID: UInt64) -> Bool {
        guard canOpenSplit, tabID != frontTabID, let put = tabs.first(where: { $0.tabID == tabID }) else { return false }
        return put.splitID == 0
    }

    /// The band of the place for pages a point is in, by how far it is from the place's left
    /// (095 D1): a quarter of the width along either side; none in the half between.
    func band(at x: CGFloat) -> PageSide? {
        let quarter = widthForPages / 4
        guard quarter > 0 else { return nil }
        if x < quarter {
            return .left
        }
        return x > widthForPages - quarter ? .right : nil
    }

    /// A tab let go in the band on that side of the pages, as they are drawn (095 D6): the core
    /// is asked to put it beside the pages of the tab in front, first or last of them. What
    /// becomes of the split, and that the tab is then the one in use, are the core's. Nothing
    /// is asked for a tab that would not be taken.
    func putBeside(_ tabID: UInt64, at side: PageSide, rightToLeft: Bool) {
        guard canPutBeside(tabID), let frontTabID else { return }
        var put = WTPutBeside()
        put.tabID = tabID
        put.frontTabID = frontTabID
        // The first page is drawn at the left; where the language reads from the right, at
        // the right.
        put.first = (side == .left) != rightToLeft
        send(.putBeside(put))
    }
}
