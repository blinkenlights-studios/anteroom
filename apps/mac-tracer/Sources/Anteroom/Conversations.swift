import SwiftUI

struct Overlay<Content: View>: View {
    let close: () -> Void
    @ViewBuilder var content: Content
    var body: some View {
        ZStack {
            Color.black.opacity(0.65).onTapGesture(perform: close)
            VStack(alignment: .leading, spacing: 16) {
                content
            }
            .padding(26).padding(.top, 8)
            .frame(width: 620)
            .panel(Color(hex: 0x0c1421), stroke: Color.focus.opacity(0.32))
            .overlay(alignment: .topTrailing) {
                Button(action: close) { Image(systemName: "xmark").padding(14) }
                    .keyboardShortcut(.cancelAction).help("Close")
            }.shadow(radius: 35)
        }
    }
}

struct DraftField: View {
    let store: Store
    let key: String
    let prompt: String
    var height: CGFloat = 56
    var body: some View {
        let text = Binding(get: { store.drafts[key] ?? "" }, set: { value in
            if store.voice.field == key { store.voice.cancelRecording() }
            store.drafts[key] = value
        })
        VStack(alignment: .leading, spacing: 4) {
            ZStack(alignment: .topLeading) {
                if text.wrappedValue.isEmpty { Text(prompt).foregroundStyle(Color.secondaryInk).padding(.leading, 5) }
                TextEditor(text: text).font(.system(size: 16)).scrollContentBackground(.hidden)
                    .frame(height: height).accessibilityLabel(prompt)
            }
            if text.wrappedValue.trimmed.unicodeScalars.count > 2048 { Text("Limit 2,048 characters.").foregroundStyle(Color.urgent) }
            if store.voice.field == key {
                Text(store.voice.partial.isEmpty ? "Listening…" : store.voice.partial).linkStyle().lineLimit(2)
            }
        }.disabled(!store.available)
    }
}

struct Composer: View {
    let store: Store
    @State private var holding = false
    var body: some View {
        VStack(alignment: .leading, spacing: 9) {
            DraftField(store: store, key: "chat", prompt: "Message First mate…")
            HStack(spacing: 15) {
                Image(systemName: "paperclip").foregroundStyle(Color.secondaryInk)
                    .help("Attachments are unavailable on this route.")
                Label("Hold to talk", systemImage: "mic").linkStyle()
                    .padding(.vertical, 7).contentShape(Rectangle())
                    .gesture(DragGesture(minimumDistance: 0).onChanged { _ in
                        if !holding { holding = true; store.dictate("chat") }
                    }.onEnded { _ in
                        holding = false
                        if store.voice.field == "chat" { store.voice.release() }
                    })
                    .accessibilityAction { store.dictate("chat", handsFree: true) }
                if store.voice.field == "chat" {
                    Button("Cancel") { store.voice.cancelRecording() }.linkStyle()
                }
                Spacer()
                Button {
                    let target = store.contextCard.flatMap { store.snapshot.cards[$0] }
                    store.startReview { try Review(draft: store.drafts["chat"] ?? "", key: "chat", task: store.job?.key, card: target) }
                } label: {
                    HStack { Text("Send"); Image(systemName: "arrow.right") }
                }.buttonStyle(ActionStyle())
                    .disabled(store.drafts["chat"]?.validDraft != true || store.voice.field != nil ||
                              (store.contextCard != nil && store.snapshot.cards[store.contextCard!] == nil))
            }
            HStack {
                Text("To First mate · Review before sending · Undo 3 s").hint()
                if let context = store.contextCard ?? store.job?.key {
                    Button("\(context)  ×") { store.navigate(.agents) }.linkStyle()
                }
            }
            if let issue = store.voice.problem { Text(issue).hint() }
        }
        .disabled(!store.canMessage)
        .padding(14).panel(Color(hex: 0x0d1723), stroke: Color.focus.opacity(0.39))
    }
}

struct NewTask: View {
    @Bindable var store: Store
    var body: some View {
        Text("New task").heading()
        Text("Destination").eyebrow()
        Picker("Destination", selection: $store.taskProject) {
            Text("First mate · All projects").tag("")
            ForEach(store.snapshot.projects, id: \.key) { p in
                Text("First mate · \(p.key)  \(p.name)").tag(p.key)
            }
        }.labelsHidden().frame(maxWidth: .infinity)
        DraftField(store: store, key: "task", prompt: "Task instructions…", height: 126).padding(12).panel()
        HStack {
            Button {
                if store.voice.field == "task" { store.voice.release() }
                else { store.dictate("task", handsFree: true) }
            } label: { Label(store.voice.field == "task" ? "Use transcript" : "Dictate", systemImage: "mic").linkStyle() }
            Spacer()
            Button("Preview task  →") {
                let context = store.taskProject.isEmpty ? "" : "[\(store.taskProject)] "
                let words = context + (store.drafts["task"] ?? "").trimmed
                store.startReview { try Review(draft: words, key: "task") }
            }.buttonStyle(ActionStyle())
                .disabled(!store.canMessage || store.drafts["task"]?.validDraft != true || store.voice.field != nil)
        }
        if let issue = store.voice.problem { Text(issue).hint() }
        Text("Requests work in a message. The first mate can confirm a task key in a reply.").hint()
    }
}

