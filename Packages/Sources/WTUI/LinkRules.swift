// The page of link rules (087 §3.6), drawn: the rules, each as a sentence, with "Remove";
// and a rule to add: what to look for, how, and which Space. Nothing is decided here: every
// press is a request, and the page shows what the core then says.
import SwiftUI
import WTContract
import WTCoreClient
import WTDesign

/// The page with a model of its own: what the core says the rules and the Spaces are is
/// asked when it opens.
struct LinkRulesPage: View {
    @State private var model: LinkRulesModel
    let done: () -> Void

    init(core: any CoreClient, shown: UInt64, done: @escaping () -> Void) {
        _model = State(initialValue: LinkRulesModel(core: core, shown: shown))
        self.done = done
    }

    var body: some View {
        LinkRulesView(model: model, done: done)
            .task { model.reload() }
            .onDisappear { model.stop() }
    }
}

/// The page over the window, for as long as the window's model asks for it.
struct LinkRulesSheet: ViewModifier {
    let model: BrowserModel

    func body(content: Content) -> some View {
        content.sheet(isPresented: Binding(get: { model.asksForLinkRules }, set: { shown in
            if !shown {
                model.closeLinkRules()
            }
        })) {
            LinkRulesPage(core: model.session.core, shown: model.spaceID) { model.closeLinkRules() }
            #if os(macOS)
                .frame(minWidth: 480, idealWidth: 560, minHeight: 420)
            #endif
        }
    }
}

/// The page: what a rule is for, a rule to add, the rules, and "Done".
struct LinkRulesView: View {
    @Bindable var model: LinkRulesModel
    let done: () -> Void
    @Environment(\.locale) private var locale

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: Tokens.Space.m) {
                Text(Words.linksTitle)
                    .font(.title2.weight(.semibold))
                    .accessibilityAddTraits(.isHeader)
                Text(Words.linksAbout)
                    .fixedSize(horizontal: false, vertical: true)
                adding
                listed
                Button(action: done) {
                    Text(Words.linksDone)
                        .frame(minHeight: BrowserWindowView.hitSize)
                }
                .buttonStyle(.bordered)
                .tint(.primary)
                .keyboardShortcut(.cancelAction)
                .accessibilityIdentifier("links-done")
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
        .accessibilityIdentifier("links-page")
    }

    /// A rule to add: the field, how it is to look, the Space, "Add Rule", and why a rule
    /// was not taken.
    private var adding: some View {
        VStack(alignment: .leading, spacing: Tokens.Space.s) {
            // What a rule looks for is not prose: nothing in it is corrected, completed or
            // begun with a capital.
            TextField(text: $model.pattern) {
                Text(Words.linksPattern)
            }
            .textFieldStyle(.plain)
            .autocorrectionDisabled()
            #if !os(macOS)
                .textInputAutocapitalization(.never)
                .keyboardType(.URL)
            #endif
                .onSubmit { model.add() }
                .accessibilityLabel(Text(Words.linksPattern))
                .accessibilityIdentifier("links-pattern")
                .padding(.horizontal, Tokens.Space.m)
                .frame(minHeight: Tokens.Size.fieldHeight)
                .background(Tokens.Palette.fieldFill, in: RoundedRectangle(cornerRadius: Tokens.Radius.field))
            heading(Words.linksHow)
            choice(Words.linksHowContains.string(locale), chosen: model.how == .contains, "links-how-contains") { model.how = .contains }
            choice(Words.linksHowIs.string(locale), chosen: model.how == .is, "links-how-is") { model.how = .is }
            heading(Words.linksSpace)
            ForEach(model.spaces, id: \.spaceID) { space in
                choice(SpaceName.shown(space.name, locale: locale), chosen: model.space == space.spaceID, "links-space-\(space.spaceID)") {
                    model.space = space.spaceID
                }
            }
            Button { model.add() } label: {
                Text(Words.linksAdd)
                    .fontWeight(.semibold)
                    .frame(minHeight: BrowserWindowView.hitSize)
            }
            .buttonStyle(.bordered)
            .tint(.primary)
            .disabled(!model.canAdd)
            .accessibilityIdentifier("links-add")
            if let refusal = model.refusal {
                Text(verbatim: LinkRulesModel.words(for: refusal, locale))
                    .fixedSize(horizontal: false, vertical: true)
                    .accessibilityIdentifier("links-refusal")
            }
        }
    }

    /// The words over a choice.
    private func heading(_ words: Word) -> some View {
        Text(words)
            .font(.headline)
            .accessibilityAddTraits(.isHeader)
    }

    /// One of the things to choose among, a row to press, as a Space's time is chosen
    /// (049): the one chosen is marked, and said to be selected.
    private func choice(_ words: String, chosen: Bool, _ identifier: String, choose: @escaping () -> Void) -> some View {
        Button(action: choose) {
            HStack(alignment: .firstTextBaseline, spacing: Tokens.Space.s) {
                Image(systemName: chosen ? "largecircle.fill.circle" : "circle")
                    .accessibilityHidden(true)
                Text(verbatim: words)
                    .fixedSize(horizontal: false, vertical: true)
            }
            .frame(maxWidth: .infinity, minHeight: BrowserWindowView.hitSize, alignment: .leading)
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .accessibilityAddTraits(chosen ? .isSelected : [])
        .accessibilityIdentifier(identifier)
    }

    /// The rules, in the order they are tried; or that there are none. Nothing until the
    /// core has answered.
    @ViewBuilder private var listed: some View {
        if model.saysNone {
            Text(Words.linksNone)
                .accessibilityIdentifier("links-none")
        } else {
            let rows = model.rows
            if !rows.isEmpty {
                VStack(alignment: .leading, spacing: Tokens.Space.m) {
                    ForEach(rows, id: \.id) { row in
                        Divider()
                        said(row)
                    }
                    Divider()
                }
            }
        }
    }

    /// One rule: its sentence, on as many lines as it takes, and "Remove".
    private func said(_ row: LinkRuleRow) -> some View {
        VStack(alignment: .leading, spacing: Tokens.Space.xs) {
            Text(verbatim: LinkRulesModel.sentence(row, locale))
                .fixedSize(horizontal: false, vertical: true)
                .accessibilityIdentifier("link-rule")
            Button { model.remove(row.id) } label: {
                Text(Words.linksRemove)
                    .frame(minHeight: BrowserWindowView.hitSize)
            }
            .buttonStyle(.bordered)
            .tint(.primary)
            .accessibilityLabel(Text(verbatim: Words.linksRemoveNamed.filled(row.pattern, locale: locale)))
            .accessibilityIdentifier("link-remove")
        }
    }
}
