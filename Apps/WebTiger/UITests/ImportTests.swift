// An imported file becomes Spaces (085) in the app, in fake mode, with the real core and the
// real engine. The file is one a suite gives in the place of the system's picker, which no
// test may put on the screen: the page says what it holds before anything is made, "Import"
// adds its Spaces, and each is in the list of Spaces with its row asleep until something of
// it is chosen; the tab the file says was put away is in its Space's Archive (086), and the
// file's rule for that Space is among the link rules (087). A file of bookmarks another browser
// exported becomes a Space of its own (099). A file that is none is refused in words.
import XCTest

@MainActor
final class ImportTests: AppTestCase {
    /// A portable file as an importer writes one (002 §6): a Space with a Favourite, a Group
    /// of one Site, a Site whose address is a script, and a tab; a Space with nothing in it;
    /// a link rule for another app's small window, and one for the first Space; and a tab
    /// that was put away from the first Space. Its addresses are the test site's.
    private var file: String {
        let page = { (path: String) in "\"address\":\"\(self.site.url(path))\"" }
        return """
        {"format":"webtiger.portable","version":1,"source":{"app":"arc"},
         "login_sets":[{"key":"a","name":"Personal"}],
         "spaces":[
          {"name":"Work","colour":"#0A84FF","login_set":"a",
           "favourites":[{"kind":"site","title":"Landing",\(page("/landed"))}],
           "sites":[{"kind":"group","name":"Clients","children":[{"kind":"site","title":"Finding",\(page("/find"))}]},
                    {"kind":"site","title":"Script","address":"javascript:alert(1)"}],
           "tabs":[{"title":"Linking",\(page("/links"))}]},
          {"name":"Play","login_set":"a"}],
         "link_rules":[{"match":"contains","pattern":"meet","target":"quick_window"},
                       {"match":"equals","pattern":"example.com/board","target":"space","space":0}],
         "archive":[{"title":"Old page",\(page("/sized")),"archived_at":1722643200000,"space":0}]}
        """
    }

    /// A file of bookmarks as a browser exports it (099): its bar marked, with a bookmark
    /// and a folder of one; a bookmark in no folder, and one whose address is a script. Its
    /// addresses are the test site's.
    private var bookmarks: String {
        """
        <!DOCTYPE NETSCAPE-Bookmark-file-1>
        <META HTTP-EQUIV="Content-Type" CONTENT="text/html; charset=UTF-8">
        <TITLE>Bookmarks</TITLE>
        <H1>Bookmarks</H1>
        <DL><p>
            <DT><H3 ADD_DATE="1655526400" PERSONAL_TOOLBAR_FOLDER="true">Bookmarks bar</H3>
            <DL><p>
                <DT><A HREF="\(site.url("/landed"))" ADD_DATE="1655526400">Landing</A>
                <DT><H3 ADD_DATE="1655526400">Clients</H3>
                <DL><p>
                    <DT><A HREF="\(site.url("/find"))" ADD_DATE="1655526400">Finding</A>
                </DL><p>
            </DL><p>
            <DT><A HREF="\(site.url("/links"))" ADD_DATE="1655526400">Linking</A>
            <DT><A HREF="javascript:alert(1)" ADD_DATE="1655526400">Script</A>
        </DL><p>
        """
    }

    /// What an element says: its label, or on a Mac, where text says it there, its value.
    private func said(_ element: XCUIElement) -> String {
        element.label.isEmpty ? value(of: element) : element.label
    }

    /// Waits for a text of the page, by its name, and gives what it says.
    private func text(_ identifier: String, in app: XCUIApplication, line: UInt = #line) -> String {
        let found = app.staticTexts[identifier].firstMatch
        XCTAssertTrue(found.waitForExistence(timeout: 30), "the page has \(identifier)", line: line)
        return said(found)
    }

    /// Every text of the page with a name, in order.
    private func texts(_ identifier: String, in app: XCUIApplication) -> [String] {
        let found = app.staticTexts.matching(identifier: identifier)
        return (0 ..< found.count).map { said(found.element(boundBy: $0)) }
    }

