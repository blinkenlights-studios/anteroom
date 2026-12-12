import Foundation

func deadline(_ string: String) -> Date {
    let parser = ISO8601DateFormatter()
    if string.contains(".") { parser.formatOptions.insert(.withFractionalSeconds) }
    return parser.date(from: string) ?? .distantPast
}

struct Agent: Decodable, Identifiable {
    let id, source: String
}

struct Goal: Decodable, Identifiable {
    let goalId, chief, until: String
    let members: [String]
    var messages: [Entry] = []
    var id: String { goalId }
    var expired: Bool { deadline(until) <= Date() }

    enum CodingKeys: String, CodingKey { case goalId, chief, until, members }
}

struct Entry: Decodable, Identifiable {
    struct Message: Decodable {
        struct Target: Decodable { let agent, goal: String? }
        let id, kind, from, body, urgency, expiresAt: String
        let to: Target
        let replyTo: String?
    }

    let message: Message
    let delivery: String
    let pickedUp: Bool
    let askId, answer, presidentAnswer, routeError: String?
    var id: String { message.id }

    var status: String {
        if presidentAnswer != nil || answer != nil { return "answered" }
        if pickedUp || delivery == "picked up" { return "read" }
        if message.to.goal != nil { return "posted" }
        if deadline(message.expiresAt) <= Date() { return "expired" }
        switch delivery {
        case "queued", "recorded": return "waiting to deliver"
        case "rung": return "notified"
        case "inbox": return "waiting on you"
        default: return delivery
        }
    }
}

struct Item: Decodable, Equatable {
    struct Key: Codable, Hashable {
        let source, account, object, occurrence: String
        var fields: [String: String] {
            ["source": source, "account": account, "object": object, "occurrence": occurrence]
        }
    }
    let key: Key
    let kind, freshness: String
    let revision: Int
    let askId: String?
}

struct Question: Decodable, Identifiable {
    struct Ask: Decodable {
        let id, source, kind, title, detail, sessionId, expiresAt: String
        let revision: Int
    }

    let key: Item.Key
    let ask: Ask
    struct Render: Decodable {
        struct Choice: Decodable, Identifiable { let id, label: String }
        struct Field: Decodable { let name, kind: String; let label: String?; let options: [String]? }
        let openInSource: Bool
        let actions: [Choice]
        let questions: [Field]?
        let recommended, sourceVersion: String?
    }
    let render: Render?
    let offerHash: String
    let claimed: Bool
    var id: String { ask.id }
    var open: Bool {
        !claimed && !offerHash.isEmpty && ask.kind == "question" &&
        ask.source == "inbox" && key.source == ask.source &&
        ask.sessionId == key.object && deadline(ask.expiresAt) > Date()
    }
}

struct Snapshot {
    var sources: [String: String] = [:]
    var work: Work?
    var readOnly = true
    var cards: [String: Item] = [:]
    var offers: [String: Question] = [:]
    var messages: [SentMessage] = []
    var journal: [Operation] = []
    var watch: Watch?
    var agents: [Agent] = []
    var chief: String?
    var goals: [Goal] = []
    var questions: [Question] = []
}

struct Work: Decodable {
    let freshness: String
    struct Allowance: Decodable { let provider, left, pace, resets: String }
    let allowance: [Allowance]?
    let projects: [Project]
    let chiefCardId: String?
    let cards: [Card]

    struct Project: Decodable {
        let key, name: String
        let counts: [String: Int]
        let latestAt: String?
        let tasks: [Job]

        var summary: String {
            let lanes = ["working", "waiting", "queued", "done"].compactMap { lane -> String? in
                guard let n = counts[lane], n > 0 else { return nil }
                return "\(n) \(lane)"
            }
            return lanes.isEmpty ? "No tasks" : lanes.joined(separator: " · ")
        }
    }

    struct Job: Decodable, Identifiable {
        var id: String { key }
        var crewState: String {
            if lane == "done" || lane == "queued" { return lane }
            return ["running", "starting"].contains(activity) || (lane == "working" && activity.isEmpty) ? "working" : "idle"
        }
        var latest: String? { lines.first?.at }
        struct Line: Decodable { let at, kind, text: String }
        let key, title, lane, activity, freshness, status, goal, outcome: String
        let lines: [Line]
    }

    struct Card: Decodable, Identifiable {
        let id, kind, from, title, body, thread: String
        let actions: [String]
    }
}

struct Watch: Decodable {
    let mode: String
    let shows, tasks, reads: Int?
}

struct SentMessage: Decodable, Identifiable {
    let id, at, kind, text: String
    let task, card: String?
    let receipt: Receipt
}

struct Operation: Decodable, Identifiable {
    let id, source, object, action: String
    let text: String?
    let receipt: Receipt
}

enum InboxRow: Identifiable {
    case question(Question)
    case card(Work.Card)

    var id: String {
        switch self {
        case .question(let q): return q.id
        case .card(let c): return "card/" + c.id
        }
    }
    var title: String {
        switch self {
        case .question(let q): return q.ask.detail
        case .card(let c): return c.title
        }
    }
    var sender: String {
        switch self {
        case .question(let q): return q.ask.title
        case .card(let c): return c.from == "your first mate" ? "First mate" : c.from
        }
    }
    var category: String {
        switch self {
        case .question: return "Urgent"
        case .card(let c): return c.kind == "note" ? "Note" : "Decision"
        }
    }
}

extension Snapshot {
    var projects: [Work.Project] {
        (work?.projects ?? []).sorted { ($0.latestAt ?? "") > ($1.latestAt ?? "") }
    }
    var jobs: [Work.Job] { projects.flatMap(\.tasks) }
    var summary: Work.Card? { work?.cards.first { $0.id == work?.chiefCardId } }
    var inbox: [InboxRow] {
        let rows = work?.cards ?? []
        return rows.filter { $0.kind != "note" }.map(InboxRow.card)
            + questions.map(InboxRow.question) + rows.filter { $0.kind == "note" }.map(InboxRow.card)
    }
    var waiting: [InboxRow] {
        inbox.filter { row in
            switch row {
            case .question: return true
            case .card(let c): return offers[c.id]?.actionable == true
            }
        }
    }
    var fresh: Bool { sources["infinitary"] == "fresh" }
}

extension Question {
    var actionable: Bool {
        !claimed && ask.source == "infinitary" && key.source == ask.source &&
        ask.sessionId == key.object && !offerHash.isEmpty && deadline(ask.expiresAt) > Date()
        && render?.openInSource == false && render?.actions.isEmpty == false
    }
}

extension String {
    var trimmed: String { trimmingCharacters(in: .whitespacesAndNewlines) }
    var validDraft: Bool { (1...2048).contains(trimmed.unicodeScalars.count) && !contains("\0") }
    func matches(_ query: String) -> Bool { query.trimmed.isEmpty || localizedCaseInsensitiveContains(query.trimmed) }
}

private let displayDate: DateFormatter = {
    let format = DateFormatter()
    format.locale = Locale(identifier: "en_US_POSIX")
    format.dateFormat = "MMM d, h:mm a"
    return format
}()

func timestamp(_ string: String) -> String {
    let date = deadline(string)
    return date == .distantPast ? "Time unavailable" : displayDate.string(from: date)
}

func age(_ string: String) -> String {
    let date = deadline(string)
    let minutes = Int(-date.timeIntervalSinceNow / 60)
    if minutes < 1 { return "Just now" }
    if minutes < 60 { return "\(minutes)m ago" }
    if minutes < 1440 { return "\(minutes / 60)h ago" }
    return timestamp(string)
}
