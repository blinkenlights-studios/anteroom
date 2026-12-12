import CryptoKit
import Foundation

/// Freeze the exact bytes at Review. After Confirm a lost response is resolved by ID.
struct Reply {
    let question: Question
    let text: String
    let id = UUID().uuidString
    let body: String

    init(question: Question, draft: String) throws {
        self.question = question
        text = draft.trimmingCharacters(in: .whitespacesAndNewlines)
        guard (1...2048).contains(text.unicodeScalars.count), question.open else {
            throw ScreenError.invalid("Check your answer and the question’s deadline.")
        }
        let ask = question.ask
        var fields: [String: Any] = [
            "version": 1, "recipient": ask.source, "session": ask.sessionId,
            "revision": ask.revision, "expiresAt": ask.expiresAt, "askId": ask.id,
            "occurrence": question.key.occurrence, "question": ask.title, "text": text
        ]
        let canonical = try JSONSerialization.data(withJSONObject: fields, options: [.sortedKeys, .withoutEscapingSlashes])
        fields["hash"] = SHA256.hash(data: canonical).map { String(format: "%02x", $0) }.joined()
        fields["reviewed"] = true
        let request: [String: Any] = ["version": 1, "operationId": id, "draft": fields]
        body = String(decoding: try JSONSerialization.data(withJSONObject: request), as: UTF8.self)
    }
}

struct Receipt: Decodable {
    let level, state, reply: String?
    var status: String {
        if state == "waiting" { return "Waiting for response" }
        if level == "rung" { return reply == nil ? "Notified" : "Replied" }
        if level == "picked up" { return "Read" }
        return (state ?? level ?? "Unknown").capitalized
    }
}

/// The preview and the socket write share immutable request bytes.
struct Review: Identifiable {
    let id, op, body, title, destination, text: String
    let draftKey: String?
    let question: Question?
    let card: Item?
    let task: String?
    let call: UUID?

    var undoable: Bool { op == "message" && draftKey != nil && draftKey?.hasPrefix("reply/") == false }

    init(answer: Reply) {
        id = answer.id
        op = "reply"
        body = answer.body
        title = "Review your answer"
        destination = answer.question.ask.title
        text = answer.text
        draftKey = answer.question.id
        question = answer.question
        card = nil
        task = nil
        call = nil
    }

    init(action: Question.Render.Choice, offer: Question, fields: [String: [String]]) throws {
        guard offer.actionable, offer.render?.actions.contains(where: { $0.id == action.id }) == true else {
            throw ScreenError.refused("The offer is no longer available.")
        }
        id = UUID().uuidString
        title = "Review decision"
        destination = "\(offer.ask.title) · \(offer.key.object) · \(offer.render?.sourceVersion ?? "")"
        text = (["\(action.label) · \(action.id)"] + fields.keys.sorted().map {
            "\($0) = \(fields[$0, default: []].joined(separator: ", "))"
        }).joined(separator: "\n")
        let target: [String: Any] = ["key": offer.key.fields, "revision": offer.ask.revision,
                                     "askId": offer.id, "expiresAt": offer.ask.expiresAt]
        var data: [String: Any] = ["version": 1, "operationId": id, "target": target]
        if offer.render?.questions?.isEmpty == false {
            op = "form"
            data["offerHash"] = offer.offerHash
            data["action"] = action.id
            data["answers"] = fields
            data["reviewed"] = true
        } else {
            op = "decide"
            data["caller"] = ["kind": "screen", "deviceId": "local-screen"]
            data["channel"] = "decision"
            data["decision"] = ["scope": "one-shot", "choice": action.id]
        }
        body = String(decoding: try JSONSerialization.data(withJSONObject: data), as: UTF8.self)
        draftKey = nil
        question = offer
        card = nil
        task = nil
        call = nil
    }

    init(draft: String, key: String, task: String? = nil, card: Item? = nil, call: UUID? = nil) throws {
        let reply = key.hasPrefix("reply/")
        guard draft.validDraft, !draft.trimmed.hasPrefix("-"), !reply || card != nil else {
            throw ScreenError.invalid("Use 1–2,048 characters. Start the message with words.")
        }
        id = "msg-" + UUID().uuidString
        op = "message"
        title = reply ? "Review card reply" : key == "task" ? "Preview task" : call == nil ? "Review message" : "Review voice turn"
        text = draft.trimmed
        destination = ([reply ? "Card thread" : "First mate", task, card?.key.object].compactMap { $0 }).joined(separator: " · ")
        draftKey = key
        question = nil
        self.card = card
        self.task = task
        self.call = call
        var data: [String: Any] = ["version": 1, "operationId": id, "reviewed": true,
                                   "kind": reply ? "cardReply" : "say", "text": text]
        if let card { data["card"] = ["key": card.key.fields, "revision": card.revision] as [String: Any] }
        if let task { data["task"] = task }
        if call != nil { data["wait"] = true }
        body = String(decoding: try JSONSerialization.data(withJSONObject: data), as: UTF8.self)
    }
}

