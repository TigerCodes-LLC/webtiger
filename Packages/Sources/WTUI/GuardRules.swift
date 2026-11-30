// The page of your rules (079), drawn: a person's own rules for Guard as one text, to read
// and to change; "Save", which puts the whole text in the old one's place; and what the core
// says of the rules that are saved. Nothing is decided here.
//
// The field is the system's own many-line text view, told to correct, complete and substitute
// nothing: a rule is not prose, and a quotation mark made curly, or two hyphens made a dash,
// is another rule.
import SwiftUI
import WTCoreClient
import WTDesign

/// The page with a model of its own: what the core says the rules are is asked when it opens.
struct GuardRulesPage: View {
    @State private var model: GuardRulesModel
    let done: () -> Void

    init(core: any CoreClient, done: @escaping () -> Void) {
        _model = State(initialValue: GuardRulesModel(core: core))
        self.done = done
    }

    var body: some View {
        GuardRulesView(model: model, done: done)
            .task { model.reload() }
        #if !os(macOS)
            // What was typed and not saved is not swiped away: "Cancel" says what it does.
            .interactiveDismissDisabled(model.hasChanges)
        #endif
    }
}

/// The page: what a rule is, the rules, what the core says of them, and the buttons.
struct GuardRulesView: View {
    @Bindable var model: GuardRulesModel
    let done: () -> Void
    @Environment(\.locale) private var locale

    /// How tall the field is: room for a dozen rules, which scroll within it. The page
    /// scrolls around it, so that its buttons can be reached with a keyboard on the screen
    /// and with text at its largest.
    private static let fieldHeight: CGFloat = 240

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: Tokens.Space.m) {
                Text(Words.rulesTitle)
                    .font(.title2.weight(.semibold))
                    .accessibilityAddTraits(.isHeader)
                VStack(alignment: .leading, spacing: Tokens.Space.xs) {
                    Text(Words.rulesAbout)
                    Text(Words.rulesExample)
                        .font(.callout)
                    Text(Words.rulesExampleHides)
                        .font(.callout)
                }
                .fixedSize(horizontal: false, vertical: true)
                RulesField(text: $model.text, label: Words.rulesField.string(locale))
                    .frame(height: Self.fieldHeight)
                    .background(Tokens.Palette.fieldFill, in: RoundedRectangle(cornerRadius: Tokens.Radius.field))
                said
                buttons
                Text(Words.rulesSaves)
                    .font(.callout)
                    .fixedSize(horizontal: false, vertical: true)
            }
            .padding(Tokens.Space.xl)
            .frame(maxWidth: 640, alignment: .leading)
        }
        #if !os(macOS)
        .scrollDismissesKeyboard(.interactively)
        #endif
        // A container of its own for assistive services: named without its name being given
        // to everything in it.
        .accessibilityElement(children: .contain)
        .accessibilityIdentifier("rules-page")
    }

    /// What the core says of the rules that are saved, and why a text was not.
    @ViewBuilder private var said: some View {
        if model.saysCounts {
            VStack(alignment: .leading, spacing: 0) {
                Text(verbatim: Words.rulesInForce.filled(Int(model.inForce), locale: locale))
                    .accessibilityIdentifier("rules-in-force")
                if model.unused > 0 {
                    Text(verbatim: Words.rulesUnused.filled(Int(model.unused), locale: locale))
                        .accessibilityIdentifier("rules-unused")
                }
            }
            .fixedSize(horizontal: false, vertical: true)
        }
        if let refusal = model.refusal {
            Text(verbatim: GuardRulesModel.words(for: refusal))
                .fixedSize(horizontal: false, vertical: true)
                .accessibilityIdentifier("rules-refusal")
        }
    }

    /// "Done", which is "Cancel" while something is not saved; and "Save".
    private var buttons: some View {
        HStack(spacing: Tokens.Space.m) {
            Button(action: done) {
                Text(model.hasChanges ? Words.rulesCancel : Words.rulesDone)
                    .frame(minHeight: BrowserWindowView.hitSize)
            }
            .buttonStyle(.bordered)
            .tint(.primary)
            .keyboardShortcut(.cancelAction)
            .accessibilityIdentifier("rules-done")
            Button { model.save() } label: {
                // The one that does something stands out by its weight, as elsewhere.
                Text(Words.rulesSave)
                    .fontWeight(.semibold)
                    .frame(minHeight: BrowserWindowView.hitSize)
            }
            .buttonStyle(.bordered)
            .tint(.primary)
            .disabled(!model.canSave)
            .accessibilityIdentifier("rules-save")
        }
    }
}

