import SwiftUI

struct Inbox: View {
    @Bindable var store: Store
    @State private var filters = false

    var body: some View {
        HStack(spacing: 0) {
            if store.listMode {
                Sidebar(title: "Inbox") {
                    controls
                    ForEach(store.rows) { row in
                        AskRow(store: store, row: row, selected: row.id == store.selected?.id)
                    }
                }
            }
            VStack(alignment: .leading, spacing: 13) {
                HStack {
                    Text("Needs you").heading()
                    Text("\(store.snapshot.waiting.count)").pill(.focus)
                    Spacer()
                    Health(store: store)
                }
                if !store.listMode { controls }
                if let row = store.selected {
                    if !store.listMode { pager(row) }
                    ScrollView {
                        VStack(alignment: .leading, spacing: 15) {
                            switch row {
                            case .question(let q): QuestionDetail(store: store, q: q)
                            case .card(let c): CardDetail(store: store, card: c).id(store.snapshot.cards[c.id]?.key)
                            }
                        }.frame(maxWidth: .infinity, alignment: .leading).padding(2)
                    }
                    .id(row.id)
                    .frame(maxHeight: .infinity)
                    .background(alignment: .bottom) {
                        if !store.listMode && store.rows.count > 1 {
                            RoundedRectangle(cornerRadius: 14).fill(Color.raised)
                                .padding(.horizontal, 16).offset(y: 8)
                        }
                    }
                } else {
                    Text(store.snapshot.inbox.isEmpty ? "Nothing for you yet" : "No matches").font(.title.bold())
                    ForEach(store.goals) { goal in
                        if let last = goal.messages.last {
                            PickRow(title: goal.id, caption: last.message.body, icon: "bubble.left", badge: last.status) {
                                store.navigate(.agents, id: goal.id)
                            }
                        }
                    }
                    Spacer()
                }
            }
            .frame(maxWidth: 808, maxHeight: .infinity).padding(26).frame(maxWidth: .infinity)
        }
    }

    @ViewBuilder private var controls: some View {
        HStack {
            HStack(spacing: 0) {
                ForEach(["Stack", "List"], id: \.self) { label in
                    let active = store.listMode == (label == "List")
                    Button(label) { store.listMode = label == "List" }
                        .padding(.horizontal, 12).padding(.vertical, 7)
                        .foregroundStyle(active ? Color.focus : .secondaryInk)
                        .background(active ? Color.focus.opacity(0.1) : .clear, in: RoundedRectangle(cornerRadius: 9))
                }
            }.panel()
            Button { filters.toggle() } label: {
                Label("Filter", systemImage: "slider.horizontal.3").padding(8).panel()
            }
            Spacer()
            if !store.listMode { Text("\(store.snapshot.questions.count) urgent").pill(.waiting) }
        }.font(.system(size: 14, weight: .medium))
        if filters || store.filter != "All" || !store.query.isEmpty {
            HStack {
                Picker("Show", selection: $store.filter) {
                    ForEach(["All", "Decision", "Urgent", "Note"], id: \.self) { Text($0) }
                }.labelsHidden().frame(width: 112)
                TextField("Find in Inbox", text: $store.query).inputBox()
                Button("Clear") { store.filter = "All"; store.query = ""; filters = false }.linkStyle()
            }
        }
    }

    private func pager(_ row: InboxRow) -> some View {
        let rows = store.rows
        let index = rows.firstIndex { $0.id == row.id } ?? 0
        return HStack {
            Button("←  Prev") { store.selectedID = rows[index - 1].id }.disabled(index == 0)
            Spacer()
            Text("\(index + 1) of \(rows.count)").eyebrow()
            Spacer()
            Button("Next  →") { store.selectedID = rows[index + 1].id }.disabled(index + 1 >= rows.count)
        }.buttonStyle(ActionStyle(primary: false))
    }
}

struct AskRow: View {
    let store: Store
    let row: InboxRow
    var selected = false

    var body: some View {
        PickRow(title: row.title, caption: row.sender, icon: row.category == "Urgent" ? "bubble.left" : "infinity",
                selected: selected, badge: row.category) {
            if store.page == .inbox && store.dialog == nil { store.selectedID = row.id }
            else { store.navigate(.inbox, id: row.id) }
        }
    }
}

struct QuestionDetail: View {
    let store: Store
    let q: Question

    var body: some View {
        VStack(alignment: .leading, spacing: 18) {
            HStack {
                Label("Urgent question", systemImage: "exclamationmark.circle").eyebrow(.urgent)
                Spacer()
                Text("Until \(timestamp(q.ask.expiresAt))").hint()
            }
            Text(q.ask.title).font(.title.bold())
            Text(q.ask.detail).font(.system(size: 20)).textSelection(.enabled)
            Divider()
            Text("Your answer").eyebrow()
            DraftField(store: store, key: q.id, prompt: "Type an answer…", height: 120)
            HStack {
                Button { store.navigate(.agents, id: q.key.object) } label: {
                    Label("Goal thread · \(q.key.object)", systemImage: "bubble.left.and.bubble.right").linkStyle()
                }
                Spacer()
                Button("Review answer") {
                    store.startReview { try Review(answer: Reply(question: q, draft: store.drafts[q.id] ?? "")) }
                }.buttonStyle(ActionStyle()).disabled(!store.available || store.drafts[q.id]?.validDraft != true || !q.open)
            }
        }.padding(20).panel(Color.panel, stroke: Color.focus.opacity(0.36))
    }
}

