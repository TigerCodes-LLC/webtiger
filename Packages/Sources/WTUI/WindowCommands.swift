// The window's commands (034): what a browser window offers to whatever asks by key or by menu.
// On the Mac the menu bar has them, each with its key, grey when it can do nothing. On an iPad
// with a keyboard the keys are carried by buttons nobody sees.
//
// Nothing is decided here: an item calls what the window's own button calls, and the model
// asks the core.
public import SwiftUI
import WTContract

/// What a browser window offers: its model, which says what can be done now, and the few
/// things only the window itself can do.
@MainActor
public struct WindowCommands {
    let model: BrowserModel
    /// The keyboard goes to the address field, with the whole address selected.
    let openLocation: () -> Void
    /// The find bar opens, with the keyboard in it.
    let find: () -> Void
    /// The lists of what was visited and what was downloaded open.
    let showHistory: () -> Void
    /// The window closes, however many tabs it has.
    let closeWindow: () -> Void

    /// Closes the tab in front. On a window's last tab it closes the window, as it does
    /// everywhere on a Mac: the core's own rule is only that a window is never left empty
    /// (005, T1). A Site that is asleep is no tab to be left with (039): when nothing else
    /// would be left to show, the window closes too. (Otherwise ⌘W would go round for ever:
    /// the core opens an empty tab when a row's last Site is closed, and closing that tab
    /// would wake the Site again.) The Sites are kept, and are there when a window next opens.
    func closeTab() {
        if model.hasAnotherTabToShow {
            model.closeTab(model.tab.tabID)
        } else {
            closeWindow()
        }
    }
}

/// What a Quick window offers the menu bar (101): its model, and its find bar, which only the
/// window can open with the keyboard in it. The items for a page act on its page; ⌘O moves it
/// into its Space; those for tabs, Spaces and a window's row are grey.
@MainActor
public struct QuickWindowCommands {
    let model: BrowserModel
    /// The find bar opens, with the keyboard in it.
    let find: () -> Void
}

public extension FocusedValues {
    /// The commands of the browser window in front; none when no browser window is.
    @Entry var windowCommands: WindowCommands?
    /// The commands of the Quick window in front (101); none when no Quick window is.
    @Entry var quickWindowCommands: QuickWindowCommands?
}

/// One command: its words, its key, whether it can be chosen now, and what it asks.
private struct Command: View {
    let label: Text
    let key: KeyEquivalent
    var modifiers: EventModifiers = .command
    let enabled: Bool
    let action: () -> Void

    init(
        _ words: Word,
        _ key: KeyEquivalent,
        _ modifiers: EventModifiers = .command,
        enabled: Bool,
        action: @escaping () -> Void
    ) {
        label = Text(words)
        self.key = key
        self.modifiers = modifiers
        self.enabled = enabled
        self.action = action
    }

    /// A command whose words have a name in them, made where it is asked for ("Return to
    /// Mail", 039): the words as they are to be shown.
    init(
        saying words: String,
        _ key: KeyEquivalent,
        _ modifiers: EventModifiers = .command,
        enabled: Bool,
        action: @escaping () -> Void
    ) {
        label = Text(verbatim: words)
        self.key = key
        self.modifiers = modifiers
        self.enabled = enabled
        self.action = action
    }

    var body: some View {
        Button(action: action) { label }
            .keyboardShortcut(key, modifiers: modifiers)
            .disabled(!enabled)
    }
}