#if os(macOS)
    /// The field that holds the rules: AppKit's text view, plain, in letters of one width,
    /// with everything that changes what is typed turned off.
    private struct RulesField: NSViewRepresentable {
        @Binding var text: String
        let label: String

        func makeCoordinator() -> Coordinator {
            Coordinator(text: $text)
        }

        func makeNSView(context: Context) -> NSScrollView {
            let scroll = NSTextView.scrollableTextView()
            scroll.drawsBackground = false
            guard let view = scroll.documentView as? NSTextView else { return scroll }
            view.delegate = context.coordinator
            view.isRichText = false
            view.allowsUndo = true
            view.drawsBackground = false
            view.font = .monospacedSystemFont(ofSize: NSFont.systemFontSize, weight: .regular)
            view.textContainerInset = NSSize(width: Tokens.Space.xs, height: Tokens.Space.s)
            // A rule is not prose: nothing is substituted, corrected or completed.
            view.isAutomaticQuoteSubstitutionEnabled = false
            view.isAutomaticDashSubstitutionEnabled = false
            view.isAutomaticTextReplacementEnabled = false
            view.isAutomaticSpellingCorrectionEnabled = false
            view.isAutomaticTextCompletionEnabled = false
            view.isAutomaticLinkDetectionEnabled = false
            view.isAutomaticDataDetectionEnabled = false
            view.isContinuousSpellCheckingEnabled = false
            view.isGrammarCheckingEnabled = false
            view.setAccessibilityIdentifier("rules-text")
            view.setAccessibilityLabel(label)
            view.string = text
            return scroll
        }

        func updateNSView(_ scroll: NSScrollView, context _: Context) {
            guard let view = scroll.documentView as? NSTextView, view.string != text else { return }
            view.string = text
        }

        @MainActor
        final class Coordinator: NSObject, NSTextViewDelegate {
            private let text: Binding<String>

            init(text: Binding<String>) {
                self.text = text
            }

            func textDidChange(_ notification: Notification) {
                guard let view = notification.object as? NSTextView else { return }
                text.wrappedValue = view.string
            }
        }
    }
#else
    /// The field that holds the rules: UIKit's text view, plain, in letters of one width,
    /// with everything that changes what is typed turned off.
    private struct RulesField: UIViewRepresentable {
        @Binding var text: String
        let label: String

        func makeCoordinator() -> Coordinator {
            Coordinator(text: $text)
        }

        func makeUIView(context: Context) -> UITextView {
            let view = UITextView()
            view.delegate = context.coordinator
            view.backgroundColor = .clear
            let size = UIFont.preferredFont(forTextStyle: .body).pointSize
            let plain = UIFont.monospacedSystemFont(ofSize: size, weight: .regular)
            view.font = UIFontMetrics(forTextStyle: .body).scaledFont(for: plain)
            view.adjustsFontForContentSizeCategory = true
            let (side, end) = (Tokens.Space.xs, Tokens.Space.s)
            view.textContainerInset = UIEdgeInsets(top: end, left: side, bottom: end, right: side)
            // A rule is not prose: nothing is substituted, corrected or completed.
            view.autocorrectionType = .no
            view.autocapitalizationType = .none
            view.spellCheckingType = .no
            view.smartQuotesType = .no
            view.smartDashesType = .no
            view.smartInsertDeleteType = .no
            view.inlinePredictionType = .no
            view.accessibilityIdentifier = "rules-text"
            view.accessibilityLabel = label
            view.text = text
            return view
        }

        func updateUIView(_ view: UITextView, context _: Context) {
            guard view.text != text else { return }
            view.text = text
        }

        @MainActor
        final class Coordinator: NSObject, UITextViewDelegate {
            private let text: Binding<String>

            init(text: Binding<String>) {
                self.text = text
            }

            func textViewDidChange(_ view: UITextView) {
                text.wrappedValue = view.text
            }
        }
    }
#endif
