// What cannot be undone of a Space (088 §3.7, 089 §3.6), the page's part: the two presses on
// the page that edits the Space the window shows, "Clear Data…" and "Delete Space…", and the
// question each asks before anything goes. What goes is the core's to do; the words say it,
// from what the core listed of whose logins the Space has. Over them, the Space's place in
// the list and the two presses that move it (091): those are in SpaceOrdering.swift.
import SwiftUI
import WTContract

/// What the presses under the page's own buttons ask for: the two that cannot be undone,
/// once the person has said yes; and a place in the list, at once.
struct SpaceEnds {
    /// What the Space's pages kept is to be cleared (089).
    var clear: () -> Void = {}
    /// The Space is to be deleted (088).
    var delete: () -> Void = {}
    /// The Space is to be moved a place in the list (091): towards its start, or its end.
    var move: (WTRowStep) -> Void = { _ in }
}

/// The presses under the buttons of the page that edits a Space: its place in the list, and
/// the two that cannot be undone, each where the page offers it.
struct SpaceEndings: View {
    /// The Space the window shows.
    let shown: WTSpaceSummary
    /// The Spaces as the core listed them.
    let spaces: [WTSpaceSummary]
    let ends: SpaceEnds

    @Environment(\.locale) private var locale

    var body: some View {
        let name = SpaceName.shown(shown.name, locale: locale)
        if let place = SpaceOrdering.place(of: shown.spaceID, among: spaces) {
            SpaceOrdering(place: place, move: ends.move)
        }
        if let shares = SpaceClearing.offer(for: shown.spaceID, among: spaces) {
            SpaceClearing(name: name, sharesLogins: shares, clear: ends.clear)
        }
        if let shares = SpaceDeleting.offer(for: shown.spaceID, among: spaces) {
            SpaceDeleting(name: name, sharesLogins: shares, delete: ends.delete)
        }
    }
}

/// A press that asks before it does what cannot be undone: its words, the question, what the
/// question says goes, and the two choices. `named` is the press's name for tests, and its
/// question's choices are named by it too.
struct SpaceAsking: View {
    let press: Word
    let title: String
    let detail: Word
    let confirm: Word
    let cancel: Word
    let named: String
    /// The person said yes.
    let act: () -> Void

    @State private var asking = false

    var body: some View {
        Button {
            asking = true
        } label: {
            Text(press)
                .frame(minHeight: BrowserWindowView.hitSize)
        }
        // Neutral, as every button with words is (F14).
        .buttonStyle(.bordered)
        .tint(.primary)
        .accessibilityIdentifier(named)
        .confirmationDialog(Text(verbatim: title), isPresented: $asking, titleVisibility: .visible) {
            Button(role: .destructive, action: act) {
                Text(confirm)
            }
            .accessibilityIdentifier(named + "-confirm")
            Button(role: .cancel) {} label: {
                Text(cancel)
            }
            .accessibilityIdentifier(named + "-cancel")
        } message: {
            Text(detail)
        }
    }
}

/// "Clear Data…" and its question (089). It cannot be undone, and the question says so.
struct SpaceClearing: View {
    /// The Space's name, as it is shown.
    let name: String
    /// Other Spaces have its logins: they are cleared with it, and the question says so.
    let sharesLogins: Bool
    /// The person said yes.
    let clear: () -> Void

    @Environment(\.locale) private var locale

    /// Whether the page offers to clear the data of the Space `shown`, from the Spaces the
    /// core listed, and, where it does, whether other Spaces have that Space's logins. For
    /// the only Space too; nothing for one the list does not have.
    static func offer(for shown: UInt64, among spaces: [WTSpaceSummary]) -> Bool? {
        guard let space = spaces.first(where: { $0.spaceID == shown }) else { return nil }
        return spaces.contains { $0.logins == space.logins && $0.spaceID != shown }
    }

    /// What the question says goes: this Space's, or this Space's and those of the Spaces
    /// that share its logins.
    static func detail(sharesLogins: Bool) -> Word {
        sharesLogins ? Words.spaceClearDetailShared : Words.spaceClearDetail
    }

    var body: some View {
        SpaceAsking(
            press: Words.spaceClear, title: Words.spaceClearTitle.filled(name, locale: locale),
            detail: Self.detail(sharesLogins: sharesLogins), confirm: Words.spaceClearConfirm, cancel: Words.spaceClearCancel,
            named: "space-clear", act: clear
        )
    }
}

/// "Delete Space…" and its question (088). It cannot be undone, and the question says so.
struct SpaceDeleting: View {
    /// The Space's name, as it is shown.
    let name: String
    /// Another Space has its logins: they stay, and the question says so.
    let sharesLogins: Bool
    /// The person said yes.
    let delete: () -> Void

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
        SpaceAsking(
            press: Words.spaceDelete, title: Words.spaceDeleteTitle.filled(name, locale: locale),
            detail: Self.detail(sharesLogins: sharesLogins), confirm: Words.spaceDeleteConfirm, cancel: Words.spaceDeleteCancel,
            named: "space-delete", act: delete
        )
    }
}
