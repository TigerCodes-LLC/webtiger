// The page of lists (081 §3.5), its model: the lists a person added to Guard as the core has
// them, the address being typed, and what the core says of each. Which address is a list's,
// what a list is called, how many of its lines are rules, and when it is fetched are the
// core's to say: the shell asks.
import Foundation
import Observation
import WTContract
import WTCoreClient

/// One thing the page says of a list, under its address.
enum ListLine: Hashable {
    /// It is being fetched now.
    case fetching
    /// Why its last fetch failed, by the core's code.
    case failed(String)
    /// How many of its lines are rules in force here.
    case inForce(UInt32)
    /// How many are lines Guard cannot use here.
    case unused(UInt32)
    /// When it last arrived, in milliseconds since 1970.
    case fetched(Int64)
    /// It has never arrived, and is not on its way.
    case never
}

@MainActor
@Observable
final class GuardListsModel {
    /// The lists as the core has them, in the order they were added.
    private(set) var lists: [WTGuardList] = []
    /// What is in the field: an address, the person's to type.
    var address = ""
    /// The core has said what the lists are. Until then nothing is said of them: a page that
    /// is empty because nobody has answered does not say "no lists".
    private(set) var loaded = false
    /// Why the core would not take the address, by its code; nothing when it did, or when
    /// nothing has been sent.
    private(set) var refusal: String?
    /// An address is on its way to the core.
    private(set) var isAdding = false

    private let core: any CoreClient
    /// How long the page waits before it asks again, while a list is being fetched: there is
    /// no topic for lists (081 §4), and what the core says of one that is on its way changes
    /// with nobody pressing anything.
    private let again: Duration
    /// Counts what was asked: an answer to anything but the last question is out of date.
    private var asked = 0
    /// The wait before the next question, while one is due.
    private var waiting: Task<Void, Never>?

    init(core: any CoreClient, again: Duration = .milliseconds(500)) {
        self.core = core
        self.again = again
    }

    /// A model as a picture of the page (004): what a core said, what is in the field, and
    /// why an address was refused, with nothing asked of anybody.
    init(core: any CoreClient, lists: [WTGuardList], address: String, refusal: String?) {
        self.core = core
        again = .milliseconds(500)
        self.lists = lists
        self.address = address
        self.refusal = refusal
        loaded = true
    }

    /// There is something in the field to send, and nothing on its way. Whether it is an
    /// address is the core's to say.
    var canAdd: Bool {
        loaded && !isAdding && !address.isEmpty
    }

    /// The core has said there are no lists. Until it has answered, the page says nothing of
    /// lists: not that there are none.
    var saysNone: Bool {
        loaded && lists.isEmpty
    }

    /// There is a list to ask for again: one that is on.
    var canUpdate: Bool {
        lists.contains(where: \.on)
    }

    /// Asks the core what the lists are. While one of them is being fetched, asks again in a
    /// while, until none is.
    func reload() {
        asked += 1
        let question = asked
        waiting?.cancel()
        waiting = nil
        let answer = core.send(.queryGuardLists(WTQueryGuardLists()))
        Task { [weak self] in
            guard case let .guardLists(said) = try? await answer.value, let self, question == asked else { return }
            lists = said.lists
            loaded = true
            if said.lists.contains(where: \.fetching) {
                waiting = Task { [weak self, again] in
                    try? await Task.sleep(for: again)
                    guard !Task.isCancelled else { return }
                    self?.reload()
                }
            }
        }
    }

    /// The page is gone: nothing more is asked.
    func stop() {
        asked += 1
        waiting?.cancel()
        waiting = nil
    }

    /// Sends what is in the field, as it was typed. Taken, the field is emptied and the core
    /// is asked what the lists are: the new one is among them, being fetched. Refused,
    /// nothing has changed, and what was typed stays in the field.
    func add() {
        guard canAdd else { return }
        let sent = address
        var add = WTAddGuardList()
        add.address = sent
        isAdding = true
        refusal = nil
        let answer = core.send(.addGuardList(add))
        Task { [weak self] in
            var refused: String?
            do {
                switch try await answer.value {
                case .guardListAdded: break
                // A core says no by throwing; one that answers with the error says the same.
                case let .error(error): refused = error.code
                default: refused = "guard.list_not_added"
                }
            } catch let CoreError.refused(code, _) {
                refused = code
            } catch {
                refused = "guard.list_not_added"
            }
            guard let self else { return }
            isAdding = false
            refusal = refused
            if refused == nil {
                // (Unless something else has been typed since.)
                if address == sent {
                    address = ""
                }
                reload()
            }
        }
    }

    /// Turns a list on, or off: said at once, and then as the core says it.
    func turn(_ id: UInt64, on: Bool) {
        if let index = lists.firstIndex(where: { $0.id == id }) {
            lists[index].on = on
        }
        var set = WTSetGuardListOn()
        set.id = id
        set.on = on
        ask(.setGuardListOn(set))
    }

    /// Takes a list away: gone at once, and then as the core says.
    func remove(_ id: UInt64) {
        lists.removeAll { $0.id == id }
        var remove = WTRemoveGuardList()
        remove.id = id
        ask(.removeGuardList(remove))
    }

    /// Has every list that is on fetched again now.
    func update() {
        guard canUpdate else { return }
        ask(.refreshGuardLists(WTRefreshGuardLists()))
    }

    /// Asks the core for something that changes the lists, and then, whatever it answered,
    /// what the lists are. What was asked before this is out of date from now; and where
    /// something more was asked before this is answered, or the page has gone, the lists
    /// are that one's to ask for, or nobody's. (A wait that is due asks as it would have:
    /// its question is put after this one, and so is answered with what this one changed.)
    private func ask(_ request: WTRequest.OneOf_Kind) {
        asked += 1
        let question = asked
        let answer = core.send(request)
        Task { [weak self] in
            _ = try? await answer.value
            guard let self, question == asked else { return }
            reload()
        }
    }

    /// What the page says of a list, in order: that it is being fetched, or why it could not
    /// be; how many of its lines are rules here, and how many are not, when there are any;
    /// and when it last arrived, or that it never has. The core counts a list by itself, on
    /// or off: of one that is off nothing is said to be in force, for nothing of it is.
    nonisolated static func lines(of list: WTGuardList) -> [ListLine] {
        var lines: [ListLine] = []
        if list.fetching {
            lines.append(.fetching)
        } else if !list.error.isEmpty {
            lines.append(.failed(list.error))
        }
        if list.fetchedAt > 0 {
            if list.on {
                lines.append(.inForce(list.inForce))
                if list.unused > 0 {
                    lines.append(.unused(list.unused))
                }
            }
            lines.append(.fetched(list.fetchedAt))
        } else if !list.fetching {
            lines.append(.never)
        }
        return lines
    }

    /// The words for a code: its own, or `fallback`'s where no more is known. Never the
    /// code's text.
    static func words(for code: String, else fallback: Word, _ locale: Locale = .current) -> String {
        (Word(named: "error." + code) ?? fallback).string(locale)
    }
}

extension BrowserModel {
    /// Opens the page of lists (081): from Guard's panel, or from the command bar, where no
    /// page need be open.
    func openGuardLists() {
        asksForLists = true
    }

    func closeGuardLists() {
        asksForLists = false
    }
}