#if os(macOS)
    /// The Mac's menu bar, for the browser window in front (034). With none in front, every
    /// item is grey but the two that close: those close whatever window is there.
    public struct BrowserCommands: Commands {
        @FocusedValue(\.windowCommands) private var window
        @FocusedValue(\.quickWindowCommands) private var quick

        public init() {}

        public var body: some Commands {
            CommandGroup(after: .newItem) { FileItems(window: window, quick: quick) }
            // In the place of the system's own Undo and Redo, which had ⌘Z (044).
            CommandGroup(replacing: .undoRedo) { UndoItems(window: window) }
            // In the place of the system's own Close, which had ⌘W.
            CommandGroup(replacing: .saveItem) { CloseItems(window: window) }
            // In the place of the system's own Page Setup… and Print…, at the foot of the File
            // menu (105).
            CommandGroup(replacing: .printItem) { PrintItems(model: quick?.model ?? window?.model) }
            CommandGroup(after: .pasteboard) { FindItems(window: window, quick: quick) }
            CommandGroup(before: .toolbar) { ViewItems(window: window, quick: quick) }
            CommandMenu(Text(Words.menuHistory)) { HistoryItems(window: window, quick: quick) }
            CommandGroup(after: .windowSize) { TabItems(window: window) }
        }

        /// The tabs are the browser's own: the system's way of making tabs of an app's
        /// windows is turned off, and with it the Window menu's items for those, which have
        /// the names and the keys of the browser's (035). Called once, as the app starts.
        public static func useTheBrowsersOwnTabs() {
            NSWindow.allowsAutomaticWindowTabbing = false
        }
    }

    /// Undo and Redo (044, WT-D32). ⌘Z undoes typing, as it does everywhere, where the
    /// keyboard is in a field that has typing to undo: one of the window's own, or the
    /// page's. Otherwise it undoes the newest thing done to the tree, and says what that
    /// was. Redo is the field's alone: an arrangement undone is not done again.
    private struct UndoItems: View {
        let window: WindowCommands?
        /// The menus are read anew as they open: where the keyboard is, and whether there
        /// is typing to undo there, are the system's to say and change without a word.
        private let opened = MenuClock.shared

        var body: some View {
            let tree = window?.model.treeUndo
            // (Read, so that this is worked out again when a menu opens.)
            let typing = opened.times >= 0 && EditUndo.hasTypingToUndo
            Button {
                EditUndo.undo(orElse: tree?.action)
            } label: {
                Text(typing ? Words.undoArrangement : tree?.words ?? Words.undoArrangement)
            }
            .keyboardShortcut("z")
            .disabled(!typing && tree == nil)
            Button {
                EditUndo.redo()
            } label: {
                Text(Words.editRedo)
            }
            .keyboardShortcut("z", modifiers: [.command, .shift])
        }
    }

    /// From tab to tab (035): the core says which. And the tab in front, a place along its
    /// row (045): the core says which way it can go, and the words go by how the row is
    /// drawn.
    private struct TabItems: View {
        let window: WindowCommands?
        @Environment(\.layoutDirection) private var direction

        var body: some View {
            let several = (window?.model.tabs.count ?? 0) > 1
            Divider()
            Command(Words.tabsNext, .tab, .control, enabled: several) { window?.model.stepTab(.next) }
            Command(Words.tabsPrevious, .tab, [.control, .shift], enabled: several) { window?.model.stepTab(.previous) }
            let front = window?.model.frontTabInTheRow
            let rightToLeft = direction == .rightToLeft
            // With no window in front the two are listed all the same, grey.
            let moves = window?.model.movesOfTheTabInFront(rightToLeft: rightToLeft) ?? TabMove.both(
                atTheSide: false,
                rightToLeft: rightToLeft
            )
            ForEach(moves) { move in
                Button {
                    window?.model.moveTheTabInFront(move.step)
                } label: {
                    Text(move.words)
                }
                .disabled(front.map { window?.model.canMove($0, move.step) == true } != true)
            }
        }
    }

    private struct FileItems: View {
        let window: WindowCommands?
        let quick: QuickWindowCommands?
        @Environment(\.openWindow) private var openWindow

        var body: some View {
            // A private window (037): there with any window in front, or none.
            Command(Words.privateNew, "n", [.command, .shift], enabled: true) { openWindow(id: BrowserWindowView.privateWindows) }
            Command(Words.tabsNew, "t", enabled: window != nil) { window?.model.openTab() }
            Command(Words.toolbarOpenLocation, "l", enabled: window != nil) { window?.openLocation() }
            // A Quick window in front (101): its page moved into its Space as a tab, ⌘O.
            if let quick {
                Command(saying: quick.model.openInWords, "o", enabled: quick.model.canMoveIntoItsSpace) {
                    quick.model.moveIntoItsSpace()
                }
            } else {
                // A Preview over the tab in front (100): kept as a tab, ⌘O; or closed, which Esc
                // does by the panel's own button, as in every panel of the window.
                Command(Words.previewKeep, "o", enabled: window?.model.preview != nil) { window?.model.keepPreview() }
            }
            Button {
                window?.model.closePreview()
            } label: {
                Text(Words.previewClose)
            }
            .disabled(window?.model.preview == nil)
            Command(Words.tabsReopen, "t", [.command, .shift], enabled: window?.model.canReopenClosedTab == true) {
                window?.model.reopenClosedTab()
            }
            // One command with two names (039): a tab is kept as a Site, a Site is let go.
            Command(
                window?.model.tab.kept == true ? Words.sitesLetGo : Words.sitesKeep, "d",
                enabled: window?.model.canKeepOrLetGo == true
            ) {
                window?.model.keepOrLetGoTheTabInFront()
            }
            // The tab in front among the Favourites, or out of them (042): grey when there is
            // nothing to keep, and when the row has as many as it can.
            Button {
                window?.model.addOrRemoveTheTabInFrontAsAFavourite()
            } label: {
                Text(window?.model.tab.favourite == true ? Words.favouritesRemove : Words.favouritesAdd)
            }
            .disabled(window?.model.canFavouriteTheTabInFront != true)
            // The tab in front is put in a Group, or taken out of one (041).
            Menu {
                MoveToGroupItems(
                    groups: window?.model.groups ?? [], current: window?.model.groupOfTheTabInFront ?? 0,
                    move: { window?.model.moveTheTabInFront(toGroup: $0) },
                    new: { window?.model.askForANewGroupForTheTabInFront() }
                )
            } label: {
                Text(Words.groupsMove)
            }
            .disabled(window?.model.canGroupTheTabInFront != true)
            // The tab in front is moved to another Space (090): the page it opens asks which.
            Button {
                window?.model.askToMoveTheTabInFrontToSpace()
            } label: {
                Text(Words.spaceMove)
            }
            .disabled(window?.model.canMoveTheTabInFrontToSpace != true)
            // The tab in front, to a window of its own (097): the window opened has it.
            Button {
                window?.model.moveTheTabInFrontToANewWindow()
                openWindow(id: BrowserWindowView.browserWindows)
            } label: {
                Text(Words.tabsMoveToNewWindow)
            }
            .disabled(window?.model.canMoveTheTabInFrontToANewWindow != true)
            Divider()
            // The page that takes in a file an importer wrote (085).
            Button {
                window?.model.openImport()
            } label: {
                Text(Words.importCommand)
            }
            .disabled(window?.model.canImport != true)
        }
    }

    private struct CloseItems: View {
        let window: WindowCommands?

        var body: some View {
            Command(Words.tabsClose, "w", enabled: true) {
                if let window {
                    window.closeTab()
                } else {
                    closeWhatIsInFront()
                }
            }
            Command(Words.menuCloseWindow, "w", [.command, .shift], enabled: true) {
                if let window {
                    window.closeWindow()
                } else {
                    closeWhatIsInFront()
                }
            }
        }

        /// A window that is no browser window (the design catalogue, the page that says the
        /// app could not start) has no tabs: it closes.
        private func closeWhatIsInFront() {
            NSApp.keyWindow?.performClose(nil)
        }
    }

    /// Save as PDF and Print… (105), for the page the window in front shows: a browser
    /// window's, or a Quick window's.
    private struct PrintItems: View {
        let model: BrowserModel?

        var body: some View {
            Divider()
            Button {
                model?.saveThePageAsPDF()
            } label: {
                Text(Words.printSavePdf)
            }
            .disabled(model?.canPrint != true)
            Command(Words.printPrint, "p", enabled: model?.canPrint == true) { model?.printThePage() }
        }
    }

    private struct FindItems: View {
        let window: WindowCommands?
        let quick: QuickWindowCommands?

        var body: some View {
            // A Quick window's page is found in while it is in front (101).
            let model = window?.model ?? quick?.model
            Divider()
            Command(Words.findOpen, "f", enabled: model?.hasPage == true) {
                if let window {
                    window.find()
                } else {
                    quick?.find()
                }
            }
            Command(Words.findNext, "g", enabled: model?.isFinding == true) { model?.findNext() }
            Command(Words.findPrevious, "g", [.command, .shift], enabled: model?.isFinding == true) {
                model?.findPrevious()
            }
        }
    }

    private struct ViewItems: View {
        let window: WindowCommands?
        let quick: QuickWindowCommands?
        @Environment(\.layoutDirection) private var direction

        var body: some View {
            let model = window?.model
            // The items for a page act on a Quick window's page while it is in front (101).
            let page = model ?? quick?.model
            let zoom = page?.zoom
            Command(Words.toolbarReload, "r", enabled: page?.hasPage == true) { page?.perform(.reload) }
            Command(Words.toolbarStop, ".", enabled: page?.pageShownIsLoading == true) { page?.perform(.stop) }
            Divider()
            Command(Words.zoomIn, "+", enabled: zoom?.canZoomIn == true) { page?.zoom(.in) }
            Command(Words.zoomOut, "-", enabled: zoom?.canZoomOut == true) { page?.zoom(.out) }
            Command(Words.zoomReset, "0", enabled: zoom != nil && zoom?.percent != 100) { page?.zoom(.reset) }
            Divider()
            // The tabs down the side, or along the top again (043): ⌃⌘S, as a sidebar is
            // shown and hidden in the Mac's own apps.
            Command(model?.layout == .sidebar ? Words.layoutTop : Words.layoutSide, "s", [.control, .command], enabled: model != nil) {
                model?.switchLayout()
            }
            // Two pages side by side (084): one command with two names, and ⌘\ (094). Grey
            // where there is no room for two, and no split to end.
            Command(
                model?.isSplit == true ? Words.splitClose : Words.splitOpen, "\\",
                enabled: model?.isSplit == true || model?.canOpenSplit == true
            ) {
                model?.openOrCloseSplit()
            }
            // The page on the left of the one in use, and the page on the right, as they are
            // drawn (094): ⌥⌘← and ⌥⌘→. Grey where there is none: at either end, and where no
            // split is shown.
            let rightToLeft = direction == .rightToLeft
            let left = model?.tabBeside(.left, rightToLeft: rightToLeft) != nil
            let right = model?.tabBeside(.right, rightToLeft: rightToLeft) != nil
            Command(Words.splitLeft, .leftArrow, [.option, .command], enabled: left) {
                model?.usePageBeside(.left, rightToLeft: rightToLeft)
            }
            Command(Words.splitRight, .rightArrow, [.option, .command], enabled: right) {
                model?.usePageBeside(.right, rightToLeft: rightToLeft)
            }
            Divider()
        }
    }

    private struct HistoryItems: View {
        let window: WindowCommands?
        let quick: QuickWindowCommands?

        var body: some View {
            let model = window?.model
            // Back and Forward act on a Quick window's page while it is in front (101).
            let page = model ?? quick?.model
            Command(Words.toolbarBack, "[", enabled: page?.pageShown.canGoBack == true) { page?.perform(.back) }
            Command(Words.toolbarForward, "]", enabled: page?.pageShown.canGoForward == true) { page?.perform(.forward) }
            // A Site that has wandered is sent back to its home (039), by its name; grey, and
            // with no name to say, when the tab in front is not one.
            Command(
                saying: model?.returnWords ?? Words.sitesReturnSite.string(),
                "h",
                [.command, .shift],
                enabled: model?.tab.away == true
            ) {
                model?.sendHomeTheTabInFront()
            }
            Divider()
            Command(Words.historyOpen, "y", enabled: window != nil) { window?.showHistory() }
        }
    }
