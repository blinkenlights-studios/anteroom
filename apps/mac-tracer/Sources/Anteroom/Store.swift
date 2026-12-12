import Foundation
import Observation

enum Page: String, CaseIterable {
    case agents = "Agents", inbox = "Inbox", cockpit = "Cockpit", panels = "Panels", more = "More"

    var symbol: String {
        switch self {
        case .agents: return "person.2"
        case .inbox: return "tray"
        case .cockpit: return "chart.bar.xaxis"
        case .panels: return "rectangle.split.2x2"
        case .more: return "ellipsis"
        }
    }
}

enum Dialog { case search, alerts, task, live }
enum SectionName: String, CaseIterable {
    case account = "President", chief = "Chief of staff", receipts = "Receipts", journal = "Journal"
    case policy = "Grants & policy", sources = "Sources", devices = "Devices & sync"
    case catalog = "Marketplace", settings = "Settings"
}

@MainActor @Observable
final class Store {
    private let core: Core?
    private var seen: Set<String>?
    private var loading = false
    var onInboxChange: (Int?, [String]) -> Void = { _, _ in }
    var snapshot = Snapshot()
    var page = Page.agents
    var dialog: Dialog?
    var section = SectionName.settings
    var showExpired = false
    var directory = false
    var completed = false
    var goalID: String?
    var taskKey: String?
    var contextCard: String?
    var taskProject = ""
    var selectedID: String?
    var inline = false
    var listMode = false
    var filter = "All"
    var query = ""
    var search = ""
    var drafts: [String: String] = [:]
    var review: Review?
    var pending: Review?
    var staged: Review?
    var sending = false
    var pollingReceipt = false
    var notice: String?
    var offline: String? = "Connecting to the local core…"
    var selectedPanel = "Waiting on me"
    var panels: [String] {
        didSet { preferences.set(panels, forKey: "panels") }
    }
    var pins: [String] {
        didSet { preferences.set(pins, forKey: "pins") }
    }
    let preferences: UserDefaults
    let voice = Voice()
    var callID: UUID?
    var turns: [(String, String)] = []
    var callStatus = ""
    var autoListen = true

    init(directory: URL?, preferences: UserDefaults = .standard) {
        core = directory.map(Core.init)
        self.preferences = preferences
        panels = preferences.stringArray(forKey: "panels") ?? ["Waiting on me", "Working crews"]
        pins = preferences.stringArray(forKey: "pins") ?? ["Waiting on me"]
    }

    var goals: [Goal] { snapshot.goals.filter { showExpired || !$0.expired } }
    var goal: Goal? { goals.first { $0.id == goalID } }
    var job: Work.Job? { snapshot.jobs.first { $0.key == taskKey } }
    var rows: [InboxRow] {
        snapshot.inbox.filter { row in
            (filter == "All" || filter == row.category) && "\(row.sender) \(row.title)".matches(query)
        }
    }
    var selected: InboxRow? { rows.first { $0.id == selectedID } ?? rows.first }
    var available: Bool { !snapshot.readOnly && offline == nil && pending == nil && staged == nil && review == nil }
    var canMessage: Bool { available && snapshot.fresh }

    func navigate(_ destination: Page, id: String? = nil) {
        dismiss()
        page = destination
        if destination == .inbox {
            filter = "All"
            query = ""
            selectedID = id ?? snapshot.inbox.first?.id
        }
        if destination == .agents {
            directory = false
            completed = false
            contextCard = nil
            taskKey = nil
            inline = false
            goalID = id
            if snapshot.goals.contains(where: { $0.id == id && $0.expired }) { showExpired = true }
        }
    }

    func openTask(_ key: String) {
        navigate(.agents)
        taskKey = key
    }

    func openCard(_ id: String) { navigate(.inbox, id: "card/" + id) }

    func more(_ name: SectionName) {
        navigate(.more)
        section = name
    }

    func present(_ destination: Dialog) {
        dismiss()
        search = ""
        dialog = destination
        if destination == .live {
            turns = []
            autoListen = true
            callID = UUID()
            callStatus = "Speak or type. Review each turn before sending."
            listen()
        }
    }

    func dismiss() {
        voice.stop()
        if callID != nil {
            if staged?.call == callID { undo() }
            callID = nil
            drafts["call"] = nil
        }
        review = nil
        dialog = nil
    }

    func refresh() async {
        guard let core else {
            offline = "Launch Anteroom with your core’s data directory."
            return
        }
        guard !loading, !sending else { return }
        loading = true
        defer { loading = false }
        do {
            let next = try await core.load()
            guard !sending else { return }
            snapshot = next
            offline = nil
            if page == .inbox { selectedID = selected?.id }
            if let current = review ?? staged, !currentValid(current) {
                review = nil
                staged = nil
                notice = "The destination changed. Review your draft again."
            }
            if !next.fresh || next.readOnly { voice.stop() }
            if let key = taskKey, !next.jobs.contains(where: { $0.key == key }) {
                voice.cancelRecording()
                taskKey = nil
                notice = "The selected task is no longer available. Review the destination."
            }
            let ids = next.questions.map(\.id)
            let arrivals = ids.filter { seen?.contains($0) == false }
            seen = (seen ?? []).union(ids)
            onInboxChange(next.waiting.count, arrivals)
        } catch {
            offline = error.localizedDescription
            review = nil
            staged = nil
            voice.stop()
            onInboxChange(nil, [])
        }
    }