    /// Opens the import page by its command, found by its words.
    private func openImport(in app: XCUIApplication, line: UInt = #line) {
        let field = app.textFields["address-field"]
        openLocation(field, in: app)
        field.typeText("import")
        let found = NSPredicate(format: "label CONTAINS %@ AND label CONTAINS %@", "Import", "Command")
        let row = app.buttons.matching(identifier: "suggestion").matching(found).firstMatch
        XCTAssertTrue(row.waitForExistence(timeout: 30), "\"import\" offers the command", line: line)
        press(row)
        XCTAssertTrue(app.buttons["import-choose"].waitForExistence(timeout: 30), "the import page", line: line)
    }

    /// The Archive of the Space the window shows lists one tab, by this name; and is put away.
    private func expectTheArchive(toList name: String, in app: XCUIApplication, line: UInt = #line) {
        press(app.buttons["history"])
        let archive = app.buttons["library-archive"]
        XCTAssertTrue(archive.waitForExistence(timeout: 30), "the Library has an Archive", line: line)
        press(archive)
        XCTAssertTrue(app.buttons["archive-done"].waitForExistence(timeout: 30), "the Archive", line: line)
        let entries = app.buttons.matching(identifier: "archive-entry")
        expect(entries, toCount: 1, "the tab that was put away", line: line)
        XCTAssertTrue(entries.firstMatch.label.contains(name), entries.firstMatch.label, line: line)
        press(app.buttons["archive-done"])
        XCTAssertTrue(app.buttons["archive-done"].waitForNonExistence(timeout: 30), "the Archive is put away", line: line)
    }

    /// The page of link rules, opened by its command, says one rule, as this sentence; and
    /// is put away.
    private func expectTheLinkRule(_ sentence: String, in app: XCUIApplication, line: UInt = #line) {
        let field = app.textFields["address-field"]
        openLocation(field, in: app)
        field.typeText("link rules")
        let found = NSPredicate(format: "label CONTAINS %@ AND label CONTAINS %@", "Link Rules", "Command")
        let row = app.buttons.matching(identifier: "suggestion").matching(found).firstMatch
        XCTAssertTrue(row.waitForExistence(timeout: 30), "\"link rules\" offers the command", line: line)
        press(row)
        XCTAssertEqual(text("link-rule", in: app, line: line), sentence, line: line)
        expect(app.staticTexts.matching(identifier: "link-rule"), toCount: 1, "the one rule", line: line)
        press(app.buttons["links-done"])
        XCTAssertTrue(app.buttons["links-done"].waitForNonExistence(timeout: 30), "the page of rules is put away", line: line)
    }

