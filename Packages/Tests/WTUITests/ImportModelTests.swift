// The import page (085 §3.4), its model against a scripted core: a file is handed to the core
// in parts, in order; what the core says of it is what the page shows; the core is asked to
// make the Spaces, and told when the page is done with a file; and what the core says was left
// out is said in the shell's own words.
import UniformTypeIdentifiers
import WTContract
import WTCoreClient
@testable import WTUI
import WTWebKit
import XCTest

@MainActor
final class ImportModelTests: XCTestCase {
    /// What a core says of a file: two Spaces, their counts, and what would be left out.
    private func said(spaces: [String] = ["Work", "Play"], leftOut: [(String, UInt64)] = []) -> WTImportRead {
        var read = WTImportRead()
        read.source = "arc"
        read.spaceNames = spaces
        read.groups = 31
        read.sites = 212
        read.favourites = 9
        read.tabs = 40
        read.archived = 120
        read.linkRules = 6
        read.leftOut = leftOut.map { code, count in
            var note = WTImportNote()
            note.code = code
            note.count = count
            return note
        }
        return read
    }

    /// A core that takes every part, says `read` of a file at its last part, and makes two
    /// Spaces when told; or answers a last part, or the making, with a refusal.
    private func core(
        saying read: WTImportRead? = nil, refusingTheFile: String? = nil, refusingToMake: String? = nil
    ) -> ScriptedCore {
        let read = read ?? said()
        return ScriptedCore { request in
            switch request {
            case let .readImport(part) where part.last:
                if let refusingTheFile {
                    throw CoreError.refused(code: refusingTheFile, field: "")
                }
                return .importRead(read)
            case .applyImport:
                if let refusingToMake {
                    throw CoreError.refused(code: refusingToMake, field: "")
                }
                var applied = WTImportApplied()
                applied.spaceIds = [7, 8]
                return .importApplied(applied)
            default:
                return .ack(WTAck())
            }
        }
    }

    /// The parts of a file the core was handed, in order: each one's length, and `!` on the
    /// one that was said to be the last.
    private func parts(_ core: ScriptedCore) -> [String] {
        core.requests.compactMap { request -> String? in
            guard case let .readImport(part) = request else { return nil }
            return "\(part.part.count)\(part.last ? "!" : "")"
        }
    }

    /// What the core was asked, but for the parts of a file.
    private func asked(_ core: ScriptedCore) -> [String] {
        core.requests.compactMap { request -> String? in
            switch request {
            case .applyImport: "apply"
            case .forgetImport: "forget"
            default: nil
            }
        }
    }

    /// Lets the model's tasks run: until something is so, or for a while.
    private func settle(until done: () -> Bool) async {
        for _ in 0 ..< 100 {
            if done() {
                break
            }
            await Task.yield()
            try? await Task.sleep(for: .milliseconds(2))
        }
    }

    func testAFileIsHandedToTheCoreInPartsInOrderAndWhatTheCoreSaysIsShown() async {
        let core = core()
        let model = ImportModel(core: core)
        XCTAssertEqual(model.step, .choosing)
        XCTAssertTrue(model.canChoose)
        XCTAssertFalse(model.canImport)

        // Two megabytes and a half: three parts, the last of them said to be the last, and
        // together the file as it was.
        var file = Data(repeating: 1, count: ImportModel.part)
        file.append(Data(repeating: 2, count: ImportModel.part))
        file.append(Data(repeating: 3, count: ImportModel.part / 2))
        model.read(file)
        XCTAssertEqual(parts(core), ["\(ImportModel.part)", "\(ImportModel.part)", "\(ImportModel.part / 2)!"])
        let handed = core.requests.reduce(into: Data()) { whole, request in
            if case let .readImport(part) = request {
                whole.append(part.part)
            }
        }
        XCTAssertEqual(handed, file, "the parts are the file, in order")
        XCTAssertEqual(model.step, .reading, "nothing is shown until the core has said")
        XCTAssertFalse(model.canChoose, "and no other file is chosen meanwhile")
        // Nor is one handed over, or said to be unreadable, while this one is on its way.
        model.read(Data("another".utf8))
        model.couldNotRead()
        model.tooLarge()
        XCTAssertEqual(parts(core).count, 3)
        XCTAssertEqual(model.step, .reading)
        XCTAssertNil(model.refusal)
        await settle { model.read != nil }
        XCTAssertEqual(model.step, .read(said()))
        XCTAssertTrue(model.canImport)
        XCTAssertNil(model.refusal)

        // A file of exactly a part is one part; a file of nothing is one part, and the last.
        let exact = self.core()
        ImportModel(core: exact).read(Data(repeating: 1, count: ImportModel.part))
        XCTAssertEqual(parts(exact), ["\(ImportModel.part)!"])
        let empty = self.core()
        ImportModel(core: empty).read(Data())
        XCTAssertEqual(parts(empty), ["0!"])
    }

