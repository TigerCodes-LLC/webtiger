// A tab dragged to a side of the window (095), the views' part: while a tab of this window's row
// is held over the place for pages, a band along either side of it takes the tab, and is drawn
// faintly over the page under it, where the tab will go. Which tabs are taken, which band a
// point is in, and what the core is asked, are the model's.
//
// A drag is heard over the place by a view of the system's laid over it all, and not by the
// window's own drop places: a web view under the pointer hears a drag before them, as the system
// hands a thing of the row on as a file to come, which a web view takes; and the window's drop
// places hear nothing over a view of the system's (found by test, 095 §8). The view listens only
// while a drag of the row goes on, and takes no press, ever.
//
// On a Mac, where a tab is dragged (045 §5b). On a touch screen nothing is dragged yet, and this
// does nothing.
#if os(macOS)
    import AppKit
#endif
import SwiftUI
import WTDesign

extension View {
    /// The view is the place for pages: a tab of the row let go along either side of it is put
    /// beside the pages.
    @ViewBuilder
    func takesTabsAtItsSides(in model: BrowserModel) -> some View {
        #if os(macOS)
            modifier(SideBands(model: model))
        #else
            self
        #endif
    }
}

#if os(macOS)
    private struct SideBands: ViewModifier {
        let model: BrowserModel
        @Environment(\.layoutDirection) private var direction
        /// The band a tab held over the pages would be let go in; none while none is.
        @State private var band: PageSide?

        /// How strongly a band is drawn over the page under it: a mark, which the page is read
        /// through.
        static let faint = 0.18

        /// The tab a drag holds, as far as is known while it goes on, when it is of this window's
        /// row and would be put beside the pages.
        private var taken: UInt64? {
            guard let held = RowDragging.held, held.window == model.windowID, case let .tab(tabID) = held.item,
                  model.canPutBeside(tabID) else { return nil }
            return tabID
        }

        func body(content: Content) -> some View {
            let rightToLeft = direction == .rightToLeft
            let dragged = RowDragging.drag.goesOn
            content
                .overlay {
                    SideListener(listens: dragged) { x in
                        // Held at a point, from the place's left; or gone from over it.
                        band = x.flatMap { taken == nil ? nil : model.band(at: $0) }
                        return band != nil
                    } letGo: { x in
                        band = nil
                        guard let tabID = taken, let side = model.band(at: x) else { return false }
                        model.putBeside(tabID, at: side, rightToLeft: rightToLeft)
                        return true
                    }
                    .allowsHitTesting(false)
                    .accessibilityHidden(true)
                }
                // On its side as drawn: a view's leading edge is its right where the language
                // reads from the right.
                .overlay(alignment: (band == .left) != rightToLeft ? .leading : .trailing) {
                    if dragged, band != nil {
                        Tokens.Palette.accent.opacity(Self.faint)
                            .frame(width: model.widthForPages / 4)
                            .allowsHitTesting(false)
                            .accessibilityHidden(true)
                    }
                }
        }
    }

    /// The view of the system's that hears a drag over the place for pages.
    private struct SideListener: NSViewRepresentable {
        /// A drag of the row goes on: the view listens.
        let listens: Bool
        /// A drag is held at a point, from the place's left, or has gone (nil): whether a band
        /// takes it there.
        let held: (CGFloat?) -> Bool
        /// A drag is let go at a point: whether it was taken.
        let letGo: (CGFloat) -> Bool

        func makeNSView(context _: Context) -> SideListenerView {
            SideListenerView()
        }

        func updateNSView(_ view: SideListenerView, context _: Context) {
            view.held = held
            view.letGo = letGo
            view.listen(listens)
        }
    }

    final class SideListenerView: NSView {
        var held: ((CGFloat?) -> Bool)?
        var letGo: ((CGFloat) -> Bool)?

        /// The kinds a thing of the row is handed on as: this app's own, and the file to come
        /// that the system makes of it.
        private static let kinds = [NSPasteboard.PasteboardType(RowDragging.kind.identifier)]
            + NSFilePromiseReceiver.readableDraggedTypes.map { NSPasteboard.PasteboardType($0) }

        /// Listens while a drag of the row goes on, and at no other time: a file another app
        /// hands on, let go over a page, is the page's.
        func listen(_ listens: Bool) {
            if listens, registeredDraggedTypes.isEmpty {
                registerForDraggedTypes(Self.kinds)
            } else if !listens, !registeredDraggedTypes.isEmpty {
                unregisterDraggedTypes()
            }
        }

        /// No press is this view's: what is under it has them all.
        override func hitTest(_: NSPoint) -> NSView? {
            nil
        }

        override func isAccessibilityElement() -> Bool {
            false
        }

        /// A drag of this app's, while a drag of the row goes on.
        private func ours(_ drag: any NSDraggingInfo) -> Bool {
            drag.draggingSource != nil && RowDragging.drag.goesOn
        }

        /// Where a drag is, from this view's left, which is the place's.
        private func place(of drag: any NSDraggingInfo) -> CGFloat {
            convert(drag.draggingLocation, from: nil).x
        }

        private func heldOver(_ drag: any NSDraggingInfo) -> NSDragOperation {
            guard ours(drag), held?(place(of: drag)) == true else { return [] }
            return .move
        }

        override func draggingEntered(_ sender: any NSDraggingInfo) -> NSDragOperation {
            heldOver(sender)
        }

        override func draggingUpdated(_ sender: any NSDraggingInfo) -> NSDragOperation {
            heldOver(sender)
        }

        override func draggingExited(_: (any NSDraggingInfo)?) {
            _ = held?(nil)
        }

        override func prepareForDragOperation(_ sender: any NSDraggingInfo) -> Bool {
            heldOver(sender) == .move
        }

        override func performDragOperation(_ sender: any NSDraggingInfo) -> Bool {
            ours(sender) && letGo?(place(of: sender)) == true
        }
    }
#endif