    func testAFileIsShownBeforeAnythingIsMadeAndItsSpacesAreAddedAsleep() {
        let app = launch(start: site.url("/"), importFile: file)
        XCTAssertTrue(pageShows("Home", in: app), "the page loaded")
        let chip = app.buttons["space-chip"]
        let tabs = app.windows.element(boundBy: 0).buttons.matching(identifier: "tab")

        // The page, by its command; and the file, in the picker's place. What it holds is
        // said before anything is made: where it came from, its Spaces, the counts, and
        // what would be left out, in words.
        openImport(in: app)
        press(app.buttons["import-choose"])
        XCTAssertEqual(text("import-source", in: app), "From Arc")
        XCTAssertEqual(texts("import-space", in: app), ["Work", "Play"])
        XCTAssertEqual(text("import-count-spaces", in: app), "Spaces: 2")
        XCTAssertEqual(text("import-count-groups", in: app), "Groups: 1")
        XCTAssertEqual(text("import-count-sites", in: app), "Sites: 1")
        XCTAssertEqual(text("import-count-favourites", in: app), "Favourites: 1")
        XCTAssertEqual(text("import-count-tabs", in: app), "Tabs: 1")
        XCTAssertEqual(text("import-count-archived", in: app), "Archived tabs: 1")
        XCTAssertEqual(text("import-count-link-rules", in: app), "Link rules: 1")
        XCTAssertEqual(
            texts("import-left-out", in: app),
            ["Sites and tabs whose address is not a web address: 1", "Link rules that could not be kept: 1"]
        )
        audit(app, "what a file holds")

        // "Import": the page says how many Spaces were added, and the window is where it was.
        let asked = site.requests.count
        press(app.buttons["import-apply"])
        XCTAssertEqual(text("import-added", in: app), "Spaces added: 2")
        press(app.buttons["import-done"])
        XCTAssertTrue(app.buttons["import-done"].waitForNonExistence(timeout: 30), "the page is put away")
        XCTAssertEqual(said(chip), "Space: Home")
        XCTAssertEqual(site.requests.count, asked, "adding the Spaces loaded nothing")

        // The Spaces are in the list. Shown, the first opens on an empty tab: its Favourite
        // and its tab are asleep, its Group is shut, and nothing is loaded.
        press(chip)
        let work = app.buttons["space-2"]
        XCTAssertTrue(work.waitForExistence(timeout: 30), "the first of the file's Spaces is in the list")
        XCTAssertTrue(app.buttons["space-3"].exists, "and the second")
        press(work)
        XCTAssertTrue(app.staticTexts["empty-tab"].waitForExistence(timeout: 30), "an imported Space opens on an empty tab")
        let says = NSPredicate(format: "label == %@", "Space: Work")
        XCTAssertEqual(XCTWaiter().wait(for: [XCTNSPredicateExpectation(predicate: says, object: chip)], timeout: 30), .completed)
        expect(tabs, toCount: 3, "the Favourite, the tab, and the empty tab: the Group's Site is out of the way")
        expect(tabs.element(boundBy: 0), toSay: "Favourite, Asleep", "the Favourite is asleep")
        expect(tabs.element(boundBy: 1), toSay: "Asleep", "and so is the tab")
        XCTAssertEqual(site.requests.count, asked, "showing the Space loaded nothing")
        // Its Archive has the tab the file says was put away from it; and lists it, no more.
        expectTheArchive(toList: "Old page", in: app)
        // And the file's rule for it is the one link rule there is.
        expectTheLinkRule("The address “example.com/board” opens in Work", in: app)
        XCTAssertEqual(site.requests.count, asked, "neither loads anything")

        // The Favourite, chosen, loads at the address the file gave it.
        press(tabs.element(boundBy: 0))
        #if os(macOS)
            XCTAssertTrue(pageShows("Landed", in: app), "the Favourite's page")
        #else
            XCTAssertTrue(app.webViews.staticTexts["Landed"].waitForExistence(timeout: 30), "the Favourite's page")
        #endif
        XCTAssertEqual(site.requests.count(where: { $0 == "/landed" }), 1)

        #if os(macOS)
            // On a Mac the command is in the File menu too; closed there with nothing chosen,
            // the page is put away.
            choose("Import…", for: tabs.element(boundBy: 0), in: app, menu: "File")
            XCTAssertTrue(app.buttons["import-choose"].waitForExistence(timeout: 30), "the import page, from the menu")
            press(app.buttons["import-cancel"])
            XCTAssertTrue(app.buttons["import-choose"].waitForNonExistence(timeout: 30), "the page is put away")
        #endif
    }