struct CardDetail: View {
    let store: Store
    let card: Work.Card
    @State private var answers: [String: [String]] = [:]
    var target: Item? { store.snapshot.cards[card.id] }
    var replyKey: String { "reply/" + card.id }

    var body: some View {
        VStack(alignment: .leading, spacing: 14) {
            HStack(spacing: 12) {
                Image(systemName: "infinity").font(.title).foregroundStyle(Color.focus)
                    .frame(width: 46, height: 46).panel(Color.focus.opacity(0.08))
                VStack(alignment: .leading) {
                    Text(card.from == "your first mate" ? "First mate" : card.from).font(.headline)
                    Text("Infinitary · \(card.id)").hint()
                }
                Spacer()
                if store.snapshot.jobs.contains(where: { $0.key == card.from }) {
                    Button("Open task  →") { store.openTask(card.from) }.linkStyle()
                }
            }
            Divider()
            Text("\(card.kind) · Native card").eyebrow(.focus)
            Text(card.title).font(.system(size: 26, weight: .heavy)).textSelection(.enabled)
            Text(card.body).font(.system(size: 17)).textSelection(.enabled)
            if !card.thread.isEmpty {
                VStack(alignment: .leading, spacing: 8) {
                    Text("Thread").eyebrow()
                    Text(card.thread).textSelection(.enabled)
                }.frame(maxWidth: .infinity, alignment: .leading).padding(14).panel()
            }
            ForEach(store.snapshot.messages.filter { $0.kind == "cardReply" && $0.card == card.id }) { message in
                MessageBubble(message: message)
            }
            if let offer = store.snapshot.offers[card.id], offer.actionable {
                form(offer).disabled(!store.canMessage)
            } else if !card.actions.isEmpty {
                Text(card.actions.joined(separator: " · ")).hint()
                Text("No current offer. Check Infinitary for the outcome.").foregroundStyle(Color.waiting)
            }
            if target == nil { Text("Refresh to check this card’s status.").foregroundStyle(Color.waiting) }
            Divider()
            DraftField(store: store, key: replyKey, prompt: "Reply on this card…", height: 50)
            HStack {
                Button("Ask first mate about this card") {
                    store.navigate(.agents)
                    store.contextCard = card.id
                }.linkStyle().disabled(target == nil || !store.canMessage)
                Spacer()
                Button("Review reply") {
                    store.startReview { try Review(draft: store.drafts[replyKey] ?? "", key: replyKey, card: target) }
                }.buttonStyle(ActionStyle(primary: false))
                    .disabled(!store.canMessage || target == nil || store.drafts[replyKey]?.validDraft != true)
            }
        }.padding(18).panel(Color(hex: 0x0a101a), stroke: Color.focus.opacity(0.35))
    }

    @ViewBuilder private func form(_ offer: Question) -> some View {
        let fields = offer.render?.questions ?? []
        ForEach(fields, id: \.name) { field in
            Text(field.label ?? field.name).eyebrow()
            if field.kind == "checkbox" {
                ForEach(field.options ?? [], id: \.self) { option in
                    Toggle(option, isOn: Binding(get: { answers[field.name]?.contains(option) == true }, set: { checked in
                        var values = answers[field.name] ?? []
                        if checked { values.append(option) } else { values.removeAll { $0 == option } }
                        answers[field.name] = values
                    })).toggleStyle(.checkbox)
                }
            } else {
                TextField(field.name, text: Binding(get: { answers[field.name]?.first ?? "" },
                                                     set: { answers[field.name] = [$0] })).inputBox()
            }
        }
        let choices = offer.render?.actions ?? []
        LazyVGrid(columns: Array(repeating: GridItem(.flexible()), count: min(2, max(choices.count, 1))), spacing: 10) {
            ForEach(choices) { choice in
                let recommended = choice.id == offer.render?.recommended
                Button {
                    var values = answers
                    for field in fields where values[field.name] == nil {
                        values[field.name] = field.kind == "checkbox" ? [] : [""]
                    }
                    store.startReview { try Review(action: choice, offer: offer, fields: values) }
                } label: {
                    HStack {
                        Text(choice.label)
                        if recommended { Text("Recommended").font(.caption.bold()) }
                        Spacer()
                        Image(systemName: "chevron.right")
                    }
                }.buttonStyle(ActionStyle(primary: recommended || offer.render?.recommended == nil && choice.id == choices.first?.id))
            }
        }
        .disabled(!store.canMessage)
        Label("You’ll review before sending.", systemImage: "checkmark.shield").hint()
    }
}
