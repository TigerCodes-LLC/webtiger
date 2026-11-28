// A load that is a page's, and not the person's own (072).
//
// To WebKit an address handed to a web view is the person's own: it is asked for as one
// typed is, and goes with the cookies its site keeps for visits begun at itself
// (`SameSite=Strict`). A link of a page that the browser loads for it (one opened in a tab
// of its own) would so arrive at another site as the person, where the same link clicked
// would not. WebKit has no way to hand it an address and say whose the load is.
//
// So the web view is sent there the way a page sends it: by a script, in the document the
// web view has. For a web view that has just been made that is the empty document every web
// view begins with, which is of no site: to WebKit, and so to the site, the load is one
// that another site's document began. The adapter suite holds WebKit to it, on a Mac and an
// iPhone: such a load goes without those cookies, says it came from another site
// (`Sec-Fetch-Site: cross-site`), carries no `Referer`, leaves no empty page behind it in
// the web view's history, and is reported as any load is.
//
// What it costs: the header of Global Privacy Control (069) goes only with a load the shell
// hands to WebKit, and so not with this one, as it does not go with a link that is clicked.
// The page's scripts read the signal all the same.
import Foundation
import WebKit

enum PageLoad {
    /// What sends the document's web view to an address. The address is the script's
    /// argument, and never part of its text.
    static let script = "location.assign(url)"

    /// Sends a web view to an address as a page does. Nothing when the script ran; or the
    /// code of why not, and then nothing was loaded, and nothing is loaded the other way
    /// (072 D2). Only an address of the web is sent so: any other, assigned by a script,
    /// could be run as one.
    @MainActor
    static func send(_ webView: WKWebView, to url: URL) async -> String? {
        guard let scheme = url.scheme?.lowercased(), scheme == "http" || scheme == "https" else { return "webview.bad_address" }
        do {
            // In the adapter's own world: nothing of the page's own script is run, or can
            // stand in the way.
            _ = try await webView.callAsyncJavaScript(script, arguments: ["url": url.absoluteString], in: nil, contentWorld: .defaultClient)
            return nil
        } catch {
            return "net.failed"
        }
    }
}
