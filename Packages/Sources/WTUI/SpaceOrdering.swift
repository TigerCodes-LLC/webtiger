// The Spaces in another order (091), the page's part: on the page that edits the Space the
// window shows, where the Space is in the list, and two presses that move it a place, each
// grey where it has nowhere to go. Which Space is beside which is the core's order, as it
// listed the Spaces; the moving is the core's.
import SwiftUI
import WTContract
import WTDesign

/// Where a Space is in the list of Spaces.
struct SpacePlace: Equatable {
    /// Its place, counted from one.
    let place: Int
    /// How many Spaces there are.
    let count: Int

    /// It has a Space before it to change places with.
    var canGoUp: Bool {
        place > 1
    }

    /// It has a Space after it to change places with.
    var canGoDown: Bool {
        place < count
    }
}

/// A Space's place, and the two presses that move it.
struct SpaceOrdering: View {
    let place: SpacePlace
    /// A press: towards the list's start, or towards its end.
    let move: (WTRowStep) -> Void

    @Environment(\.locale) private var locale

    var body: some View {
        VStack(alignment: .leading, spacing: Tokens.Space.s) {
            Text(verbatim: Words.spaceOrderPlace.filled(place.place, place.count, locale: locale))
                .fixedSize(horizontal: false, vertical: true)
                .accessibilityIdentifier("space-order-place")
            HStack(spacing: Tokens.Space.m) {
                press(Words.spaceOrderUp, named: "space-order-up", can: place.canGoUp) { move(.back) }
                press(Words.spaceOrderDown, named: "space-order-down", can: place.canGoDown) { move(.forward) }
            }
        }
    }

    private func press(_ words: Word, named: String, can: Bool, act: @escaping () -> Void) -> some View {
        Button(action: act) {
            Text(words)
                .frame(minHeight: BrowserWindowView.hitSize)
        }
        // Neutral, as every button with words is (F14).
        .buttonStyle(.bordered)
        .tint(.primary)
        .disabled(!can)
        .accessibilityIdentifier(named)
    }

    /// The place of the Space `id` among the Spaces the core listed. None for a Space the
    /// list has not; and none for the only Space there is, which has no order to be in.
    static func place(of id: UInt64, among spaces: [WTSpaceSummary]) -> SpacePlace? {
        guard spaces.count > 1, let index = spaces.firstIndex(where: { $0.spaceID == id }) else { return nil }
        return SpacePlace(place: index + 1, count: spaces.count)
    }
}
