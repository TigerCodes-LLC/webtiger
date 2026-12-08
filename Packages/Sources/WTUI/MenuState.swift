// What the Mac's menus show of the window in front (034 D5): each item's words, and whether it
// can be chosen. Worked out from the window's model as the window is drawn; the menu bar is made
// again only where it has changed.
//
// The window is drawn again with whatever its page does: a title it says, a load under way. A
// menu made again while it is open is made again under the pointer: the system does not put its
// own items back into the Window menu then, and every item under them moves up. So the menus read
// this, and never the model; what an item does goes to the model as it is chosen.
#if os(macOS)
    import WTContract

    /// What the menus show of a window: what their items say, and which of them can be chosen.
    struct MenuState: Equatable {
        // The page the window shows: its tab in front's, or a Preview's over it (100).
        var hasPage = false
        var pageIsLoading = false
        var canGoBack = false
        var canGoForward = false
        var zoom: WTZoomView?
        var canPrint = false
        var canShare = false
        var isFinding = false

        // The tab in front, and the window's row.
        var hasPreview = false
        var canReopenClosedTab = false
        var kept = false
        var canKeepOrLetGo = false
        var favourite = false
        var canFavourite = false
        var groups: [WTGroupSummary] = []
        var groupOfTheTabInFront: UInt64 = 0
        var canGroup = false
        var canMoveToSpace = false
        var canMoveToANewWindow = false
        var canImport = false
        var away = false
        var returnWords = ""
        var severalTabs = false
        /// The two commands that move the tab in front a place, as it is drawn (045).
        var moves = TabMove.both(atTheSide: false, rightToLeft: false)
        /// The steps of those that would move it.
        var steps: Set<WTRowStep> = []
        var inSidebar = false
        var isSplit = false
        var canOpenSplit = false
        var pageOnTheLeft = false
        var pageOnTheRight = false
        /// What Undo says of the tree (044), while there is something there to undo.
        var treeUndo: Word?

        // A Quick window's (101): its page moved into its Space, by the Space's name.
        var openInWords = ""
        var canMoveIntoItsSpace = false

        /// Nothing worked out: no item can be chosen.
        init() {}

        /// What the menus show of a window, as its model says now. `rightToLeft`: words run
        /// from right to left, and the menus say left and right as the window is drawn.
        @MainActor
        init(of model: BrowserModel, rightToLeft: Bool) {
            let page = model.pageShown
            hasPage = model.hasPage
            pageIsLoading = model.pageShownIsLoading
            canGoBack = page.canGoBack
            canGoForward = page.canGoForward
            zoom = model.zoom
            canPrint = model.canPrint
            canShare = model.canShare
            isFinding = model.isFinding
            hasPreview = model.preview != nil
            canReopenClosedTab = model.canReopenClosedTab
            kept = model.tab.kept
            canKeepOrLetGo = model.canKeepOrLetGo
            favourite = model.tab.favourite
            canFavourite = model.canFavouriteTheTabInFront
            groups = model.groups
            groupOfTheTabInFront = model.groupOfTheTabInFront
            canGroup = model.canGroupTheTabInFront
            canMoveToSpace = model.canMoveTheTabInFrontToSpace
            canMoveToANewWindow = model.canMoveTheTabInFrontToANewWindow
            canImport = model.canImport
            away = model.tab.away
            returnWords = model.returnWords
            severalTabs = model.tabs.count > 1
            moves = model.movesOfTheTabInFront(rightToLeft: rightToLeft)
            if let front = model.frontTabInTheRow {
                steps = Set(moves.map(\.step).filter { model.canMove(front, $0) })
            }
            inSidebar = model.layout == .sidebar
            isSplit = model.isSplit
            canOpenSplit = model.canOpenSplit
            pageOnTheLeft = model.tabBeside(.left, rightToLeft: rightToLeft) != nil
            pageOnTheRight = model.tabBeside(.right, rightToLeft: rightToLeft) != nil
            treeUndo = model.treeUndo?.words
            openInWords = model.openInWords
            canMoveIntoItsSpace = model.canMoveIntoItsSpace
        }
    }
#endif