struct Confirmation: View {
    let store: Store
    let proposal: Review
    var body: some View {
        Text(proposal.title).heading()
        Text("To  ·  \(proposal.destination)").fontWeight(.semibold).foregroundStyle(Color.focus).lineLimit(3)
        if let cardID = proposal.card?.key.object, let card = store.snapshot.work?.cards.first(where: { $0.id == cardID }) {
            Text(card.title).font(.headline).lineLimit(2)
        }
        ScrollView {
            VStack(alignment: .leading, spacing: 12) {
                if let q = proposal.question { Text(q.ask.detail).foregroundStyle(Color.secondaryInk) }
                Text(proposal.text).textSelection(.enabled)
                    .fixedSize(horizontal: false, vertical: true)
                    .frame(maxWidth: .infinity, alignment: .leading).padding(16).panel()
            }
        }.frame(maxHeight: proposal.text.count + (proposal.question?.ask.detail.count ?? 0) < 240 ? 160 : 275)
        if proposal.undoable { Text("You have 3 seconds to undo after confirming.").hint() }
        HStack {
            Button("Back to edit") { store.review = nil }.linkStyle()
            Spacer()
            Button("Confirm and send") { Task { await store.confirm() } }
                .buttonStyle(ActionStyle()).disabled(store.offline != nil || store.sending)
        }
    }
}

struct LiveCall: View {
    let store: Store

    var body: some View {
        HStack {
            Image(systemName: "infinity").font(.title).foregroundStyle(Color.focus)
            Text("First mate").heading()
            Spacer()
            Text("Live call").pill(.focus)
        }
        ScrollViewReader { proxy in
            ScrollView {
                VStack(alignment: .leading, spacing: 12) {
                    if store.turns.isEmpty {
                        Text("Speak, then pause to edit your words. Each turn waits for your confirmation.").hint()
                    }
                    ForEach(store.turns.indices, id: \.self) { index in
                        let turn = store.turns[index]
                        VStack(alignment: .leading, spacing: 5) {
                            Text(turn.0).eyebrow(turn.0 == "President" ? .secondaryInk : .focus)
                            Text(turn.1).textSelection(.enabled)
                        }.id(index)
                    }
                }.frame(maxWidth: .infinity, alignment: .leading)
            }
            .onChange(of: store.turns.count) { _, n in proxy.scrollTo(n - 1, anchor: .bottom) }
        }.frame(height: 180)
        HStack {
            Image(systemName: "waveform").font(.title)
            Text(store.voice.speaking ? "First mate is speaking" :
                store.voice.field == "call" ? "Listening on this Mac" : store.callStatus)
        }.foregroundStyle(Color.focus)
        DraftField(store: store, key: "call", prompt: "Your turn…", height: 65).padding(10).panel()
        if let issue = store.voice.problem { Text(issue).hint() }
        HStack {
            Button {
                if store.voice.speaking { store.voice.stop(); store.listen() }
                else if store.voice.field != nil { store.voice.release() }
                else { store.listen() }
            } label: {
                Label(store.voice.speaking ? "Interrupt" : store.voice.field == nil ? "Speak" : "Finish",
                      systemImage: store.voice.speaking ? "pause" : "mic")
            }.buttonStyle(ActionStyle(primary: false)).disabled(!store.canMessage)
            Button("Review turn") {
                store.startReview { try Review(draft: store.drafts["call"] ?? "", key: "call", call: store.callID) }
            }.buttonStyle(ActionStyle())
                .disabled(!store.canMessage || store.voice.field != nil || store.drafts["call"]?.validDraft != true)
            Spacer()
            Button { store.dismiss() } label: {
                Label("Stop", systemImage: "phone.down.fill").fontWeight(.bold).foregroundStyle(Color.urgent)
            }
        }
        Toggle("Listen again after each answer", isOn: Binding(get: { store.autoListen }, set: { value in
            store.autoListen = value
            if !value { store.voice.cancelRecording() }
        })).toggleStyle(.checkbox)
        Text("Stop ends listening and playback. It can’t recall a sent turn.").hint()
    }
}
