// The Mac's Services menu (108): what another app's selected text can be handed to WebTiger for,
// from that app's Services menu. "Open in WebTiger" shares the text, as another app shares it
// on Android (107); "Search With WebTiger" searches for it (028). AppKit hands the app the text
// on a pasteboard, which is read at once; it is then asked of the session as an ask from outside
// the app (103), of the window that takes what comes from outside. What opens, and what is
// searched for, is the core's to say: nothing is made of the text here.
#if os(macOS)
    public import AppKit

    /// The object AppKit asks to perform the app's services: the messages the app's `Info.plist`
    /// names for them (`NSServices`, written in `project.yml`).
    public final class ServicesOffered: NSObject, Sendable {
        /// What a service asks of the app: an ask from outside it (103).
        let ask: @MainActor @Sendable (OutsideAsk) -> Void

        init(ask: @escaping @MainActor @Sendable (OutsideAsk) -> Void) {
            self.ask = ask
        }

        /// "Open in WebTiger": the text is shared with WebTiger (107).
        @objc(openShared:userData:error:)
        func openShared(_ pasteboard: NSPasteboard, userData _: String?, error _: AutoreleasingUnsafeMutablePointer<NSString?>) {
            hand(pasteboard) { .shared($0) }
        }

        /// "Search With WebTiger": the text is searched for (028).
        @objc(searchWords:userData:error:)
        func searchWords(_ pasteboard: NSPasteboard, userData _: String?, error _: AutoreleasingUnsafeMutablePointer<NSString?>) {
            hand(pasteboard) { .words($0) }
        }

        /// Reads the text at once, while the pasteboard is the app's, and asks it: at once on the
        /// main thread, where AppKit asks for a service, and otherwise on the main actor as soon
        /// as it is free.
        private func hand(_ pasteboard: NSPasteboard, as make: (String) -> OutsideAsk) {
            guard let text = SharedText.carried(pasteboard.string(forType: .string)) else { return }
            let asked = make(text)
            if Thread.isMainThread {
                MainActor.assumeIsolated { ask(asked) }
            } else {
                let ask = ask
                Task { @MainActor in ask(asked) }
            }
        }
    }

    public extension ServicesOffered {
        /// Gives AppKit the app's services as it finishes launching, where Apple's documents say
        /// to give them, asking the session the app's intents ask (103 §3.4), which the app has
        /// by then. Once, however often it is called.
        @MainActor
        static func offerAsTheAppFinishesLaunching() {
            guard launching == nil else { return }
            launching = NotificationCenter.default.addObserver(
                forName: NSApplication.didFinishLaunchingNotification, object: nil, queue: .main
            ) { _ in
                MainActor.assumeIsolated {
                    offer(asking: BrowserSession.forIntents)
                }
            }
        }
    }

    extension ServicesOffered {
        /// What waits for the app to finish launching, to give AppKit its services.
        @MainActor private static var launching: (any NSObjectProtocol)?

        /// Gives AppKit the app's services, asking `session`. Nothing where the core did not
        /// start: no service is offered by an app that cannot perform it.
        @MainActor
        static func offer(asking session: BrowserSession?) {
            guard let session else { return }
            NSApplication.shared.servicesProvider = ServicesOffered { asked in
                Task { _ = await session.ask(asked) }
            }
        }

        /// Hands the app's services what fake mode asks of them (108), as AppKit hands them what
        /// another app's selection gave: on a pasteboard of the app's own, never the person's,
        /// let go once read. Where the app gave AppKit no services, nothing is asked, as nothing
        /// would be from another app. False for an ask that is not the services'.
        @MainActor
        static func handAsAppKitDoes(_ ask: OutsideAsk) -> Bool {
            let text: String
            switch ask {
            case let .shared(shared): text = shared
            case let .words(words): text = words
            default: return false
            }
            guard let offered = NSApplication.shared.servicesProvider as? ServicesOffered else { return true }
            let pasteboard = NSPasteboard.withUniqueName()
            defer { pasteboard.releaseGlobally() }
            pasteboard.clearContents()
            pasteboard.setString(text, forType: .string)
            var error: NSString?
            if case .shared = ask {
                offered.openShared(pasteboard, userData: nil, error: &error)
            } else {
                offered.searchWords(pasteboard, userData: nil, error: &error)
            }
            return true
        }
    }

    /// What a service hands on of the text another app gave it (108): at the most as many
    /// characters as Android carries (107 §5), and never a part of a word. A longer text is cut
    /// where a word ends, since a part of an address is another address (031).
    enum SharedText {
        /// How many characters are carried at the most, counted as Android counts them.
        static let mostCarried = 8000

        /// The text as far as it is carried. Nil for none, for nothing but white space, and for
        /// a first word longer than is carried.
        static func carried(_ text: String?) -> String? {
            guard let text else { return nil }
            let units = Array(text.utf16.prefix(mostCarried + 1))
            var kept = text
            if units.count > mostCarried {
                // The last space or line's end at or before the most that is carried: what is
                // before it is whole words.
                let ends: Set<UInt16> = [0x20, 0x09, 0x0A, 0x0D]
                guard let end = (1 ... mostCarried).reversed().first(where: { ends.contains(units[$0]) }) else {
                    return nil
                }
                kept = String(decoding: units[..<end], as: UTF16.self)
            }
            return kept.allSatisfy(\.isWhitespace) ? nil : kept
        }
    }
#endif