    func testAFileLargerThanTheCoreTakesIsNotHandedOverAtAll() {
        let core = core()
        let model = ImportModel(core: core)
        model.read(Data(count: ImportModel.most + 1))
        XCTAssertEqual(parts(core), [], "nothing of it is sent")
        XCTAssertEqual(model.step, .choosing)
        XCTAssertEqual(model.refusal, "import.too_large")
        XCTAssertTrue(model.canChoose, "another can be chosen")
        // One of exactly that size is handed over, in thirty-two parts.
        model.read(Data(count: ImportModel.most))
        XCTAssertEqual(parts(core).count, 32)
        XCTAssertEqual(parts(core).last, "\(ImportModel.part)!")
        XCTAssertNil(model.refusal, "the last refusal is not said of the next file")
        // The page could not read what was chosen: it says so, with nothing sent.
        let other = self.core()
        let unread = ImportModel(core: other)
        unread.couldNotRead()
        XCTAssertEqual(unread.refusal, "import.not_read")
        unread.tooLarge()
        XCTAssertEqual(unread.refusal, "import.too_large")
        XCTAssertEqual(other.requests.count, 0)
    }

    func testAFileTheCoreRefusesIsSaidInWordsAndAnotherCanBeChosen() async {
        let english = Locale(identifier: "en")
        let core = core(refusingTheFile: "portable.newer")
        let model = ImportModel(core: core)
        model.read(Data("{}".utf8))
        await settle { model.refusal != nil }
        XCTAssertEqual(model.step, .choosing)
        XCTAssertEqual(model.refusal, "portable.newer")
        XCTAssertTrue(model.canChoose)
        XCTAssertFalse(model.canImport)
        // A part the core refused, and a last part it answered all the same: the file is
        // not shown as one that was read.
        let half = ScriptedCore { request in
            guard case let .readImport(part) = request else { return .ack(WTAck()) }
            if part.last {
                return .importRead(WTImportRead())
            }
            throw CoreError.refused(code: "import.too_large", field: "")
        }
        let partly = ImportModel(core: half)
        partly.read(Data(repeating: 1, count: ImportModel.part + 1))
        await settle { partly.refusal != nil }
        XCTAssertEqual(partly.step, .choosing)
        XCTAssertEqual(partly.refusal, "import.too_large")
        // Each code the core refuses a file with has words; one the shell has never heard
        // of is said as a file that could not be read. Never the code's text.
        XCTAssertEqual(
            ImportModel.words(for: "portable.newer", english),
            "This file was written by a newer WebTiger. Update WebTiger to import it."
        )
        XCTAssertEqual(
            ImportModel.words(for: "portable.malformed", english),
            "This is neither a file that “webtiger import” wrote nor a file of bookmarks."
        )
        XCTAssertEqual(ImportModel.words(for: "portable.wrong_format", english), "This is not a file that “webtiger import” wrote.")
        XCTAssertEqual(ImportModel.words(for: "import.too_large", english), "The file is too large to import.")
        XCTAssertEqual(ImportModel.words(for: "import.no_room", english), "There is no room for more Spaces.")
        XCTAssertEqual(ImportModel.words(for: "import.not_made", english), "The Spaces could not be added.")
        XCTAssertEqual(ImportModel.words(for: "something.else", english), "The file could not be read.")
    }

    func testImportAsksTheCoreToMakeTheSpacesAndSaysHowManyWereMade() async {
        let core = core()
        let model = ImportModel(core: core)
        // With no file read there is nothing to make, and nothing is asked.
        model.apply()
        XCTAssertEqual(asked(core), [])
        model.read(Data("{}".utf8))
        await settle { model.read != nil }
        model.apply()
        XCTAssertEqual(asked(core), ["apply"])
        XCTAssertEqual(model.step, .making)
        XCTAssertFalse(model.canChoose)
        await settle { model.step != .making }
        XCTAssertEqual(model.step, .made(2))
        // The core has forgotten the file: the page, closed, tells it nothing more.
        model.close()
        XCTAssertEqual(asked(core), ["apply"])

        // A file with no Space in it is shown, and has nothing to make.
        let none = self.core(saying: said(spaces: []))
        let empty = ImportModel(core: none)
        empty.read(Data("{}".utf8))
        await settle { empty.read != nil }
        XCTAssertFalse(empty.canImport)
        empty.apply()
        XCTAssertEqual(asked(none), [])
    }