    func testAFileOfBookmarksAnotherBrowserExportedIsShownAndBecomesASpace() {
        let app = launch(start: site.url("/"), importFile: bookmarks)
        XCTAssertTrue(pageShows("Home", in: app), "the page loaded")
        let chip = app.buttons["space-chip"]
        let tabs = app.windows.element(boundBy: 0).buttons.matching(identifier: "tab")

        // What it holds is said before anything is made: that it is a file of bookmarks,
        // its one Space, named by the file, and the counts: the bar's folder and the
        // bookmarks in no folder each a Group.
        openImport(in: app)
        press(app.buttons["import-choose"])
        XCTAssertEqual(text("import-source", in: app), "From a file of bookmarks")
        XCTAssertEqual(texts("import-space", in: app), ["Bookmarks"])
        XCTAssertEqual(text("import-count-spaces", in: app), "Spaces: 1")
        XCTAssertEqual(text("import-count-groups", in: app), "Groups: 2")
        XCTAssertEqual(text("import-count-sites", in: app), "Sites: 3")
        XCTAssertEqual(texts("import-left-out", in: app), ["Sites and tabs whose address is not a web address: 1"])
        audit(app, "what a file of bookmarks holds")

        // "Import": its Space is added, and nothing is loaded.
        let asked = site.requests.count
        press(app.buttons["import-apply"])
        XCTAssertEqual(text("import-added", in: app), "Spaces added: 1")
        press(app.buttons["import-done"])
        XCTAssertTrue(app.buttons["import-done"].waitForNonExistence(timeout: 30), "the page is put away")

        // Shown, it opens on an empty tab: the bar's bookmark a Site, asleep, and each Group
        // shut, its Site out of the way.
        press(chip)
        let made = app.buttons["space-2"]
        XCTAssertTrue(made.waitForExistence(timeout: 30), "the file's Space is in the list")
        press(made)
        XCTAssertTrue(app.staticTexts["empty-tab"].waitForExistence(timeout: 30), "it opens on an empty tab")
        let says = NSPredicate(format: "label == %@", "Space: Bookmarks")
        XCTAssertEqual(XCTWaiter().wait(for: [XCTNSPredicateExpectation(predicate: says, object: chip)], timeout: 30), .completed)
        expect(tabs, toCount: 2, "the bar's bookmark, and the empty tab")
        expect(tabs.element(boundBy: 0), toSay: "Site, Asleep", "the bar's bookmark is a Site, asleep")
        let groups = app.descendants(matching: .any).matching(identifier: "group")
        expect(groups, toCount: 2, "the bar's folder, and the bookmarks in no folder")
        expect(groups.element(boundBy: 0), toSay: "Group, shut, Sites: 1", "shut")
        expect(groups.element(boundBy: 1), toSay: "Group, shut, Sites: 1", "shut")
        XCTAssertEqual(site.requests.count, asked, "neither adding the Space nor showing it loaded anything")
    }

    func testAFileWithNoSpaceInItHasNothingToImport() {
        let empty = "{\"format\":\"webtiger.portable\",\"version\":1,\"source\":{\"app\":\"arc\"},\"login_sets\":[],\"spaces\":[]}"
        let app = launch(start: site.url("/"), importFile: empty)
        XCTAssertTrue(pageShows("Home", in: app), "the page loaded")
        openImport(in: app)
        press(app.buttons["import-choose"])
        XCTAssertEqual(text("import-none", in: app), "There is no Space in this file.")
        XCTAssertEqual(text("import-source", in: app), "From Arc")
        XCTAssertFalse(app.buttons["import-apply"].exists, "there is nothing to import")
        XCTAssertTrue(app.buttons["import-cancel"].exists)
        press(app.buttons["import-cancel"])
        XCTAssertTrue(app.buttons["import-cancel"].waitForNonExistence(timeout: 30), "the page is put away")
    }

    func testAFileThatIsNoneIsRefusedInWordsAndAnotherCanBeChosen() {
        let app = launch(start: site.url("/"), importFile: "a list of links, and no file that an importer wrote")
        XCTAssertTrue(pageShows("Home", in: app), "the page loaded")
        openImport(in: app)
        press(app.buttons["import-choose"])
        XCTAssertEqual(text("import-refusal", in: app), "This is neither a file that “webtiger import” wrote nor a file of bookmarks.")
        XCTAssertTrue(app.buttons["import-choose"].exists, "another file can be chosen")
        XCTAssertFalse(app.buttons["import-apply"].exists, "and there is nothing to import")
        audit(app, "a file that was refused")
        press(app.buttons["import-cancel"])
        XCTAssertTrue(app.buttons["import-choose"].waitForNonExistence(timeout: 30), "the page is put away")
        // Nothing was added: the list of Spaces has the one there was.
        press(app.buttons["space-chip"])
        XCTAssertTrue(app.buttons["space-1"].waitForExistence(timeout: 30), "the list of Spaces")
        XCTAssertFalse(app.buttons["space-2"].exists, "no Space was made")
    }
}
