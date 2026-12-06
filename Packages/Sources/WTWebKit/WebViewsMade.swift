// How many web views an engine has made, for a window that waits for its tab's.
public import Observation

/// How many web views an engine has made. The core tells a window the number of its tab's web
/// view as soon as it has asked the shell for one, and the shell makes it a moment later: a
/// window that looked for it in between found none. It looks again when this changes.
@MainActor
@Observable
public final class WebViewsMade {
    public private(set) var count = 0

    func one() {
        count += 1
    }
}