    func testAMakingTheCoreRefusesIsSaidAndThePageIsWhereItCanGoOnFrom() async {
        // No room: the core has dropped the file, and there is another to choose.
        let full = core(refusingToMake: "import.no_room")
        let model = ImportModel(core: full)
        model.read(Data("{}".utf8))
        await settle { model.read != nil }
        model.apply()
        await settle { model.refusal != nil }
        XCTAssertEqual(model.step, .choosing)
        XCTAssertEqual(model.refusal, "import.no_room")
        // The core says it has no file: the same.
        let lost = core(refusingToMake: "import.nothing_read")
        let again = ImportModel(core: lost)
        again.read(Data("{}".utf8))
        await settle { again.read != nil }
        again.apply()
        await settle { again.refusal != nil }
        XCTAssertEqual(again.step, .choosing)
        XCTAssertEqual(again.refusal, "import.nothing_read")
        // The store refused: what the file holds is still shown, and the page says the
        // Spaces could not be added, whatever the store's own code was.
        let failing = core(refusingToMake: "store.query")
        let other = ImportModel(core: failing)
        other.read(Data("{}".utf8))
        await settle { other.read != nil }
        other.apply()
        await settle { other.refusal != nil }
        XCTAssertEqual(other.step, .read(said()))
        XCTAssertEqual(other.refusal, "import.not_made")
        XCTAssertTrue(other.canImport, "and it can be tried again")
    }

    func testAPageThatIsClosedTellsTheCoreItIsDoneWithTheFile() async {
        let core = core()
        let model = ImportModel(core: core)
        model.read(Data("{}".utf8))
        await settle { model.read != nil }
        model.close()
        XCTAssertEqual(asked(core), ["forget"])

        // Closed while a file is on its way: what the core then says of the file is said
        // to a page that has gone, and shows nothing.
        let late = self.core()
        let gone = ImportModel(core: late)
        gone.read(Data("{}".utf8))
        gone.close()
        await settle { false }
        XCTAssertNil(gone.read, "an answer to a page that has gone is not shown")
        XCTAssertEqual(asked(late), ["forget"])
        // And so of the making: closed while the Spaces are being made, the page does not
        // come to say they were.
        let making = self.core()
        let leaving = ImportModel(core: making)
        leaving.read(Data("{}".utf8))
        await settle { leaving.read != nil }
        leaving.apply()
        leaving.close()
        await settle { false }
        XCTAssertEqual(leaving.step, .making)
        // Closed before any file was chosen, it says the same: the core has nothing to drop.
        let untouched = self.core()
        ImportModel(core: untouched).close()
        XCTAssertEqual(asked(untouched), ["forget"])
    }

