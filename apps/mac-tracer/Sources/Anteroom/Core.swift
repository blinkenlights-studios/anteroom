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
    let level, state: String?
}

// Keep blocking Unix I/O off the main actor and serialize polling with confirmations.
actor Core {
    private struct Owner: Decodable { let pid: Int }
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

    private func ready() throws {
        let reader: Owner = try socket.request("ready")
        let writer: Owner = try socket.request("ready", on: .decision)
        guard reader.pid > 0, reader.pid == writer.pid else {
            throw ScreenError.invalid("Waiting for the core to finish starting.")
        }
    }

    private func detail(_ key: Item.Key, revision: Int) throws -> Question {
        let q: Question = try socket.request("detail", ["key": key.fields, "revision": revision])
        guard q.key == key, q.ask.revision == revision else { throw ScreenError.refused("superseded") }
        return q
    }

    func load() throws -> Snapshot {
        try ready()
        let sources: [String: String] = try socket.request("sources")
        var result = Snapshot(sources: sources)
        if sources["infinitary"] != nil {
            // Older tracers can still serve questions without a work projection.
            do { result.work = try socket.request("work") as Work }
            catch ScreenError.refused("refused") { result.work = nil }
        }
        guard sources["inbox"] != nil else { return result }

        let roster: Roster = try socket.request("roster")
        result.readOnly = roster.readOnly == true
        result.agents = roster.agents
        result.chief = roster.chief
        result.goals = try roster.goals.map { goal in
            var goal = goal
            let thread: Thread = try socket.request("thread", ["goalId": goal.id])
            goal.messages = thread.messages
            return goal
        }
        guard sources["inbox"] == "fresh" else { throw ScreenError.invalid("Inbox is out of date.") }
        let rows: Rows = try socket.request("snapshot")
        for row in rows.items where row.kind == "ask" && row.key.source == "inbox" && row.freshness == "fresh" {
            do {
                let question = try detail(row.key, revision: row.revision)
                if question.id == row.askId && question.open {
                    result.questions.append(question)
                }
            } catch ScreenError.refused(let reason) where ["expired", "superseded"].contains(reason) {
                continue // Another screen may have answered between snapshot and detail.
            }
        }
        return result
    }

    func confirm(_ reply: Reply) throws -> Receipt? {
        try ready()
        let question = reply.question
        let current = try detail(question.key, revision: question.ask.revision)
        guard current.open, current.id == question.id, current.offerHash == question.offerHash else {
            throw ScreenError.refused("The question changed. Review it again.")
        }
        do {
            let result: Receipt = try socket.request("reply", ["body": reply.body], on: .decision)
            if result.state != "unknown" { return result }
        } catch ScreenError.refused(let reason) where reason != "unknown" {
            throw ScreenError.refused(reason)
        } catch {
            // The operation may have reached the core. Never submit it a second time.
        }
        return try? receipt(reply.id)
    }

    func receipt(_ id: String) throws -> Receipt {
        try socket.request("receipt", ["id": id])
    }
}
