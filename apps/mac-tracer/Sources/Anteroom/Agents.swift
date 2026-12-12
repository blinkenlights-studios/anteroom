import SwiftUI

struct Agents: View {
    @Bindable var store: Store

    var body: some View {
        HStack(spacing: 0) {
            Sidebar(title: "Agents") {
                HStack {
                    Text("Goals").eyebrow()
                    Spacer()
                    Toggle("Show expired", isOn: $store.showExpired)
                        .toggleStyle(.checkbox).font(.system(size: 12)).foregroundStyle(Color.secondaryInk)
                }
                ForEach(store.goals) { goal in
                    let waiting = store.snapshot.questions.contains { $0.key.object == goal.id }
                    SelectionRow(selected: goal.id == store.goal?.id, action: { store.goalID = goal.id }) {
                        HStack {
                            Image(systemName: "checkmark.shield").foregroundStyle(Color.focus)
                            Text(goal.id).font(.headline)
                            Spacer()
                            if waiting { Text("Needs you").pill(.waiting) }
                            else if goal.expired { Text("Expired").pill(.secondaryInk) }
                        }
                        Text("\(goal.messages.count) messages · \(goal.chief) leads")
                            .foregroundStyle(Color.secondaryInk).font(.system(size: 13))
                    }
                }
                Text("Roster").eyebrow().padding(.top, 14)
                ForEach(store.snapshot.agents) { agent in
                    HStack(spacing: 10) {
                        Image(systemName: agent.source == "infinitary" ? "infinity" : "bolt.fill")
                            .foregroundStyle(Color.focus).frame(width: 34, height: 34)
                            .background(Color.focus.opacity(0.1), in: RoundedRectangle(cornerRadius: 9))
                        Text(agent.id).fontWeight(.semibold)
                        Spacer()
                        Text(agent.id == store.snapshot.chief ? "Chief" : agent.source.capitalized)
                            .font(.system(size: 13)).foregroundStyle(Color.secondaryInk)
                    }
                }
            }
            if let goal = store.goal {
                thread(goal).id(goal.id)
            } else {
                Text(store.snapshot.chief == nil ? "No agent roster available." : "No active goals.")
                    .foregroundStyle(Color.secondaryInk).frame(maxWidth: .infinity)
            }
        }
    }

    private func thread(_ goal: Goal) -> some View {
        VStack(alignment: .leading, spacing: 0) {
            VStack(alignment: .leading, spacing: 10) {
                Label("Private goal thread", systemImage: "lock.shield").eyebrow(.focus)
                HStack(alignment: .firstTextBaseline) {
                    Text(goal.id).font(.system(size: 28, weight: .bold))
                    Spacer()
                    Text("\(goal.expired ? "Ended" : "Until") \(deadline(goal.until).formatted())")
                        .font(.system(size: 13)).foregroundStyle(Color.secondaryInk)
                }
                HStack(spacing: 12) {
                    Text("Chief · \(goal.chief)").pill(.focus)
                    Text(goal.members.joined(separator: "  ·  ")).foregroundStyle(Color.secondaryInk)
                }
            }.padding(.bottom, 18)
            Divider()
            ScrollView {
                VStack(alignment: .leading, spacing: 0) {
                    if goal.messages.isEmpty {
                        Text("No messages yet.").foregroundStyle(Color.secondaryInk)
                    }
                    ForEach(goal.messages) { entry in
                        MessageRow(entry: entry, store: store)
                    }
                }.frame(maxWidth: .infinity, alignment: .leading).padding(.vertical, 18)
            }
        }.padding(.horizontal, 30).padding(.top, 24)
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
