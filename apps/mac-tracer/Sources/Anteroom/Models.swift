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

struct Item: Decodable {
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
    var readOnly = false
    var agents: [Agent] = []
    var chief: String?
    var goals: [Goal] = []
    var questions: [Question] = []
}

struct Work: Decodable {
    let freshness: String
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

    struct Job: Decodable {
        struct Line: Decodable { let at, kind, text: String }
        let key, title, lane, activity, freshness, status, goal, outcome: String
        let lines: [Line]
    }

    struct Card: Decodable, Identifiable {
        let id, kind, from, title, body, thread: String
        let actions: [String]
    }
}
