import Foundation
import Observation

enum Page: String, CaseIterable {
    case agents = "Agents", inbox = "Inbox", work = "Work"

    var symbol: String {
        switch self {
        case .agents: return "person.2"
        case .inbox: return "tray"
        case .work: return "briefcase"
        }
    }
}

@MainActor @Observable
final class Store {
    private let core: Core?
    private var seen: Set<String>?
    private var loading = false
    var onInboxChange: (Int?, [String]) -> Void = { _, _ in }
    var snapshot = Snapshot()
    var page = Page.agents
    var showExpired = false
    var goalID: String?
    var questionID: String?
    var projectKey: String?
    var taskKey: String?
    var cardID: String?
    var showingCards = false
    var drafts: [String: String] = [:]
    var review: Reply?
    var pending: Reply?
    var sending = false
    var notice: String?
    var offline: String? = "Connecting to the local core…"

    init(directory: URL?) {
        core = directory.map(Core.init)
    }

    var goals: [Goal] { snapshot.goals.filter { showExpired || !$0.expired } }
    var goal: Goal? { goals.first { $0.id == goalID } ?? goals.first }
    var question: Question? {
        snapshot.questions.first { $0.id == questionID } ?? snapshot.questions.first
    }

    func navigate(_ destination: Page, id: String? = nil) {
        review = nil
        page = destination
        if destination == .inbox, let id { questionID = id }
        if destination == .agents, let id {
            goalID = id
            if snapshot.goals.contains(where: { $0.id == id && $0.expired }) { showExpired = true }
        }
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
            // Keep the current draft and review attached to the same question across reordering.
            questionID = question?.id
            if let review, next.readOnly || questionID != review.question.id || question?.offerHash != review.question.offerHash {
                self.review = nil
                notice = "The question changed or closed. Your answer wasn’t sent."
            }
            offline = nil
            // ask_president is always urgent. The first successful read establishes a baseline.
            let ids = next.questions.map(\.id)
            let arrivals = ids.filter { seen?.contains($0) == false }
            seen = (seen ?? []).union(ids)
            onInboxChange(ids.count, arrivals)
        } catch {
            offline = error.localizedDescription
            review = nil
            onInboxChange(nil, [])
        }
    }

    func startReview(_ q: Question) {
        guard !snapshot.readOnly, pending == nil, offline == nil, q.id == question?.id else { return }
        notice = nil
        do { review = try Reply(question: q, draft: drafts[q.id] ?? "") }
        catch { notice = error.localizedDescription }
    }

    func confirm() async {
        guard let core, let reply = review, !snapshot.readOnly, !sending, pending == nil,
              offline == nil, question?.id == reply.question.id,
              question?.offerHash == reply.question.offerHash else { return }
        review = nil
        pending = reply
        sending = true
        do { finish(try await core.confirm(reply)) }
        catch {
            pending = nil
            notice = "Couldn’t send your answer. \(error.localizedDescription)"
        }
        sending = false
        await refresh()
    }

    func checkReceipt() async {
        guard let core, let pending, !sending else { return }
        sending = true
        finish(try? await core.receipt(pending.id))
        sending = false
        await refresh()
    }

    private func finish(_ receipt: Receipt?) {
        guard let reply = pending, let receipt, receipt.state != "unknown" else { return }
        if let state = receipt.state {
            notice = "Couldn’t send your answer. \(state)"
        } else if receipt.level == "picked up" {
            drafts.removeValue(forKey: reply.question.id)
            notice = "Answer posted to \(reply.question.key.object)."
            navigate(.agents, id: reply.question.key.object)
        } else { return }
        pending = nil
    }
}