#endif

/// The keys that no menu carries, on buttons nobody sees.
///
/// On the Mac the menu bar has every key but one: ⌘= beside ⌘+ for Zoom In, the same key
/// without Shift (a menu item has one key). On an iPad with a keyboard, every key is here.
struct KeysNobodySees: View {
    let window: WindowCommands
    @Environment(\.layoutDirection) private var direction

    var body: some View {
        Group {
            Command(Words.zoomIn, "=", enabled: true) { window.model.zoom(.in) }
            #if os(macOS)
                // From tab to tab (035), as every browser on the Mac has it: ⇧⌘] and ⇧⌘[ beside
                // the menu's ⌃Tab and ⌃⇧Tab; ⌘1 to ⌘8 for the tab at that place; ⌘9 for the last.
                Command(Words.tabsNext, "]", [.command, .shift], enabled: true) { window.model.stepTab(.next) }
                Command(Words.tabsPrevious, "[", [.command, .shift], enabled: true) { window.model.stepTab(.previous) }
                ForEach(1 ..< 9, id: \.self) { place in
                    Command(Words.tabsList, KeyEquivalent(Character("\(place)")), enabled: true) { window.model.showTab(at: place) }
                }
                Command(Words.tabsList, "9", enabled: true) { window.model.stepTab(.last) }
            #endif
            #if !os(macOS)
                Command(Words.tabsNew, "t", enabled: true) { window.model.openTab() }
                Command(Words.toolbarOpenLocation, "l", enabled: true) { window.openLocation() }
                // ⌘O keeps a Preview as a tab (100), on an iPad with a keyboard; Esc closes it
                // by its own button.
                Command(Words.previewKeep, "o", enabled: window.model.preview != nil) { window.model.keepPreview() }
                // ⇧⌘T, as in every browser: the tab that was last closed comes back (033).
                Command(Words.tabsReopen, "t", [.command, .shift], enabled: window.model.canReopenClosedTab) {
                    window.model.reopenClosedTab()
                }
                Command(Words.tabsClose, "w", enabled: true) { window.closeTab() }
                // ⌘D keeps the tab in front as a Site, or lets a Site go (039).
                Command(Words.sitesKeep, "d", enabled: window.model.canKeepOrLetGo) { window.model.keepOrLetGoTheTabInFront() }
                // ⇧⌘H sends a Site that has wandered back to its home (039).
                Command(Words.sitesReturnSite, "h", [.command, .shift], enabled: window.model.tab.away) {
                    window.model.sendHomeTheTabInFront()
                }
                Command(Words.historyOpen, "y", enabled: true) { window.showHistory() }
                // ⌃⌘S puts the tabs down the side, or back along the top (043), in a window
                // that has room for a sidebar.
                Command(Words.layoutSide, "s", [.control, .command], enabled: window.model.hasRoomForSidebar) {
                    window.model.switchLayout()
                }
                // ⌘\ makes a split of the tab in front, or ends the split it is of; ⌥⌘← and
                // ⌥⌘→ make the page on the left or on the right the one in use (094).
                let model = window.model
                let rightToLeft = direction == .rightToLeft
                let left = model.tabBeside(.left, rightToLeft: rightToLeft) != nil
                let right = model.tabBeside(.right, rightToLeft: rightToLeft) != nil
                Command(model.isSplit ? Words.splitClose : Words.splitOpen, "\\", enabled: model.isSplit || model.canOpenSplit) {
                    model.openOrCloseSplit()
                }
                Command(Words.splitLeft, .leftArrow, [.option, .command], enabled: left) {
                    model.usePageBeside(.left, rightToLeft: rightToLeft)
                }
                Command(Words.splitRight, .rightArrow, [.option, .command], enabled: right) {
                    model.usePageBeside(.right, rightToLeft: rightToLeft)
                }
                Command(Words.findOpen, "f", enabled: true) { window.find() }
                Command(Words.findNext, "g", enabled: true) { window.model.findNext() }
                Command(Words.findPrevious, "g", [.command, .shift], enabled: true) { window.model.findPrevious() }
                // Zoom (012): ⌘+, ⌘− and ⌘0, bar or no bar.
                Command(Words.zoomIn, "+", enabled: true) { window.model.zoom(.in) }
                Command(Words.zoomOut, "-", enabled: true) { window.model.zoom(.out) }
                Command(Words.zoomReset, "0", enabled: true) { window.model.zoom(.reset) }
                // ⌘P prints the page the window shows (105), as on a Mac.
                Command(Words.printPrint, "p", enabled: window.model.canPrint) { window.model.printThePage() }
            #endif
        }
        .opacity(0)
        .frame(width: 0, height: 0)
        .accessibilityHidden(true)
    }
}
