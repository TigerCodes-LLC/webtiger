// The import page (085 §3.4), its model: a file a person chose is handed to the core in parts,
// what the core says it holds is shown, and the core is asked to make its Spaces. What a file
// holds, what is left out of it and what its Spaces become are the core's to say: the shell
// hands the bytes over and asks.
import Foundation
import Observation
import WTContract
import WTCoreClient

/// One thing the page says was left out of a file, or changed: which, and how many.
struct ImportLeftOut: Hashable {
    let words: Word
    let count: UInt64
}

/// One count the page says of a file: what is counted, by a name for a test to find the line
/// by and by the words it is said in, and how many.
struct ImportCount: Hashable {
    let name: String
    let words: Word
    let count: Int
}

@MainActor
@Observable
final class ImportModel {
    /// Where the page is.
    enum Step: Equatable {
        /// Nothing chosen yet.
        case choosing
        /// A file is on its way to the core.
        case reading
        /// The core has said what the file holds.
        case read(WTImportRead)
        /// The core is making the Spaces.
        case making
        /// How many Spaces were made.
        case made(Int)
    }

    private(set) var step: Step = .choosing
    /// Why the core would not read the file, or make its Spaces, by its code; nothing when it
    /// did, or when nothing has been asked.
    private(set) var refusal: String?

    private let core: any CoreClient
    /// Counts what was asked: an answer to anything but the last question is out of date.
    private var asked = 0

    /// The most of a file that is sent in one request: well under what a message may carry.
    nonisolated static let part = 1024 * 1024
    /// The most the core gathers of a file (085 §3.3): a larger one is not read at all.
    nonisolated static let most = 32 * 1024 * 1024

    init(core: any CoreClient) {
        self.core = core
    }

    /// A model as a picture of the page (004): a step, and why something was refused, with
    /// nothing asked of anybody.
    init(core: any CoreClient, step: Step, refusal: String?) {
        self.core = core
        self.step = step
        self.refusal = refusal
    }

    /// What the core said of the file, while that is what the page shows.
    var read: WTImportRead? {
        if case let .read(said) = step {
            said
        } else {
            nil
        }
    }

    /// There are Spaces to make: the file was read, and has one that fits.
    var canImport: Bool {
        read.map { !$0.spaceNames.isEmpty } ?? false
    }

    /// A file can be chosen: nothing is on its way.
    var canChoose: Bool {
        step != .reading && step != .making
    }

    /// Hands a file to the core, in parts, in order; and shows what the core says of it.
    /// One that is larger than the core takes is refused here, with the core's own code.
    func read(_ file: Data) {
        guard canChoose else { return }
        asked += 1
        let question = asked
        refusal = nil
        guard file.count <= Self.most else {
            step = .choosing
            refusal = "import.too_large"
            return
        }
        step = .reading
        // Every part is handed to the core here and now, in order; the answers are waited
        // for afterwards. (A file of nothing is one part, with nothing in it.)
        var answers: [CoreAnswer] = []
        for begins in stride(from: 0, to: max(file.count, 1), by: Self.part) {
            let ends = min(begins + Self.part, file.count)
            var part = WTReadImport()
            part.part = file.subdata(in: file.startIndex + begins ..< file.startIndex + ends)
            part.last = ends == file.count
            answers.append(core.send(.readImport(part)))
        }
        Task { [weak self] in
            var said: WTImportRead?
            var refused: String?
            for answer in answers {
                do {
                    switch try await answer.value {
                    case .ack: break
                    case let .importRead(read): said = read
                    // A core says no by throwing; one that answers with the error says the same.
                    case let .error(error): refused = refused ?? error.code
                    default: refused = refused ?? "import.not_read"
                    }
                } catch let CoreError.refused(code, _) {
                    refused = refused ?? code
                } catch {
                    refused = refused ?? "import.not_read"
                }
            }
            guard let self, question == asked else { return }
            if let said, refused == nil {
                step = .read(said)
            } else {
                step = .choosing
                refusal = refused ?? "import.not_read"
            }
        }
    }

    /// The file that was chosen could not be read by the page: nothing is sent.
    func couldNotRead() {
        guard canChoose else { return }
        asked += 1
        step = .choosing
        refusal = "import.not_read"
    }

