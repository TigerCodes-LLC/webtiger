// Deleting a Space (088 §3.7), the page's part: the press that asks, on the page that edits the
// Space the window shows, and the question that is asked before anything goes. What goes is
// the core's to do; the words say it, from what the core listed of whose logins the Space has.
import SwiftUI
import WTContract

/// "Delete Space…" and its question. It cannot be undone, and the question says so.
struct SpaceDeleting: View {
    /// The Space's name, as it is shown.
    let name: String
    /// Another Space has its logins: they stay, and the question says so.
    let sharesLogins: Bool
    /// The person said yes.
    let delete: () -> Void

    @State private var asking = false
    @Environment(\.locale) private var locale

    /// Whether the page offers to delete the Space `shown`, from the Spaces the core listed,
    /// and, where it does, whether another Space has that Space's logins. Nothing for the
    /// only Space there is, and nothing for one the list does not have.
    static func offer(for shown: UInt64, among spaces: [WTSpaceSummary]) -> Bool? {
        guard spaces.count > 1, let space = spaces.first(where: { $0.spaceID == shown }) else { return nil }
        return spaces.contains { $0.logins == space.logins && $0.spaceID != shown }
    }

    /// What the question says goes: with the Space's logins, or without them.
    static func detail(sharesLogins: Bool) -> Word {
        sharesLogins ? Words.spaceDeleteDetailShared : Words.spaceDeleteDetail
    }

    var body: some View {
        Button {
            asking = true
        } label: {
            Text(Words.spaceDelete)
                .frame(minHeight: BrowserWindowView.hitSize)
        }
        // Neutral, as every button with words is (F14).
        .buttonStyle(.bordered)
        .tint(.primary)
        .accessibilityIdentifier("space-delete")
        .confirmationDialog(
            Text(verbatim: Words.spaceDeleteTitle.filled(name, locale: locale)),
            isPresented: $asking,
            titleVisibility: .visible
        ) {
            Button(role: .destructive, action: delete) {
                Text(Words.spaceDeleteConfirm)
            }
            .accessibilityIdentifier("space-delete-confirm")
            Button(role: .cancel) {} label: {
                Text(Words.spaceDeleteCancel)
            }
            .accessibilityIdentifier("space-delete-cancel")
        } message: {
            Text(Self.detail(sharesLogins: sharesLogins))
        }
    }
}
