// The page of lists (081 §3.5), drawn: the lists of rules a person added to Guard, each with
// what the core says of it; a field for another's address; and "Update Now". Nothing is
// decided here: every press is a request, and the page shows what the core then says.
import SwiftUI
import WTContract
import WTCoreClient
import WTDesign

/// The page with a model of its own: what the core says the lists are is asked when it opens,
/// and again while one of them is being fetched.
struct GuardListsPage: View {
    @State private var model: GuardListsModel
    let done: () -> Void

    init(core: any CoreClient, done: @escaping () -> Void) {
        _model = State(initialValue: GuardListsModel(core: core))
        self.done = done
    }

    var body: some View {
        GuardListsView(model: model, done: done)
            .task { model.reload() }
            .onDisappear { model.stop() }
    }
}

/// The page: what a list is, the field, the lists, and the buttons.
struct GuardListsView: View {
    @Bindable var model: GuardListsModel
    let done: () -> Void
    @Environment(\.locale) private var locale
    @Environment(\.calendar) private var calendar
    @Environment(\.timeZone) private var timeZone

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: Tokens.Space.m) {
                Text(Words.listsTitle)
                    .font(.title2.weight(.semibold))
                    .accessibilityAddTraits(.isHeader)
                Text(Words.listsAbout)
                    .fixedSize(horizontal: false, vertical: true)
                adding
                listed
                buttons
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
        .accessibilityIdentifier("lists-page")
    }

    /// The field for an address, "Add", and why an address was not taken.
    private var adding: some View {
        VStack(alignment: .leading, spacing: Tokens.Space.xs) {
            HStack(spacing: Tokens.Space.s) {
                // An address is not prose: nothing in it is corrected, completed or begun
                // with a capital.
                TextField(text: $model.address) {
                    Text(Words.listsAddress)
                }
                .textFieldStyle(.plain)
                .autocorrectionDisabled()
                #if !os(macOS)
                    .textInputAutocapitalization(.never)
                    .keyboardType(.URL)
                    .textContentType(.URL)
                #endif
                    .onSubmit { model.add() }
                    .accessibilityLabel(Text(Words.listsAddress))
                    .accessibilityIdentifier("lists-address")
                    .padding(.horizontal, Tokens.Space.m)
                    .frame(minHeight: Tokens.Size.fieldHeight)
                    .background(Tokens.Palette.fieldFill, in: RoundedRectangle(cornerRadius: Tokens.Radius.field))
                Button { model.add() } label: {
                    Text(Words.listsAdd)
                        .fontWeight(.semibold)
                        .frame(minHeight: BrowserWindowView.hitSize)
                }
                .buttonStyle(.bordered)
                .tint(.primary)
                .disabled(!model.canAdd)
                .accessibilityIdentifier("lists-add")
            }
            if let refusal = model.refusal {
                Text(verbatim: GuardListsModel.words(for: refusal, else: Words.errorGuardListNotAdded, locale))
                    .fixedSize(horizontal: false, vertical: true)
                    .accessibilityIdentifier("lists-refusal")
            }
        }
    }

    /// The lists, in the order they were added; or that there are none. Nothing until the
    /// core has answered.
    @ViewBuilder private var listed: some View {
        if model.saysNone {
            Text(Words.listsNone)
                .accessibilityIdentifier("lists-none")
        } else if !model.lists.isEmpty {
            VStack(alignment: .leading, spacing: Tokens.Space.m) {
                ForEach(model.lists, id: \.id) { list in
                    Divider()
                    row(list)
                }
                Divider()
            }
        }
    }

    /// One list: its name and its switch on a line; and under them its address, what the
    /// core says of it, and "Remove".
    private func row(_ list: WTGuardList) -> some View {
        VStack(alignment: .leading, spacing: Tokens.Space.xs) {
            // The switch at the row's far edge on every system, under the one above it: a
            // Mac would put it straight after the name.
            HStack(spacing: Tokens.Space.m) {
                Text(verbatim: list.name)
                    .fontWeight(.semibold)
                    .fixedSize(horizontal: false, vertical: true)
                    .accessibilityIdentifier("list-name")
                Spacer(minLength: 0)
                Toggle(isOn: Binding(get: { list.on }, set: { model.turn(list.id, on: $0) })) {
                    Text(verbatim: Words.listsOn.filled(list.name, locale: locale))
                }
                .labelsHidden()
                .toggleStyle(.switch)
                .accessibilityIdentifier("list-on")
            }
            // The whole address, on as many lines as it takes: nothing of it is left out, at
            // any size of text.
            Text(verbatim: list.address)
                .font(.callout)
                .fixedSize(horizontal: false, vertical: true)
                .accessibilityIdentifier("list-address")
            says(list)
            Button { model.remove(list.id) } label: {
                Text(Words.listsRemove)
                    .frame(minHeight: BrowserWindowView.hitSize)
            }
            .buttonStyle(.bordered)
            .tint(.primary)
            .accessibilityLabel(Text(verbatim: Words.listsRemoveNamed.filled(list.name, locale: locale)))
            .accessibilityIdentifier("list-remove")
        }
    }

    /// What the page says of a list (the model's to say what, and in what order): each a
    /// line of its own, as the page of rules says its counts.
    private func says(_ list: WTGuardList) -> some View {
        VStack(alignment: .leading, spacing: 0) {
            ForEach(GuardListsModel.lines(of: list), id: \.self) { line in
                said(line)
            }
        }
        .font(.callout)
        .fixedSize(horizontal: false, vertical: true)
    }

    @ViewBuilder private func said(_ line: ListLine) -> some View {
        switch line {
        case .fetching:
            Text(Words.listsFetching)
                .accessibilityIdentifier("list-fetching")
        case let .failed(code):
            Text(verbatim: GuardListsModel.words(for: code, else: Words.errorGuardListFailed, locale))
                .accessibilityIdentifier("list-error")
        case let .inForce(count):
            Text(verbatim: Words.rulesInForce.filled(Int(count), locale: locale))
                .accessibilityIdentifier("list-in-force")
        case let .unused(count):
            Text(verbatim: Words.rulesUnused.filled(Int(count), locale: locale))
                .accessibilityIdentifier("list-unused")
        case let .fetched(when):
            Text(verbatim: Words.listsFetched.filled(date(when), locale: locale))
                .accessibilityIdentifier("list-fetched")
        case .never:
            Text(Words.listsNever)
                .accessibilityIdentifier("list-never")
        }
    }

    /// When a list last arrived, in the person's own words for dates and their own time zone.
    private func date(_ milliseconds: Int64) -> String {
        let date = Date(timeIntervalSince1970: Double(milliseconds) / 1000)
        var style = Date.FormatStyle(date: .abbreviated, time: .shortened, locale: locale, calendar: calendar)
        style.timeZone = timeZone
        return date.formatted(style)
    }

    /// "Done", and "Update Now".
    private var buttons: some View {
        HStack(spacing: Tokens.Space.m) {
            Button(action: done) {
                Text(Words.listsDone)
                    .frame(minHeight: BrowserWindowView.hitSize)
            }
            .buttonStyle(.bordered)
            .tint(.primary)
            .keyboardShortcut(.cancelAction)
            .accessibilityIdentifier("lists-done")
            Button { model.update() } label: {
                Text(Words.listsUpdate)
                    .frame(minHeight: BrowserWindowView.hitSize)
            }
            .buttonStyle(.bordered)
            .tint(.primary)
            .disabled(!model.canUpdate)
            .accessibilityIdentifier("lists-update")
        }
    }
}
