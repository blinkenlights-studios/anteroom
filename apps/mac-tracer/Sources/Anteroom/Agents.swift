import SwiftUI

struct Agents: View {
    let store: Store
    var body: some View {
        HStack(spacing: 0) {
            if store.directory { Directory(store: store) }
            else { ProjectTree(store: store) }
            VStack(alignment: .leading, spacing: 14) {
                header
                Divider()
                ScrollViewReader { position in
                    ScrollView {
                        VStack(alignment: .leading, spacing: 16) {
                            if store.goal != nil || store.job != nil || store.completed {
                                Button { store.navigate(.agents) } label: {
                                    Label("Chief conversation", systemImage: "arrow.left").linkStyle()
                                }
                            }
                            if let goal = store.goal {
                                thread(goal)
                            } else if let job = store.job {
                                TaskDetail(store: store, job: job)
                            } else if store.completed {
                                Text("Completed").heading()
                                let done = store.snapshot.jobs.filter { $0.lane == "done" }
                                if done.isEmpty { Text("No recent completed tasks.").hint() }
                                ForEach(done) { job in
                                    PickRow(title: job.title, caption: job.outcome, icon: "checkmark.circle") {
                                        store.openTask(job.key)
                                    }
                                }
                            } else { conversation }
                        }
                        .frame(maxWidth: .infinity, alignment: .leading).padding(.horizontal, 3).padding(.vertical, 2)
                    }.id(store.goalID ?? store.taskKey ?? (store.completed ? "done" : "home"))
                    .onChange(of: store.inline) { _, open in
                        if open { position.scrollTo("decision", anchor: .top) }
                    }
                    .onChange(of: store.goal?.messages.last?.presidentAnswer, initial: true) { _, answer in
                        if answer != nil, let last = store.goal?.messages.last {
                            position.scrollTo(last.id, anchor: .bottom)
                        }
                    }
                }
                Composer(store: store)
            }.frame(maxWidth: .infinity).padding(.horizontal, 26).padding(.top, 20).padding(.bottom, 16)
        }
    }

    private var header: some View {
        VStack(alignment: .leading, spacing: 9) {
            HStack(spacing: 14) {
                Image(systemName: "infinity").font(.system(size: 30, weight: .semibold)).foregroundStyle(Color.focus)
                    .frame(width: 55, height: 55).background(Color.focus.opacity(0.1), in: Circle())
                    .overlay(Circle().stroke(Color.focus.opacity(0.6)))
                    .overlay(alignment: .bottomTrailing) {
                        Circle().fill(store.snapshot.fresh ? Color.success : .waiting)
                            .frame(width: 11, height: 11).padding(3)
                    }
                Button { store.more(.chief) } label: {
                    VStack(alignment: .leading, spacing: 1) {
                        Text("Chief of staff").eyebrow(.focus)
                        HStack {
                            Text("First mate").heading()
                            Image(systemName: "chevron.down").hint()
                        }
                    }
                }
                Spacer()
                Button { store.present(.live) } label: {
                    Label("Live call", systemImage: "waveform").linkStyle().padding(12)
                        .panel(Color.focus.opacity(0.08), stroke: Color.focus.opacity(0.4))
                }.disabled(!store.canMessage)
            }
            HStack {
                Text(store.snapshot.work == nil ? "Infinitary unavailable" : "Infinitary · All projects").hint()
                Spacer()
                Health(store: store)
            }
        }
    }

    @ViewBuilder private var conversation: some View {
        let messages = store.snapshot.messages.filter { $0.kind == "say" }
        if let last = messages.last {
            MessageBubble(message: last)
        }
        VStack(alignment: .leading, spacing: 10) {
            HStack {
                Label("Latest summary", systemImage: "sparkles").eyebrow(.focus)
                Spacer()
                if let summary = store.snapshot.summary {
                    Button("Open card  →") { store.openCard(summary.id) }.linkStyle()
                }
            }
            if let summary = store.snapshot.summary {
                Text(summary.title).font(.system(size: 19, weight: .bold))
                Text(summary.body).lineLimit(4).textSelection(.enabled)
                if let note = store.snapshot.work?.cards.last(where: { $0.kind == "note" && $0.id != summary.id }) {
                    Button { store.openCard(note.id) } label: {
                        HStack {
                            Text("FYI").eyebrow(Color(hex: 0xc6b6ff))
                            Text(note.title).hint().lineLimit(1)
                        }
                    }
                }
            } else { Text("No open cards from the first mate.").hint() }
            Divider()
            HStack(spacing: 20) {
                if let first = store.goals.first {
                    Button("Goal thread  →") { store.navigate(.agents, id: first.id) }
                }
                Button { store.completed = true } label: {
                    Label("Completed", systemImage: "checkmark.circle")
                }
            }.linkStyle()
        }
        .padding(19).panel(Color(hex: 0x10202e), stroke: Color.focus.opacity(0.4))
        if let card = store.snapshot.work?.cards.first(where: { store.snapshot.offers[$0.id]?.actionable == true }) {
            if store.inline {
                Button("Close decision") { store.inline = false }.linkStyle().id("decision")
                CardDetail(store: store, card: card).id(store.snapshot.cards[card.id]?.key)
            } else {
                PickRow(title: card.title, caption: "Open inline · Decision") { store.inline = true }
            }
        }
        if messages.count > 1 {
            Text("Earlier messages").eyebrow()
            ForEach(messages.dropLast().reversed()) { message in MessageBubble(message: message) }
        }
    }