actor Core {
    private struct Owner: Decodable { let pid: Int; let actions: Bool? }
    private struct Rows: Decodable { let items: [Item] }
    private struct Roster: Decodable {
        let chief: String
        let readOnly: Bool?
        let agents: [Agent]
        let goals: [Goal]
    }
    private struct Thread: Decodable { let messages: [Entry] }
    private let socket: ScreenSocket

    init(directory: URL) { socket = ScreenSocket(directory: directory) }

    private func ready() throws -> Bool {
        let reader: Owner = try socket.request("ready")
        let writer: Owner = try socket.request("ready", on: .decision)
        guard reader.pid > 0, reader.pid == writer.pid else {
            throw ScreenError.invalid("Waiting for the core to finish starting.")
        }
        return reader.actions == true && writer.actions == true
    }

    private func detail(_ key: Item.Key, revision: Int) throws -> Question {
        let q: Question = try socket.request("detail", ["key": key.fields, "revision": revision])
        guard q.key == key, q.ask.revision == revision else { throw ScreenError.refused("superseded") }
        return q
    }

    func load() throws -> Snapshot {
        let enabled = try ready()
        let sources: [String: String] = try socket.request("sources")
        var result = Snapshot(sources: sources, readOnly: !enabled)
        result.journal = try socket.request("journal")
        if sources["infinitary"] != nil {
            result.work = try socket.request("work")
            result.watch = try socket.request("watch")
            result.messages = try socket.request("messages")
        }
        if sources["inbox"] != nil {
            let roster: Roster = try socket.request("roster")
            result.readOnly = !enabled || roster.readOnly == true
            result.agents = roster.agents
            result.chief = roster.chief
            result.goals = try roster.goals.map { goal in
                var goal = goal
                let thread: Thread = try socket.request("thread", ["goalId": goal.id])
                goal.messages = thread.messages
                return goal
            }
        }
        let rows: Rows = try socket.request("snapshot")
        for row in rows.items where row.freshness == "fresh" && sources[row.key.source] == "fresh" {
            if row.key.source == "infinitary" {
                guard let card = result.work?.cards.first(where: { $0.id == row.key.object }) else { continue }
                if row.kind == "note" {
                    guard card.kind == "note" else { continue }
                }
                result.cards[row.key.object] = row
            }
            guard row.kind == "ask", ["infinitary", "inbox"].contains(row.key.source) else { continue }
            do {
                let q = try detail(row.key, revision: row.revision)
                guard q.id == row.askId else { continue }
                if q.open { result.questions.append(q) }
                if q.key.source == "infinitary" {
                    guard !q.claimed, let card = result.work?.cards.first(where: { $0.id == q.key.object }),
                          card.title == q.ask.title, card.body == q.ask.detail else {
                        result.cards[q.key.object] = nil
                        continue
                    }
                    result.offers[q.key.object] = q
                }
            } catch ScreenError.refused(let reason) where ["expired", "superseded", "stale"].contains(reason) {
                result.cards[row.key.object] = nil
            }
        }
        return result
    }

    func confirm(_ review: Review) throws -> Receipt? {
        guard try ready() else { throw ScreenError.refused("The core is read-only.") }
        if let q = review.question {
            let current = try detail(q.key, revision: q.ask.revision)
            guard current.open || current.actionable, current.id == q.id, current.offerHash == q.offerHash else {
                throw ScreenError.refused("The offer changed. Review it again.")
            }
        }
        do {
            let result: Receipt = try socket.request(review.op, ["body": review.body], on: .decision)
            if result.state != "unknown" { return result }
        } catch ScreenError.refused(let reason) where reason != "unknown" {
            throw ScreenError.refused(reason)
        } catch {
            // A lost response must never cause a second submission.
        }
        return try? receipt(review.id)
    }

    func receipt(_ id: String) throws -> Receipt {
        try socket.request("receipt", ["id": id])
    }
}
