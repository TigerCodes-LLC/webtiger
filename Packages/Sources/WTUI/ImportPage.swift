// The import page (085 §3.4), drawn: a file is chosen, what the core says it holds is shown,
// and its Spaces are added when the person says so. Nothing is decided here: the page hands
// the file's bytes to the core and shows what the core says.
import SwiftUI
import UniformTypeIdentifiers
import WTContract
import WTCoreClient
import WTDesign

/// Where the import page has its file from (085 §3.4).
enum ImportSource: Sendable {
    /// The system's own picker: the app, started for real.
    case picker
    /// What a suite gave, in the picker's place: fake mode, and every test. The system's
    /// picker is a dialog of the system's, which neither may put on the screen. With
    /// nothing given, no file can be chosen.
    case given(Data?)
}

/// The page with a model of its own, and the system's picker for a file.
struct ImportPage: View {
    @State private var model: ImportModel
    let source: ImportSource
    let done: () -> Void
    /// The system's picker is open.
    @State private var picking = false
    /// The kinds of file the picker offers: a portable file, which is text, and a file of
    /// bookmarks another browser exported, which is HTML (099).
    static let kinds: [UTType] = [.json, .plainText, .html]

    init(core: any CoreClient, source: ImportSource, done: @escaping () -> Void) {
        _model = State(initialValue: ImportModel(core: core))
        self.source = source
        self.done = done
    }

    var body: some View {
        ImportView(model: model, choose: choose, done: done)
            // The system's own picker, for a file of text. It is a dialog of the system's:
            // only the app itself, started for real, shows it.
            .fileImporter(isPresented: $picking, allowedContentTypes: Self.kinds) { chosen in
                guard case let .success(file) = chosen else { return }
                switch Chosen(file) {
                case let .file(data): model.read(data)
                case .tooLarge: model.tooLarge()
                case .unreadable: model.couldNotRead()
                }
            }
            .onDisappear { model.close() }
    }

    private func choose() {
        switch source {
        case .picker: picking = true
        case let .given(file?): model.read(file)
        case .given(nil): model.couldNotRead()
        }
    }
}

/// What a file a person chose holds, as the page finds it.
enum Chosen: Equatable {
    case file(Data)
    /// Larger than the core takes, by the size the system says it has: not read.
    case tooLarge
    case unreadable

    /// Reads a chosen file. Its size is asked first, so that one larger than the core takes
    /// is not read into memory to find that out.
    init(_ file: URL, most: Int = ImportModel.most) {
        let scoped = file.startAccessingSecurityScopedResource()
        defer {
            if scoped {
                file.stopAccessingSecurityScopedResource()
            }
        }
        if let size = try? file.resourceValues(forKeys: [.fileSizeKey]).fileSize, size > most {
            self = .tooLarge
        } else if let data = try? Data(contentsOf: file) {
            self = .file(data)
        } else {
            self = .unreadable
        }
    }
}

/// The import page over a window (085), while it is asked for.
struct ImportSheet: ViewModifier {
    let model: BrowserModel

    func body(content: Content) -> some View {
        content.sheet(isPresented: Binding(get: { model.asksForImport }, set: { shown in
            if !shown {
                model.closeImport()
            }
        })) {
            ImportPage(core: model.session.core, source: model.session.importSource) { model.closeImport() }
            #if os(macOS)
                .frame(minWidth: 480, idealWidth: 560, minHeight: 420)
            #endif
        }
    }
}

/// The page: what it is for, the button that chooses a file, what was found, and the buttons.
struct ImportView: View {
    let model: ImportModel
    let choose: () -> Void
    let done: () -> Void
    @Environment(\.locale) private var locale

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: Tokens.Space.m) {
                Text(Words.importTitle)
                    .font(.title2.weight(.semibold))
                    .accessibilityAddTraits(.isHeader)
                switch model.step {
                case .choosing:
                    choosing
                case .reading:
                    Text(Words.importReading)
                        .accessibilityIdentifier("import-reading")
                    cancel
                case let .read(said):
                    found(said)
                case .making:
                    Text(Words.importMaking)
                        .accessibilityIdentifier("import-making")
                case let .made(count):
                    Text(verbatim: Words.importAdded.filled(count, locale: locale))
                        .accessibilityIdentifier("import-added")
                    button(Words.importDone, "import-done", action: done)
                }
            }
            .padding(Tokens.Space.xl)
            .frame(maxWidth: 640, alignment: .leading)
        }
        // A container of its own for assistive services: named without its name being given
        // to everything in it.
        .accessibilityElement(children: .contain)
        .accessibilityIdentifier("import-page")
    }

    /// Before a file is chosen, and after one was refused: what the page is for, why the
    /// last file was not taken, and the button.
    @ViewBuilder private var choosing: some View {
        Text(Words.importAbout)
            .fixedSize(horizontal: false, vertical: true)
        refusal
        HStack(spacing: Tokens.Space.s) {
            button(Words.importChoose, "import-choose", action: choose)
            cancel
        }
    }

    @ViewBuilder private var refusal: some View {
        if let refusal = model.refusal {
            Text(verbatim: ImportModel.words(for: refusal, locale))
                .fixedSize(horizontal: false, vertical: true)
                .accessibilityIdentifier("import-refusal")
        }
    }

    /// What the core says the file holds: where it came from, the Spaces it would add, the
    /// counts, and what would be left out; and the buttons.
    @ViewBuilder
    private func found(_ said: WTImportRead) -> some View {
        if let source = ImportModel.source(said) {
            Text(source)
                .accessibilityIdentifier("import-source")
        }
        if said.spaceNames.isEmpty {
            Text(Words.importNone)
                .accessibilityIdentifier("import-none")
        } else {
            VStack(alignment: .leading, spacing: Tokens.Space.xs) {
                Text(Words.importFound)
                ForEach(Array(said.spaceNames.enumerated()), id: \.offset) { _, name in
                    (name.isEmpty ? Text(Words.importUnnamed) : Text(verbatim: name))
                        .fontWeight(.semibold)
                        .fixedSize(horizontal: false, vertical: true)
                        .accessibilityIdentifier("import-space")
                }
            }
            VStack(alignment: .leading, spacing: Tokens.Space.xs) {
                ForEach(ImportModel.counts(said), id: \.self) { line in
                    Text(verbatim: line.words.filled(line.count, locale: locale))
                        .monospacedDigit()
                        .accessibilityIdentifier("import-count-\(line.name)")
                }
            }
        }
        let leftOut = ImportModel.leftOut(said)
        if !leftOut.isEmpty {
            VStack(alignment: .leading, spacing: Tokens.Space.xs) {
                Text(Words.importLeftOut)
                    .font(.headline)
                    .accessibilityAddTraits(.isHeader)
                ForEach(leftOut, id: \.self) { line in
                    Text(verbatim: line.words.filled(Int(clamping: line.count), locale: locale))
                        .fixedSize(horizontal: false, vertical: true)
                        .accessibilityIdentifier("import-left-out")
                }
            }
        }
        refusal
        HStack(spacing: Tokens.Space.s) {
            if model.canImport {
                button(Words.importApply, "import-apply") { model.apply() }
            }
            cancel
        }
    }

    private var cancel: some View {
        button(Words.importCancel, "import-cancel", action: done)
    }

    /// A button with words: neutral, as every one is (F14).
    private func button(_ words: Word, _ identifier: String, action: @escaping () -> Void) -> some View {
        Button(action: action) {
            Text(words)
                .frame(minHeight: BrowserWindowView.hitSize)
        }
        .buttonStyle(.bordered)
        .tint(.primary)
        .accessibilityIdentifier(identifier)
    }
}