    @ViewBuilder private func thread(_ goal: Goal) -> some View {
        HStack {
            Text(goal.id).heading()
            Spacer()
            Text("Until \(timestamp(goal.until))").hint()
        }
        HStack {
            Text("Chief · \(goal.chief)").pill(.focus)
            Text(goal.members.joined(separator: "  ·  ")).hint()
        }
        if goal.messages.isEmpty { Text("No messages yet.").hint() }
        ForEach(goal.messages) { entry in MessageRow(entry: entry, store: store) }
    }
}

struct MessageBubble: View {
    let message: SentMessage
    var body: some View {
        HStack {
            Spacer(minLength: 50)
            VStack(alignment: .leading, spacing: 7) {
                Text("President · \(age(message.at))").eyebrow(.focus)
                Text(message.text).textSelection(.enabled)
                HStack {
                    Text(message.receipt.status).foregroundStyle(message.receipt.level == nil ? Color.waiting : .success)
                    Text("· Mac").foregroundStyle(Color.secondaryInk)
                    if let task = message.task { Text(task) }
                    if let card = message.card { Text(card) }
                }.font(.system(size: 13, weight: .semibold))
            }.padding(14).panel(Color(hex: 0x102f38), stroke: .clear)
        }
        if let reply = message.receipt.reply {
            VStack(alignment: .leading, spacing: 5) {
                Text("First mate").eyebrow(.focus)
                Text(reply).textSelection(.enabled)
            }.padding(14).panel()
        }
    }
}
private struct MessageRow: View {
    let entry: Entry
    let store: Store

    private var color: Color {
        switch entry.status {
        case "read", "answered": return .success
        case "waiting on you": return .waiting
        case "failed", "blocked": return .urgent
        default: return .secondaryInk
        }
    }

    var body: some View {
        let message = entry.message
        HStack(alignment: .top, spacing: 14) {
            Rectangle().fill(Color.line).frame(width: 1).padding(.horizontal, 5)
                .overlay(alignment: .top) {
                    Circle().fill(message.urgency == "urgent" ? Color.waiting : .focus)
                        .frame(width: 7, height: 7).shadow(color: color.opacity(0.6), radius: 5).padding(.top, 10)
                }
            VStack(alignment: .leading, spacing: 6) {
                HStack(spacing: 8) {
                    Text(message.from).fontWeight(.bold)
                    Image(systemName: "arrow.right").font(.caption).foregroundStyle(Color.secondaryInk)
                    Text(message.to.agent == "president" ? "You" : message.to.agent ?? message.to.goal ?? "")
                        .fontWeight(.bold)
                    Spacer()
                    Text(entry.status).pill(color)
                }
                HStack(spacing: 9) {
                    Text(message.kind == "escalation" ? "Question" : message.kind)
                        .eyebrow(message.urgency == "urgent" ? .waiting : .focus)
                    Text("#" + message.id)
                    if let reply = message.replyTo { Text("Reply to #" + reply) }
                    if let answer = entry.answer { Text("Answer · #" + answer) }
                }.font(.system(size: 12)).foregroundStyle(Color.secondaryInk)
                Text(message.body).fixedSize(horizontal: false, vertical: true).textSelection(.enabled)
                if let problem = entry.routeError {
                    Text(problem).foregroundStyle(Color.urgent)
                }
                if let answer = entry.presidentAnswer {
                    VStack(alignment: .leading, spacing: 6) {
                        Text("Your answer").eyebrow(.success)
                        Text(answer).textSelection(.enabled)
                    }.frame(maxWidth: .infinity, alignment: .leading).padding(12)
                        .panel(Color.success.opacity(0.06))
                } else if let id = entry.askId, store.snapshot.questions.contains(where: { $0.id == id }) {
                    Button { store.navigate(.inbox, id: id) } label: {
                        HStack {
                            Text(store.snapshot.readOnly ? "Open in Inbox" : "Answer in Inbox")
                            Image(systemName: "arrow.right")
                        }.fontWeight(.semibold).foregroundStyle(Color.focus)
                    }.help(id)
                }
            }.padding(.bottom, 22)
        }
    }
}