    func testAChosenFileIsReadUnlessTheSystemSaysItIsLargerThanTheCoreTakes() throws {
        let folder = FileManager.default.temporaryDirectory.appending(path: "webtiger-import-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: folder) }
        let file = folder.appending(path: "import.json")
        let words = Data("0123456789".utf8)
        try words.write(to: file)
        // A file is read whole; one as large as the core takes is read; one a byte larger,
        // by the size the system says it has, is not read at all; and one that is not there
        // cannot be read.
        XCTAssertEqual(Chosen(file), .file(words))
        XCTAssertEqual(Chosen(file, most: 10), .file(words))
        XCTAssertEqual(Chosen(file, most: 9), .tooLarge)
        XCTAssertEqual(Chosen(folder.appending(path: "none.json")), .unreadable)
        XCTAssertEqual(ImportModel.most, 32 * 1024 * 1024, "what the core takes (085 §3.3)")
    }

    /// A window's model over a core that opens window 1 with tab 2.
    private func window(private isPrivate: Bool = false) async -> BrowserModel {
        let core = ScriptedCore { request in
            switch request {
            case .openWindow:
                var opened = WTWindowOpened()
                opened.windowID = 1
                opened.tabID = 2
                return .windowOpened(opened)
            case .subscribe:
                var subscribed = WTSubscribed()
                subscribed.subscriptionID = 3
                return .subscribed(subscribed)
            default:
                return .ack(WTAck())
            }
        }
        let model = BrowserModel(session: BrowserSession(core: core, engine: WebKitEngine()))
        model.opensPrivate = isPrivate
        return model
    }

    func testTheCommandOpensThePageInAWindowThatKeepsWhatItHas() async {
        let model = await window()
        // Before the window is open there is nothing to import into.
        XCTAssertFalse(model.canImport)
        model.openImport()
        XCTAssertFalse(model.asksForImport)
        await model.open()
        XCTAssertTrue(model.canImport)
        let command = model.barCommands().first { $0.name == "import.open" }
        XCTAssertEqual(command?.words, Words.importCommand)
        XCTAssertEqual(Words.importCommand.string(Locale(identifier: "en")), "Import…")
        command?.action()
        XCTAssertTrue(model.asksForImport)
        model.closeImport()
        XCTAssertFalse(model.asksForImport)

        // A private window keeps nothing, and Spaces are kept: it is offered no import.
        let hidden = await window(private: true)
        await hidden.open()
        XCTAssertFalse(hidden.canImport)
        XCTAssertNil(hidden.barCommands().first { $0.name == "import.open" })
        hidden.openImport()
        XCTAssertFalse(hidden.asksForImport)

        // A session made for a test shows no picker: the system's is a dialog of the system's.
        guard case .given(nil) = model.session.importSource else {
            return XCTFail("a session made for a test shows no picker")
        }
    }

    #if WEBTIGER_CORE
        /// Where the page has its file from: in fake mode what a suite gave, and with none
        /// given no file at all; the system's picker only in the app started for real.
        func testFakeModeHasAFileInThePickersPlaceAndNeverThePicker() {
            let given = BrowserSession.importSource(fake: true, environment: ["WEBTIGER_FAKE_IMPORT": "{}"])
            guard case let .given(file) = given else { return XCTFail("fake mode shows no picker") }
            XCTAssertEqual(file, Data("{}".utf8))
            guard case .given(nil) = BrowserSession.importSource(fake: true, environment: [:]) else {
                return XCTFail("fake mode with no file given shows no picker either")
            }
            guard case .picker = BrowserSession.importSource(fake: false, environment: ["WEBTIGER_FAKE_IMPORT": "{}"]) else {
                return XCTFail("the app itself has the system's picker, whatever a suite's knob says")
            }
        }
    #endif

    func testWhatWasLeftOutIsSaidInTheShellsWordsAndWhatItHasNoWordsForIsOneLine() {
        let english = Locale(identifier: "en")
        let lines = ImportModel.leftOut(said(leftOut: [
            ("import.spaces_over", 1),
            ("import.addresses_refused", 3),
            ("import.tweaks", 0),
            ("file.arc.boosts", 4),
            ("import.something_new", 2),
            ("file.arc.other", 5),
            ("import.link_rules", 6),
            // A file's own code is none of the core's, whatever it ends in.
            ("file.xxtweaks", 7),
        ]))
        XCTAssertEqual(
            lines.map { $0.words.filled(Int($0.count), locale: english) },
            [
                "Spaces there is no room for: 1",
                "Sites and tabs whose address is not a web address: 3",
                "Link rules that could not be kept: 6",
                "Left out when the file was written: 18",
            ]
        )
        XCTAssertEqual(ImportModel.leftOut(said()), [])
        // Every code the core has is one the shell has words for.
        for code in [
            "spaces_over", "spaces_named_as_one_there_is", "addresses_refused", "rows_over", "favourites_over", "groups_flattened",
            "groups_unnamed", "groups_over", "icons_not_kept", "link_rules", "tweaks", "archived_over", "archived_without_space",
        ] {
            let line = ImportModel.leftOut(said(leftOut: [("import." + code, 2)]))
            XCTAssertEqual(line.count, 1, code)
            XCTAssertNotEqual(line.first?.words, Words.importLeftOutOther, code)
        }
        // What the Spaces have between them, each as a name and a number, in order.
        XCTAssertEqual(
            ImportModel.counts(said()).map { "\($0.name): " + $0.words.filled($0.count, locale: english) },
            [
                "spaces: Spaces: 2", "groups: Groups: 31", "sites: Sites: 212", "favourites: Favourites: 9", "tabs: Tabs: 40",
                "archived: Archived tabs: 120", "link-rules: Link rules: 6",
            ]
        )
        // Where a file came from, when the shell has words for that app.
        XCTAssertEqual(ImportModel.source(said())?.string(english), "From Arc")
        var other = said()
        for (app, words) in [
            ("chrome", "From Chrome"),
            ("edge", "From Edge"),
            ("brave", "From Brave"),
            ("firefox", "From Firefox"),
            ("safari", "From Safari"),
        ] {
            other.source = app
            XCTAssertEqual(ImportModel.source(other)?.string(english), words)
        }
        // A file of bookmarks another browser exported, which says no app (099).
        other.source = "bookmarks"
        XCTAssertEqual(ImportModel.source(other)?.string(english), "From a file of bookmarks")
        // The picker offers a portable file and a file of bookmarks.
        XCTAssertEqual(ImportPage.kinds, [.json, .plainText, .html])
        other.source = "another"
        XCTAssertNil(ImportModel.source(other))
        other.source = ""
        XCTAssertNil(ImportModel.source(other))
    }
}
