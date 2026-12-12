import SwiftUI

struct Destination {
    let title: String
    let detail: String
    let symbol: String
    let open: () -> Void
    var keywords = ""
    var state = ""
    var source = ""
    var project = ""
    func matches(_ text: String) -> Bool { "\(title) \(detail) \(keywords) \(state) \(source) \(project)".matches(text) }
}

extension Store {
    var people: [Destination] {
        var people = [Destination]()
        if snapshot.work != nil {
            people.append(Destination(title: "First mate", detail: "Chief of staff · All projects", symbol: "infinity",
                                      open: { self.navigate(.agents) }, state: snapshot.fresh ? "Fresh" : "Offline",
                                      source: "Infinitary", project: "First mate"))
        }
        for project in snapshot.projects {
            for job in project.tasks {
                people.append(Destination(title: job.key, detail: job.title, symbol: "person",
                                          open: { self.openTask(job.key) },
                                          keywords: "\(job.goal) \(project.name) \(job.lane) \(job.activity) \(job.lines.map(\.text).joined(separator: " "))",
                                          state: job.freshness == "fresh" && snapshot.fresh ? job.crewState.capitalized : "Offline",
                                          source: "Infinitary", project: project.key))
            }
        }
        for agent in snapshot.agents {
            let goals = goals.filter { $0.members.contains(agent.id) || $0.chief == agent.id }
            let waiting = goals.contains { $0.messages.contains { $0.message.from == agent.id && $0.status == "waiting on you" } }
            people.append(Destination(title: agent.id, detail: agent.source.capitalized + " · " + goals.map(\.id).joined(separator: ", "),
                                      symbol: "person.badge.shield.checkmark", open: {
                if let first = goals.first { self.navigate(.agents, id: first.id) }
                else { self.more(.sources) }
            }, state: waiting ? "Waiting" : "Roster", source: agent.source.capitalized, project: "Agent threads"))
        }
        return people
    }

    var searchableRows: [Destination] { destinations(snapshot.inbox) }

    func destinations(_ rows: [InboxRow]) -> [Destination] {
        rows.map { row in
            var entry = Destination(title: row.title, detail: row.sender, symbol: "tray",
                                    open: { self.navigate(.inbox, id: row.id) }, state: row.category)
            if case .card(let card) = row { entry.keywords = "\(card.body) \(card.thread) \(card.id)" }
            return entry
        }
    }

    var searchGroups: [(String, [Destination])] {
        var commands = [Destination(title: "Directory", detail: "Find agents or tasks", symbol: "person.2", open: {
            self.navigate(.agents)
            self.directory = true
        })]
        if canMessage {
            commands += [
                Destination(title: "New task", detail: "⌘N", symbol: "plus", open: { self.present(.task) }),
                Destination(title: "Live call", detail: "First mate", symbol: "waveform", open: { self.present(.live) })
            ]
        }
        let pages = Page.allCases.map { page in
            Destination(title: page.rawValue, detail: "", symbol: page.symbol, open: { self.navigate(page) })
        }
        let threads = goals.map { goal in
            Destination(title: goal.id, detail: goal.chief, symbol: "bubble.left", open: { self.navigate(.agents, id: goal.id) },
                        keywords: goal.messages.map { $0.message.body + " " + ($0.presidentAnswer ?? "") }.joined(separator: " "))
        }
        let panelRows = panels.map { title in
            Destination(title: title, detail: "", symbol: "pin", open: { self.navigate(.panels); self.selectedPanel = title })
        }
        let settings = SectionName.allCases.map { name in
            Destination(title: name.rawValue, detail: name == .settings ? "Voice, appearance and notifications" : "",
                        symbol: "gearshape", open: { self.more(name) })
        }
        let messages = snapshot.messages.reversed().map { message in
            Destination(title: message.text, detail: message.receipt.reply ?? message.card ?? "First mate", symbol: "bubble.left",
                        open: { self.more(.journal) })
        }
        return [("Commands", commands), ("Pages", pages), ("Threads", threads), ("Inbox", searchableRows),
                ("Directory", people), ("Messages", messages), ("Panels", panelRows), ("Settings", settings)]
    }
}

