import SwiftUI

struct Inbox: View {
    @Bindable var store: Store

    var body: some View {
        HStack(spacing: 0) {
            Sidebar(title: "Inbox") {
                Text("Waiting on you · \(store.snapshot.questions.count)").eyebrow()
                ForEach(store.snapshot.questions) { q in
                    SelectionRow(selected: store.question?.id == q.id,
                                 action: { store.navigate(.inbox, id: q.id) }) {
                        HStack {
                            Text(q.key.object).font(.headline)
                            Spacer()
                            Text("Urgent").pill(.urgent)
                        }
                        Text(q.ask.detail).lineLimit(3).foregroundStyle(Color.secondaryInk)
                    }
                }
            }
            if let q = store.question {
                ScrollView {
                    VStack(alignment: .leading, spacing: 22) {
                        HStack {
                            Label("Urgent question", systemImage: "exclamationmark.circle").eyebrow(.urgent)
                            Spacer()
                            Text("Until \(deadline(q.ask.expiresAt).formatted())")
                                .font(.system(size: 13)).foregroundStyle(Color.secondaryInk)
                        }
                        Text(q.ask.title).font(.system(size: 25, weight: .bold))
                        Text(q.ask.detail).font(.custom("Avenir Next", size: 19)).textSelection(.enabled)
                        Divider()
                        if store.snapshot.readOnly {
                            Label("This Inbox is read-only.", systemImage: "lock").foregroundStyle(Color.secondaryInk)
                        } else if let review = store.review {
                            confirmation(review)
                        } else {
                            editor(q)
                        }
                        Button {
                            store.navigate(.agents, id: q.key.object)
                        } label: {
                            Label("Goal thread · \(q.key.object)", systemImage: "bubble.left.and.bubble.right")
                                .foregroundStyle(Color.focus)
                        }
                    }.padding(32)
                }.id(q.id)
            } else {
                VStack(spacing: 12) {
                    Image(systemName: "tray").font(.largeTitle).foregroundStyle(Color.focus)
                    Text(store.offline == nil ? "No questions waiting" : "Waiting for the core")
                        .font(.title2.bold())
                    Button("View agent threads") { store.navigate(.agents) }.foregroundStyle(Color.focus)
                }.frame(maxWidth: .infinity)
            }
        }
    }

    private func editor(_ q: Question) -> some View {
        let draft = Binding(get: { store.drafts[q.id] ?? "" }, set: { store.drafts[q.id] = $0 })
        let count = draft.wrappedValue.trimmingCharacters(in: .whitespacesAndNewlines).unicodeScalars.count
        let valid = (1...2048).contains(count) && store.offline == nil && store.pending == nil && q.open
        return VStack(alignment: .leading, spacing: 12) {
            Text("Your answer").eyebrow()
            TextEditor(text: draft)
                .font(.body).scrollContentBackground(.hidden)
                .frame(minHeight: 130).padding(10)
                .panel(Color(hex: 0x070c14), stroke: Color.focus.opacity(0.35))
                .accessibilityLabel("Your answer").disabled(store.pending != nil)
            HStack {
                Text(count > 2048 ? "Keep your answer within 2,048 characters." : "You’ll review before sending.")
                    .font(.system(size: 13)).foregroundStyle(count > 2048 ? Color.urgent : .secondaryInk)
                Spacer()
                Button("Review answer") { store.startReview(q) }
                    .buttonStyle(ActionStyle()).disabled(!valid)
            }
        }
    }

    private func confirmation(_ reply: Reply) -> some View {
        VStack(alignment: .leading, spacing: 18) {
            Text("Review your answer").eyebrow(.focus)
            Text(reply.text).textSelection(.enabled)
                .fixedSize(horizontal: false, vertical: true)
                .frame(maxWidth: .infinity, alignment: .leading).padding(18).panel()
            HStack {
                Button("Back to edit") { store.review = nil }.foregroundStyle(Color.focus)
                Spacer()
                Button("Confirm and send") { Task { await store.confirm() } }
                    .buttonStyle(ActionStyle()).disabled(store.offline != nil || store.sending)
            }
        }
    }
}

private struct ActionStyle: ButtonStyle {
    @Environment(\.isEnabled) private var enabled

    func makeBody(configuration: Configuration) -> some View {
        configuration.label.fontWeight(.bold).foregroundStyle(Color.panel)
            .padding(.horizontal, 18).padding(.vertical, 11)
            .background(Color.focus, in: RoundedRectangle(cornerRadius: 10))
            .opacity(!enabled ? 0.38 : configuration.isPressed ? 0.75 : 1)
    }
}
