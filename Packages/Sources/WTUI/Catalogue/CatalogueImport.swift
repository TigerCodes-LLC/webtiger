// The import page (085), for the design catalogue (004) and its pictures: what a core would
// say of a file, with no core behind it and no file.
import SwiftUI
import WTContract
import WTCoreClient

/// One state of the import page.
enum CatalogueImport: String, CaseIterable, Identifiable {
    /// Before a file is chosen, with why the last one was not taken.
    case refused
    /// A file that was read: where it came from, the Spaces it would add (one with a name
    /// longer than the page is wide, one with none), the counts, and something of
    /// everything that can be left out.
    case found
    /// The Spaces were made.
    case added

    var id: String {
        rawValue
    }

    /// The state's name in the catalogue.
    var title: Word {
        switch self {
        case .refused: Words.catalogueStateImportRefused
        case .found: Words.catalogueStateImportFound
        case .added: Words.catalogueStateImportAdded
        }
    }

    /// What a core would say of a file.
    private static var read: WTImportRead {
        var said = WTImportRead()
        said.source = "arc"
        said.spaceNames = ["Work", "A Space whose name is longer than the page is wide, as a name may be", "", "Play"]
        said.groups = 31
        said.sites = 212
        said.favourites = 9
        said.tabs = 40
        said.archived = 120
        said.linkRules = 4
        said.leftOut = [
            ("import.spaces_over", 1), ("import.spaces_named_as_one_there_is", 1), ("import.addresses_refused", 3),
            ("import.favourites_over", 2), ("import.groups_flattened", 4), ("import.icons_not_kept", 2), ("import.link_rules", 6),
            ("import.archived_over", 3), ("file.arc.boosts", 5),
        ].map { code, count in
            var note = WTImportNote()
            note.code = code
            note.count = UInt64(count)
            return note
        }
        return said
    }

    /// A model as the state has it: nothing is asked of any core.
    @MainActor
    func model() -> ImportModel {
        let core = ScriptedCore { _ in .ack(WTAck()) }
        switch self {
        case .refused: return ImportModel(core: core, step: .choosing, refusal: "portable.newer")
        case .found: return ImportModel(core: core, step: .read(Self.read), refusal: nil)
        case .added: return ImportModel(core: core, step: .made(4), refusal: nil)
        }
    }
}

/// The import page in one state.
struct CatalogueImportPage: View {
    @State private var model: ImportModel

    init(state: CatalogueImport) {
        _model = State(initialValue: state.model())
    }

    var body: some View {
        ImportView(model: model, choose: {}, done: {})
            .environment(\.locale, Locale(identifier: "en_GB"))
    }
}
