import SwiftUI

extension SectionName {
    var details: (String, String) {
        switch self {
        case .account: return ("person.2", "Personal · Local screen")
        case .chief: return ("sparkles", "First mate and goal ownership")
        case .receipts: return ("receipt", "Confirmed decisions and messages")
        case .journal: return ("book", "Threads, decisions and replies")
        case .policy: return ("checkmark.shield", "Actions and review")
        case .sources: return ("infinity", "Adapters and health")
        case .devices: return ("desktopcomputer", "Local owner and sync")
        case .catalog: return ("bag", "Local panel templates")
        case .settings: return ("gearshape", "Appearance, voice and notifications")
        }
    }
}

struct More: View {
    let store: Store
    @AppStorage("urgentAlerts") private var urgentAlerts = true
    @AppStorage("largeType") private var largeType = false
    @AppStorage("speechRate") private var speechRate = 0.5
    @State private var filter = ""

    var body: some View {
        HStack(spacing: 0) {
            Sidebar(title: "More") {
                ForEach(SectionName.allCases, id: \.self) { name in
                    if name == .chief { Text("Workspace").eyebrow() }
                    PickRow(title: name.rawValue, caption: name.details.1, icon: name.details.0, selected: store.section == name) {
                        store.section = name
                        filter = ""
                    }
                }
            }
            ScrollView {
                VStack(alignment: .leading, spacing: 18) {
                    Text(store.section.rawValue).heading()
                    contents
                }.frame(maxWidth: .infinity, alignment: .leading).padding(26)
            }.id(store.section)
        }
    }

    @ViewBuilder var contents: some View {
        switch store.section {
        case .settings:
            PickRow(title: "Account", caption: "President · This Mac", icon: "person.2") { store.more(.account) }
            setting("Appearance", icon: "sparkles") {
                Toggle("Larger body text", isOn: $largeType)
            }
            setting("Voice", icon: "waveform") {
                Slider(value: $speechRate, in: 0.25...0.65) { Text("Read-back speed") }
                Text("Recognition stays on this Mac. Only confirmed text goes to the first mate.").hint()
            }
            setting("Notifications", icon: "bell") {
                Toggle("Alert me about new urgent questions", isOn: $urgentAlerts)
                Button("Open macOS notification settings") {
                    if let url = URL(string: "x-apple.systempreferences:com.apple.Notifications-Settings.extension") {
                        NSWorkspace.shared.open(url)
                    }
                }.linkStyle()
            }
            setting("Privacy & local data", icon: "lock") {
                Text("The core stores messages locally. Unsent drafts stay in memory. Panel names are saved on this Mac.").hint()
                Button("Clear unsent drafts") { store.drafts.removeAll() }.linkStyle().disabled(store.drafts.isEmpty || !store.available)
            }
        case .account:
            Text("President · Personal workspace")
            Text("Local control is scoped to the owner running this core.").hint()
            PickRow(title: "Grants & policy", caption: SectionName.policy.details.1, icon: "lock") { store.more(.policy) }
        case .chief:
            PickRow(title: "First mate", caption: "Infinitary · All projects") { store.navigate(.agents) }
            Text("Existing goals keep their original chief.").hint()
            ForEach(store.goals) { goal in
                PickRow(title: goal.id, caption: "Chief · \(goal.chief)", icon: "checkmark.shield") {
                    store.navigate(.agents, id: goal.id)
                }
            }
        case .receipts, .journal:
            history
        case .sources:
            Health(store: store)
            ForEach(store.snapshot.sources.keys.sorted(), id: \.self) { name in
                setting(name.capitalized, icon: "antenna.radiowaves.left.and.right") {
                    Text(store.snapshot.sources[name] ?? "Unavailable").pill(store.snapshot.sources[name] == "fresh" ? .success : .waiting)
                    if name == "infinitary", let watch = store.snapshot.watch {
                        Text("\(watch.mode.capitalized) · \(watch.reads ?? 0) reads · \(watch.shows ?? 0) cards fetched · \(watch.tasks ?? 0) tasks").hint()
                    }
                }
            }
        case .policy:
            Text(store.snapshot.readOnly ? "Read-only owner" : "Explicit confirmation required").pill(.focus)
            Text("Each action is reviewed. Messages can be undone for 3 seconds. Card buttons use the current offer and version.")
            ForEach(store.snapshot.sources.keys.sorted(), id: \.self) { name in
                let actions = name == "inbox" ? "Answer questions" : name == "infinitary" ? "Message, reply and decide" : "Read"
                let enabled = !store.snapshot.readOnly && store.snapshot.sources[name] == "fresh"
                Text("\(name.capitalized) · \(enabled ? actions : "Read only")").padding(14).panel()
            }
        case .devices:
            setting("This Mac", icon: "desktopcomputer") {
                Text(store.offline ?? "Connected · Local Unix sockets")
                Text("The owner serves reads and decisions separately. Device pairing is unavailable in this build.").hint()
            }
            PickRow(title: "Sources", caption: "Inspect connection health", icon: "network") { store.more(.sources) }
        case .catalog:
            Text("Panel templates").font(.title2.bold())
            Text("Add a local query to Panels. External plugins and downloads are unavailable.").hint()
            ForEach(["PRs waiting on me", "Crews stuck on quota", "Working crews", "Waiting on me"], id: \.self) { title in
                PickRow(title: title, caption: store.pins.contains(title) ? "Open panel" : "Add & pin", icon: "pin") {
                    if !store.panels.contains(title) { store.panels.append(title) }
                    if !store.pins.contains(title) { store.pins.append(title) }
                    store.selectedPanel = title
                    store.navigate(.panels)
                }
            }
        }
    }

    @ViewBuilder private var history: some View {
        let journal = store.section == .journal
        let operations = store.snapshot.journal.filter {
            (journal || $0.receipt.level != nil) && "\($0.object) \($0.action) \($0.text ?? "") \($0.id)".matches(filter)
        }
        let messages = store.snapshot.messages.reversed().filter {
            (journal || $0.receipt.level != nil) && "\($0.text) \($0.id) \($0.receipt.reply ?? "")".matches(filter)
        }
        TextField("Search by text, target or operation", text: $filter).inputBox()
        if journal {
            ForEach(store.goals) { goal in
                if goal.id.matches(filter) || goal.messages.contains(where: { $0.message.body.matches(filter) }) {
                    PickRow(title: goal.id, caption: "\(goal.messages.count) messages", icon: "book") {
                        store.navigate(.agents, id: goal.id)
                    }
                }
            }
        }
        if operations.isEmpty && messages.isEmpty { Text("No matching operations.").hint() }
        ForEach(operations) { op in
            setting("\(op.action.capitalized) · \(op.object)", icon: "checkmark.shield") {
                if let text = op.text { Text(text).textSelection(.enabled) }
                Text("\(op.receipt.status) · \(op.id)").hint().textSelection(.enabled)
            }
        }
        ForEach(messages) { message in
            setting("\(message.card ?? "First mate") · \(timestamp(message.at))", icon: "bubble.left") {
                Text(message.text).textSelection(.enabled)
                if let answer = message.receipt.reply { Text(answer).foregroundStyle(Color.focus) }
                Text("\(message.receipt.status) · \(message.id)").hint().textSelection(.enabled)
            }
        }
    }

    private func setting<Content: View>(_ title: String, icon: String, @ViewBuilder content: () -> Content) -> some View {
        VStack(alignment: .leading, spacing: 12) {
            Label(title, systemImage: icon).font(.headline).foregroundStyle(Color.focus)
            content()
        }.frame(maxWidth: .infinity, alignment: .leading).padding(17).panel()
    }
}
