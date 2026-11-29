// What the tests of WebKit's rule lists share (076): a store of compiled lists in a folder of
// the test's own, web views that are under a list, and what the test site was asked for.
//
// These tests are of WebKit itself, with web views of their own and not the adapter's: they
// say what WebKit does with a list of the kind the core makes, which is what the core's
// making of one, and the adapter's use of one, are built on.
import WebKit
import XCTest

@MainActor
class RuleListTestCase: AdapterTestCase {
    /// Where WebKit keeps the lists it compiles for this test: never the store an app's lists
    /// are in.
    let folder = URL(fileURLWithPath: NSTemporaryDirectory()).appending(path: "wt-rule-lists-\(UUID().uuidString)")
    private(set) lazy var store = WKContentRuleListStore(url: folder)
    private var held: [WKWebView] = []

    override func tearDown() async throws {
        held = []
        try? FileManager.default.removeItem(at: folder)
        try await super.tearDown()
    }

    /// A rule as WebKit reads one: a pattern, what else the trigger says (JSON, beginning with
    /// a comma), and what it does.
    func rule(_ pattern: String, _ more: String = "", undoes: Bool = false) -> String {
        let escaped = pattern.replacingOccurrences(of: "\\", with: "\\\\")
        let action = undoes ? "ignore-previous-rules" : "block"
        return "{\"action\":{\"type\":\"\(action)\"},\"trigger\":{\"url-filter\":\"\(escaped)\"\(more)}}"
    }

    /// A rule for some kinds of request.
    func rule(_ pattern: String, kinds: [String]) -> String {
        rule(pattern, ",\"resource-type\":[\(kinds.map { "\"\($0)\"" }.joined(separator: ","))]")
    }

    /// The list's last rule, as the core writes it: a page's own document is not refused.
    var forAPagesOwnDocument: String {
        rule(".*", ",\"resource-type\":[\"top-document\"]", undoes: true)
    }

    /// Has WebKit compile a list; nil when it will not.
    func compiled(_ rules: [String], named name: String = UUID().uuidString) async -> WKContentRuleList? {
        await compiled(json: "[" + rules.joined(separator: ",") + "]", named: name)
    }

    func compiled(json: String, named name: String = UUID().uuidString) async -> WKContentRuleList? {
        try? await store?.compileContentRuleList(forIdentifier: name, encodedContentRuleList: json)
    }

    /// A list the test needs: fails the test when WebKit will not compile it.
    func list(_ rules: [String], file: StaticString = #filePath, line: UInt = #line) async -> [WKContentRuleList] {
        guard let list = await compiled(rules) else {
            XCTFail("WebKit did not compile \(rules)", file: file, line: line)
            return []
        }
        return [list]
    }

    /// A web view of the test's own, under these lists, with what pages keep in memory.
    func webView(under lists: [WKContentRuleList]) -> WKWebView {
        let configuration = WKWebViewConfiguration()
        configuration.websiteDataStore = .nonPersistent()
        for list in lists {
            configuration.userContentController.add(list)
        }
        let webView = WKWebView(frame: CGRect(x: 0, y: 0, width: 800, height: 600), configuration: configuration)
        held.append(webView)
        return webView
    }

    /// Loads an address and waits for its page's title. False when it never showed in
    /// `seconds`: for a page that is to be refused, a few are enough.
    @discardableResult
    func show(_ webView: WKWebView, _ address: String, titled title: String, seconds: Int = 60) async -> Bool {
        guard let url = URL(string: address) else { return false }
        webView.load(URLRequest(url: url))
        for _ in 0 ..< seconds * 50 {
            if webView.title == title, !webView.isLoading {
                return true
            }
            try? await Task.sleep(for: .milliseconds(20))
        }
        return false
    }

    /// What the site was asked for under `prefix` since `mark` (a count of its requests), once
    /// everything in `expected` has been asked for and half a second more has gone by: what is
    /// not there then was not asked for.
    func asked(under prefix: String, since mark: Int, expecting expected: Set<String>) async -> Set<String> {
        let paths = { Set(self.site.requests.dropFirst(mark).filter { $0.hasPrefix(prefix) }) }
        // (Not `for … where`: that goes on to the last step, asking each time.)
        for _ in 0 ..< Patience.steps {
            if expected.isSubset(of: paths()) {
                break
            }
            try? await Task.sleep(for: .milliseconds(10))
        }
        try? await Task.sleep(for: .milliseconds(500))
        return paths()
    }

    /// A list the core made, kept in `Fixtures/guard` (the core's own test holds it to be what
    /// the core makes now).
    func coresList(_ name: String, file: StaticString = #filePath) -> String {
        var root = URL(fileURLWithPath: "\(file)")
        for _ in 0 ..< 4 {
            root.deleteLastPathComponent()
        }
        let path = root.appending(path: "Fixtures/guard/\(name)")
        return (try? String(contentsOf: path, encoding: .utf8)) ?? ""
    }
}