struct Directory: View {
    let store: Store
    @State private var query = ""
    @State private var source = "All sources"
    @State private var state = "All states"
    @State private var sort = "By project"

    var body: some View {
        let people = store.people
        let filtered = people.filter {
            $0.matches(query) && (source == "All sources" || $0.source == source) && (state == "All states" || $0.state == state)
        }
        let groups = Dictionary(grouping: filtered) { person in
            person.project == "First mate" ? "First mate" : sort == "By state" ? person.state : sort == "A to Z" ? "All agents" : person.project
        }
        let names = groups.keys.sorted { ($0 != "First mate" ? 1 : 0, $0) < ($1 != "First mate" ? 1 : 0, $1) }
        Sidebar(title: "Directory") {
            Button("←  Projects") { store.directory = false }.linkStyle()
            TextField("Find agents or tasks", text: $query).inputBox()
            HStack {
                Picker("Source", selection: $source) {
                    ForEach(["All sources"] + Set(people.map(\.source)).sorted(), id: \.self) { Text($0) }
                }
                Picker("State", selection: $state) {
                    ForEach(["All states"] + Set(people.map(\.state)).sorted(), id: \.self) { Text($0) }
                }
            }.labelsHidden()
            HStack {
                Picker("Sort", selection: $sort) {
                    ForEach(["By project", "By state", "A to Z"], id: \.self) { Text($0) }
                }.labelsHidden()
                Button("Chief") { store.more(.chief) }.linkStyle()
            }
            if filtered.isEmpty {
                Button("No matches · Clear filters") { source = "All sources"; state = "All states"; query = "" }.linkStyle()
            }
            ForEach(names, id: \.self) { name in
                Text(name).eyebrow()
                let members = (groups[name] ?? []).sorted { $0.title < $1.title }
                ForEach(members.indices, id: \.self) { index in
                    let person = members[index]
                    PickRow(title: person.title, caption: person.detail, icon: person.symbol, badge: person.state, action: person.open)
                }
            }
        }
    }
}

struct Search: View {
    @Bindable var store: Store
    @FocusState private var focus: Bool

    var body: some View {
        let groups = store.searchGroups.map { ($0.0, $0.1.filter { $0.matches(store.search) }) }.filter { !$0.1.isEmpty }
        Text("Search").heading()
        TextField("Find a task, agent, card, thread or setting", text: $store.search)
            .inputBox().focused($focus).onAppear { focus = true }
            .onSubmit { groups.first?.1.first?.open() }
        ScrollView {
            VStack(alignment: .leading, spacing: 9) {
                if groups.isEmpty { Text("Nothing found. Try a task key or an agent.").hint() }
                ForEach(groups.indices, id: \.self) { index in
                    let results = groups[index].1
                    Text(groups[index].0).eyebrow()
                    ForEach(results.indices, id: \.self) { i in
                        let row = results[i]
                        PickRow(title: row.title, caption: row.detail, icon: row.symbol, action: row.open)
                    }
                }
            }.padding(2)
        }.frame(height: 395)
    }
}

struct Alerts: View {
    let store: Store
    var body: some View {
        Label("Notifications", systemImage: "bell").heading()
        Text("Urgent questions and outstanding decisions").hint()
        ScrollView {
            VStack(alignment: .leading, spacing: 12) {
                if store.snapshot.waiting.isEmpty { Text("You’re caught up.").hint() }
                ForEach(store.snapshot.questions) { q in AskRow(store: store, row: .question(q)) }
                ForEach(store.snapshot.waiting.filter { $0.category == "Decision" }) { row in AskRow(store: store, row: row) }
            }.padding(2)
        }.frame(height: 310)
        Button("Notification settings  →") { store.more(.settings) }.linkStyle()
    }
}