    /// The file that was chosen is larger than the core takes, by the size the system says
    /// it has: it is not read to find that out.
    func tooLarge() {
        guard canChoose else { return }
        asked += 1
        step = .choosing
        refusal = "import.too_large"
    }

    /// Asks the core to make the Spaces of the file it read.
    func apply() {
        guard canImport else { return }
        asked += 1
        let question = asked
        let before = step
        step = .making
        refusal = nil
        let answer = core.send(.applyImport(WTApplyImport()))
        Task { [weak self] in
            var made: Int?
            var refused: String?
            do {
                switch try await answer.value {
                case let .importApplied(applied): made = applied.spaceIds.count
                case let .error(error): refused = error.code
                default: break
                }
            } catch let CoreError.refused(code, _) {
                refused = code
            } catch {
                // Nothing reached the core, or nothing came back: said below, as any making
                // that was not made is.
            }
            guard let self, question == asked else { return }
            if let made {
                step = .made(made)
            } else {
                // The core forgets a file it would not make for want of room, or of the
                // file: there is another to choose. Any other reason is one the page has no
                // words for but these: the Spaces could not be added, and can be tried again.
                let dropped = refused == "import.no_room" || refused == "import.nothing_read"
                step = dropped ? .choosing : before
                refusal = dropped ? refused : "import.not_made"
            }
        }
    }

    /// The page is gone: the core is told it is done with the file, unless its Spaces were
    /// made, when it has forgotten it already.
    func close() {
        asked += 1
        if case .made = step {
            return
        }
        _ = core.send(.forgetImport(WTForgetImport()))
    }

    /// What the Spaces a file would add have between them, as lines of a name and a number,
    /// in the order they are said: the Spaces themselves, their Groups, their Sites that are
    /// no Favourites, their Favourites, their tabs, the tabs that were put away, which
    /// their Archives would list (086), and the link rules that would be kept (087).
    static func counts(_ said: WTImportRead) -> [ImportCount] {
        [
            ImportCount(name: "spaces", words: Words.importCountSpaces, count: said.spaceNames.count),
            ImportCount(name: "groups", words: Words.importCountGroups, count: Int(said.groups)),
            ImportCount(name: "sites", words: Words.importCountSites, count: Int(said.sites)),
            ImportCount(name: "favourites", words: Words.importCountFavourites, count: Int(said.favourites)),
            ImportCount(name: "tabs", words: Words.importCountTabs, count: Int(said.tabs)),
            ImportCount(name: "archived", words: Words.importCountArchived, count: Int(said.archived)),
            ImportCount(name: "link-rules", words: Words.importCountLinkRules, count: Int(said.linkRules)),
        ]
    }

    /// What was left out of the file, or changed, as lines of the shell's own words: one for
    /// each of the core's codes it has words for; and one, with their sum, for what the file
    /// says was left out when it was written and for any code it has no words for.
    static func leftOut(_ said: WTImportRead) -> [ImportLeftOut] {
        var lines: [ImportLeftOut] = []
        var others: UInt64 = 0
        // (How many of a thing were left out: a number the core says, not a count of these.)
        for note in said.leftOut where note.count >= 1 {
            if note.code.hasPrefix("import."), let words = Word(named: "import.left_out." + note.code.dropFirst("import.".count)) {
                lines.append(ImportLeftOut(words: words, count: note.count))
            } else {
                others += note.count
            }
        }
        if others > 0 {
            lines.append(ImportLeftOut(words: Words.importLeftOutOther, count: others))
        }
        return lines
    }

    /// The words that say where a file came from, when the shell has them for that app.
    static func source(_ said: WTImportRead) -> Word? {
        Word(named: "import.source." + said.source)
    }

    /// The words for a code: its own, or those for a file that could not be read. Never the
    /// code's text.
    static func words(for code: String, _ locale: Locale = .current) -> String {
        (Word(named: "error." + code) ?? Words.errorImportNotRead).string(locale)
    }
}

extension BrowserModel {
    /// The window can take in a file: it is open, and no private one, which keeps nothing.
    var canImport: Bool {
        windowID != nil && !isPrivate
    }

    /// Opens the page that takes in a file (085): from the command bar, or the Mac's menu.
    func openImport() {
        guard canImport else { return }
        asksForImport = true
    }

    func closeImport() {
        asksForImport = false
    }
}
