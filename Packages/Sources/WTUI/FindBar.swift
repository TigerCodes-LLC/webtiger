// The find bar (010), and the buttons of a window's bars: a browser window's and a Quick
// window's (101) have the same.
import SwiftUI
import WTDesign

/// The find bar (010): a field, what was found, the match before and the next, and Done. What is
/// found, and where, is the engine's, asked through the core.
struct FindBar: View {
    @Bindable var model: BrowserModel
    /// The field has the keyboard.
    var focused: FocusState<Bool>.Binding
    /// The bar takes the keyboard as it opens; a picture of one (004) does not.
    var takesTheKeyboard = true

    var body: some View {
        HStack(spacing: Tokens.Space.s) {
            HStack(spacing: Tokens.Space.xs) {
                Image(systemName: "magnifyingglass")
                    .foregroundStyle(.secondary)
                    .accessibilityHidden(true)
                TextField(text: $model.findText) {
                    Text(Words.findField)
                }
                .textFieldStyle(.plain)
                .focused(focused)
                .autocorrectionDisabled()
                #if os(iOS)
                    .textInputAutocapitalization(.never)
                    .submitLabel(.search)
                #endif
                    // Return goes to the next match, and the keyboard stays in the field.
                    .onSubmit {
                        model.findNext()
                        focused.wrappedValue = true
                    }
                    .accessibilityLabel(Text(Words.findField))
                    .accessibilityIdentifier("find-field")
                    // The field takes the keyboard once it can. In the moment the bar opens it
                    // cannot yet: the system refuses, and the keyboard stays where it was (in a
                    // Quick window, in the page), so what is typed next goes there. So it is
                    // asked for again, a moment at a time, until the field has it.
                    .task {
                        guard takesTheKeyboard else { return }
                        for _ in 0 ..< 50 {
                            focused.wrappedValue = true
                            if focused.wrappedValue {
                                return
                            }
                            do {
                                try await Task.sleep(for: .milliseconds(20))
                            } catch {
                                return
                            }
                        }
                    }
                outcome
            }
            .padding(.horizontal, Tokens.Space.s)
            .padding(.vertical, Tokens.Space.xs)
            .frame(minHeight: Tokens.Size.fieldHeight)
            .background(Tokens.Palette.fieldFill, in: RoundedRectangle(cornerRadius: Tokens.Radius.field))
            ToolbarButton(title: Words.findPrevious, symbol: "chevron.up", identifier: "find-previous", enabled: !model.findText.isEmpty) {
                model.findPrevious()
            }
            ToolbarButton(title: Words.findNext, symbol: "chevron.down", identifier: "find-next", enabled: !model.findText.isEmpty) {
                model.findNext()
            }
            Button {
                model.closeFind()
            } label: {
                Text(Words.findDone)
            }
            // Neutral, as every button with words is (F14).
            .buttonStyle(.bordered)
            .tint(.primary)
            .keyboardShortcut(.cancelAction)
            .accessibilityIdentifier("find-done")
        }
        .padding(.horizontal, Tokens.Space.m)
        .frame(minHeight: Tokens.Size.toolbarHeight)
    }

    /// What was found, in words: how many where the engine counts, and that there is none.
    @ViewBuilder private var outcome: some View {
        switch model.findOutcome {
        case .nothing:
            EmptyView()
        case .notFound:
            Text(Words.findNone)
                .lineLimit(1)
                .fixedSize()
                .accessibilityIdentifier("find-outcome")
        case let .match(current, total):
            Text(Words.findCount.filled(current, total))
                .monospacedDigit()
                .lineLimit(1)
                .fixedSize()
                .accessibilityIdentifier("find-outcome")
        }
    }
}

/// A button of a window's bar: a symbol, named for those who cannot see it, as wide and as tall
/// as a press needs.
struct ToolbarButton: View {
    let title: Word
    let symbol: String
    let identifier: String
    let enabled: Bool
    let action: () -> Void

    var body: some View {
        Button(action: action) {
            Label { Text(title) } icon: { Image(systemName: symbol) }
                .labelStyle(.iconOnly)
                .frame(minWidth: BrowserWindowView.hitSize, minHeight: BrowserWindowView.hitSize)
                .contentShape(Rectangle())
        }
        .buttonStyle(.borderless)
        .disabled(!enabled)
        .accessibilityIdentifier(identifier)
    }
}
