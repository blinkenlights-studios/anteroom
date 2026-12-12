import XCTest
@testable import Anteroom

final class ReviewTests: XCTestCase {
    func testReviewKeepsTheExactContextAndWords() throws {
        let text = "  \nCheck the bridge.\nMeet at the café by 9 / bring water.\t "
        let review = try Review(draft: text, key: "chat", task: "RIDGE-14")
        let json = try XCTUnwrap(JSONSerialization.jsonObject(with: Data(review.body.utf8)) as? [String: Any])
        XCTAssertEqual(json["text"] as? String, "Check the bridge.\nMeet at the café by 9 / bring water.")
        XCTAssertEqual(json["text"] as? String, review.text)
        XCTAssertEqual(json["task"] as? String, "RIDGE-14")
        XCTAssertEqual(json["reviewed"] as? Bool, true)
        XCTAssertTrue(review.undoable)
        XCTAssertNil(json["wait"])
        XCTAssertThrowsError(try Review(draft: "\n  ", key: "chat"))
        XCTAssertThrowsError(try Review(draft: "--file", key: "chat"))
        XCTAssertThrowsError(try Review(draft: "Hello", key: "reply/map"))
    }

    func testCallOnlyRequestsAReplyForAnActiveTurn() throws {
        let call = UUID()
        let review = try Review(draft: "Is the bridge open?", key: "call", call: call)
        let json = try XCTUnwrap(JSONSerialization.jsonObject(with: Data(review.body.utf8)) as? [String: Any])
        XCTAssertEqual(json["kind"] as? String, "say")
        XCTAssertEqual(json["wait"] as? Bool, true)
        XCTAssertEqual(review.call, call)
        XCTAssertTrue(review.undoable)
    }

    @MainActor func testReadOnlyAndStopDuringUndo() async throws {
        let store = Store(directory: FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString))
        store.offline = nil
        store.snapshot.sources["infinitary"] = "fresh"
        store.startReview { try Review(draft: "Hello", key: "chat") }
        XCTAssertNil(store.review)
        store.snapshot.readOnly = false
        let call = UUID()
        store.callID = call
        store.dialog = .live
        store.startReview { try Review(draft: "A spoken turn", key: "call", call: call) }
        XCTAssertNotNil(store.review)
        let send = Task { await store.confirm() }
        for _ in 0..<100 where store.staged == nil { await Task.yield() }
        XCTAssertNotNil(store.staged)
        store.dismiss()
        send.cancel()
        await send.value
        XCTAssertNil(store.callID)
        XCTAssertNil(store.pending)
        XCTAssertNil(store.staged)
        XCTAssertFalse(store.voice.speaking)
    }

    @MainActor func testUnconfirmedMessageDoesNotBlockOtherWorkOrPrefillARetry() throws {
        let store = Store(directory: nil)
        store.offline = nil
        store.snapshot.readOnly = false
        store.snapshot.sources["infinitary"] = "fresh"
        let message = try Review(draft: "Reserve the shelter.", key: "chat")
        store.drafts["chat"] = message.text
        store.pending = message
        store.applyReceipt(nil)
        XCTAssertEqual(store.pending?.id, message.id)
        store.applyReceipt(Receipt(level: nil, state: "waiting", reply: nil))
        XCTAssertFalse(store.canMessage)
        store.applyReceipt(Receipt(level: nil, state: "unknown", reply: nil))
        XCTAssertNil(store.pending)
        XCTAssertNil(store.drafts["chat"])
        XCTAssertTrue(store.canMessage)
        XCTAssertNotNil(store.notice)
    }

    func testInboxCountsOnlyCurrentOffersAndUrgentAsks() throws {
        var model = Snapshot()
        let data = #"""
        {"freshness":"fresh","projects":[],"chiefCardId":"camp","cards":[
          {"id":"camp","kind":"note","from":"your first mate","title":"Camp","body":"Ready","thread":"","actions":[]},
          {"id":"map","kind":"decision","from":"RIDGE-14","title":"Map","body":"Ready","thread":"","actions":["Share"]}
        ]}
        """#
        model.work = try JSONDecoder().decode(Work.self, from: Data(data.utf8))
        XCTAssertEqual(model.inbox.map(\.category), ["Decision", "Note"])
        XCTAssertTrue(model.waiting.isEmpty)
        let offer = #"""
        {"key":{"source":"infinitary","object":"map","account":"sample","occurrence":"offer"},
         "ask":{"source":"infinitary","id":"offer","revision":5,"kind":"question","title":"Map","detail":"Ready","sessionId":"map","expiresAt":"2099-01-01T00:00:00Z"},
         "render":{"openInSource":false,"actions":[{"id":"share","label":"Share"}],"questions":[{"name":"colors","kind":"checkbox","options":["red","blue"]}]},
         "offerHash":"example","claimed":false}
        """#
        let question = try JSONDecoder().decode(Question.self, from: Data(offer.utf8))
        model.offers["map"] = question
        XCTAssertEqual(model.waiting.map(\.id), ["card/map"])
        let choice = try XCTUnwrap(question.render?.actions.first)
        let review = try Review(action: choice, offer: question, fields: ["colors": ["red", "blue"]])
        let json = try XCTUnwrap(JSONSerialization.jsonObject(with: Data(review.body.utf8)) as? [String: Any])
        XCTAssertEqual(review.op, "form")
        XCTAssertEqual(json["answers"] as? [String: [String]], ["colors": ["red", "blue"]])
        XCTAssertEqual(json["offerHash"] as? String, "example")
    }
}
