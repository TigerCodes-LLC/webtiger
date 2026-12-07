// What the app offers the system from outside it (103 §3.4): the package's intents, which the
// app's own App Intents package includes, and on the iPhone and the iPad its App Shortcuts,
// which Siri and Spotlight offer by their phrases. App Intents reads the phrases here as the app
// is built, keyed by their own text, so they are written here; they are the catalogue's
// (`shortcuts.phrase.…` in Localization/strings.json), and Tools/strings/generate.sh fails
// where they are not. Their short titles are the intents' own words.
import AppIntents
import WTUI

/// The app's App Intents: the package's (103 D4).
struct WebTigerAppIntents: AppIntentsPackage {
    static var includedPackages: [any AppIntentsPackage.Type] {
        [WebTigerIntents.self]
    }
}

#if os(iOS)
    /// The App Shortcuts, on the iPhone and the iPad: a new tab; a Space, by its name or chosen;
    /// a private window.
    struct WebTigerShortcuts: AppShortcutsProvider {
        static var appShortcuts: [AppShortcut] {
            AppShortcut(
                intent: NewTabIntent(),
                phrases: ["New tab in \(.applicationName)"],
                shortTitle: "intents.new_tab",
                systemImageName: "plus.square.on.square"
            )
            AppShortcut(
                intent: OpenSpaceIntent(),
                phrases: [
                    "Open \(\.$space) in \(.applicationName)",
                    "Open a Space in \(.applicationName)",
                ],
                shortTitle: "intents.space",
                systemImageName: "square.stack"
            )
            AppShortcut(
                intent: NewPrivateWindowIntent(),
                phrases: ["New private window in \(.applicationName)"],
                shortTitle: "intents.private_window",
                systemImageName: "eye.slash"
            )
        }
    }
#endif