    func startReview(_ make: () throws -> Review) {
        guard available else { return }
        do {
            let proposal = try make()
            guard currentValid(proposal) else { throw ScreenError.invalid("Refresh this item before sending.") }
            voice.cancelRecording()
            notice = nil
            review = proposal
        } catch { notice = error.localizedDescription }
    }

    private func currentValid(_ proposal: Review) -> Bool {
        guard !snapshot.readOnly, offline == nil else { return false }
        if let q = proposal.question {
            let current = q.key.source == "inbox" ? snapshot.questions.first { $0.id == q.id } : snapshot.offers[q.key.object]
            return current?.offerHash == q.offerHash && (current?.open == true || current?.actionable == true)
        }
        if let card = proposal.card, snapshot.cards[card.key.object] != card { return false }
        if let task = proposal.task, !snapshot.jobs.contains(where: { $0.key == task && $0.freshness == "fresh" }) { return false }
        return snapshot.fresh && (proposal.call == nil || proposal.call == callID)
    }

    func confirm() async {
        guard let core, let proposal = review, !sending, pending == nil,
              staged == nil, currentValid(proposal) else { return }
        review = nil
        if proposal.undoable {
            staged = proposal
            if dialog == .task { dialog = nil }
            try? await Task.sleep(for: .seconds(3))
            guard staged?.id == proposal.id else { return }
            staged = nil
            guard !Task.isCancelled, currentValid(proposal) else { return }
        }
        pending = proposal
        sending = true
        do {
            var result = try await core.confirm(proposal)
            // A bounded wait never resubmits the message or blocks the main actor.
            if proposal.call == callID, callID != nil {
                turns.append(("President", proposal.text))
                callStatus = "Waiting for the first mate…"
            }
            sending = false
            pollingReceipt = true
            for _ in 0..<120 {
                guard result?.state == "waiting", !Task.isCancelled else { break }
                try? await Task.sleep(for: .milliseconds(500))
                result = try? await core.receipt(proposal.id)
            }
            pollingReceipt = false
            applyReceipt(result)
        } catch {
            pending = nil
            notice = "Couldn’t send. \(error.localizedDescription)"
            callStatus = notice ?? ""
        }
        sending = false
        await refresh()
    }

    func undo() {
        guard let staged else { return }
        self.staged = nil
        if staged.draftKey == "task" { dialog = .task }
        notice = "Undone. Your draft is ready to edit."
    }

    func checkReceipt() async {
        guard let core, let pending, !sending, !pollingReceipt else { return }
        sending = true
        applyReceipt(try? await core.receipt(pending.id))
        sending = false
        await refresh()
    }

    func applyReceipt(_ result: Receipt?) {
        guard let proposal = pending else { return }
        // Once the message worker exits, an unknown delivery stays in the Journal.
        // A missing response still needs a lookup by the original ID.
        if proposal.op == "message", result?.state == "unknown" {
            pending = nil
            if let key = proposal.draftKey { drafts[key] = nil }
            let warning = "Delivery unconfirmed. Check with the recipient before sending again."
            notice = warning
            if let call = proposal.call, call == callID { callStatus = warning }
            return
        }
        guard let result, result.state != "unknown", result.state != "waiting" else {
            callStatus = "Outcome unknown. Check the receipt before continuing."
            return
        }
        guard result.level == "picked up" || result.level == "rung" else {
            if let state = result.state {
                notice = "Couldn’t send. \(state)"
                pending = nil
            }
            return
        }
        pending = nil
        if let key = proposal.draftKey { drafts[key] = nil }
        if let call = proposal.call {
            guard call == callID else { return }
            if let reply = result.reply {
                turns.append(("First mate", reply))
                callStatus = "Your turn"
                voice.speak(reply) { [weak self] in
                    guard let self, self.callID == call, self.autoListen,
                          self.drafts["call", default: ""].isEmpty else { return }
                    self.listen()
                }
            } else {
                callStatus = "Message accepted. No spoken answer returned."
            }
        } else if proposal.op == "reply", let q = proposal.question {
            notice = "Answer posted to \(q.key.object)."
            navigate(.agents, id: q.key.object)
        } else {
            notice = "\(proposal.destination) · \(result.status)"
            if proposal.draftKey == "task" { taskProject = ""; navigate(.agents) }
            if proposal.op == "message" { contextCard = nil }
        }
    }

    func listen() {
        guard callID != nil, canMessage else { return }
        dictate("call", handsFree: true)
    }

    func dictate(_ key: String, handsFree: Bool = false) {
        guard canMessage else { return }
        let prior = drafts[key] ?? ""
        voice.begin(field: key, handsFree: handsFree) { [weak self] words in
            guard let self, (self.drafts[key] ?? "") == prior else { return }
            self.drafts[key] = [prior, words].filter { !$0.isEmpty }.joined(separator: " ")
        }
    }
}
