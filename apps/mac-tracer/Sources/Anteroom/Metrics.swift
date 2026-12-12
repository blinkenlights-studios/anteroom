import SwiftUI

struct Cockpit: View {
    let store: Store
    @State private var project = ""
    @State private var metric = "Asks waiting"

    private var projects: [Work.Project] { store.snapshot.projects.filter { project.isEmpty || $0.key == project } }
    private var jobs: [Work.Job] { projects.flatMap(\.tasks) }
    private var asks: [InboxRow] {
        store.snapshot.waiting.filter { row in project.isEmpty || jobs.contains { $0.key == row.sender } }
    }
    private let lanes = ["working", "waiting", "queued", "done"]
    private var filtered: [Work.Job] {
        jobs.filter { metric.hasPrefix("Lane · ") ? $0.lane.capitalized == String(metric.dropFirst(7)) : $0.crewState.capitalized == metric }
    }

    var body: some View {
        GeometryReader { frame in
            HStack(spacing: 0) {
                ScrollView {
                    VStack(alignment: .leading, spacing: 13) {
                        Text("Cockpit").heading()
                        HStack {
                            Picker("Project", selection: $project) {
                                Text("All projects").tag("")
                                ForEach(store.snapshot.projects, id: \.key) { p in Text(p.name.isEmpty ? p.key : p.name).tag(p.key) }
                            }.labelsHidden()
                            let current = store.offline == nil && store.snapshot.work?.freshness == "fresh"
                            Text(current ? "Current" : "Stale").pill(current ? .success : .waiting)
                        }
                        LazyVGrid(columns: [GridItem(.flexible()), GridItem(.flexible())], spacing: 10) {
                            tile("Asks waiting", count: asks.count, caption: project.isEmpty ? "Open now" : "Linked by sender", color: .waiting)
                            ForEach(["working", "idle", "queued"], id: \.self) { key in
                                tile(key.capitalized, count: jobs.filter { $0.crewState == key }.count, caption: "Crews", color: .focus)
                            }
                        }
                        Text("Task lanes").eyebrow()
                        HStack {
                            ForEach(lanes, id: \.self) { key in
                                Button { metric = "Lane · " + key.capitalized } label: {
                                    VStack(spacing: 7) {
                                        Text(key.capitalized).hint()
                                        Text("\(projects.reduce(0) { $0 + ($1.counts[key] ?? 0) })").font(.title.bold())
                                    }.frame(maxWidth: .infinity).padding(10).panel()
                                }
                            }
                        }
                        Text("Provider allowance · All projects").eyebrow()
                        if let rows = store.snapshot.work?.allowance {
                            if rows.isEmpty { Text("No providers signed in.").hint() }
                            ForEach(rows.indices, id: \.self) { index in
                                let row = rows[index]
                                VStack(alignment: .leading, spacing: 8) {
                                    HStack {
                                        Text(row.provider).bold()
                                        Spacer()
                                        Text("\(row.left) left").foregroundStyle(Color.focus)
                                    }
                                    if let percent = Double(row.left.dropLast()), row.left.hasSuffix("%") {
                                        ProgressView(value: min(100, max(0, percent)), total: 100)
                                    }
                                    Text([row.pace, row.resets].filter { !$0.isEmpty }.joined(separator: " · ")).hint()
                                }.padding(14).panel()
                            }
                        } else { Text("Provider allowance unavailable.").hint() }
                    }.padding(22)
                }.frame(width: frame.size.width * 0.54).background(Color.panel)
                Divider()
                ScrollView {
                    VStack(alignment: .leading, spacing: 18) {
                        Text(metric).heading()
                        if metric == "Asks waiting" {
                            if asks.isEmpty { Text("No waiting asks for this selection.").hint() }
                            ForEach(asks) { row in AskRow(store: store, row: row) }
                        } else {
                            if metric == "Lane · Done" { Text("Up to eight recent completions across projects.").hint() }
                            if filtered.isEmpty { Text("No matching tasks.").hint() }
                            ForEach(filtered) { job in
                                PickRow(title: job.title, caption: "\(job.key) · \(job.lane)", badge: job.crewState.capitalized) {
                                    store.openTask(job.key)
                                }
                            }
                        }
                    }.frame(maxWidth: .infinity, alignment: .leading).padding(26)
                }
            }
        }
    }

    private func tile(_ name: String, count: Int, caption: String, color: Color) -> some View {
        Button { metric = name } label: {
            VStack(alignment: .leading, spacing: 7) {
                Text(name).eyebrow()
                Text("\(count)").font(.system(size: 36, weight: .heavy)).foregroundStyle(color)
                Text(caption).hint()
            }.frame(maxWidth: .infinity, alignment: .leading).padding(15)
                .panel(metric == name ? Color(hex: 0x0c2733) : .raised, stroke: metric == name ? .focus : .line)
        }
    }
}

struct Panels: View {
    let store: Store
    @State private var words = ""

    private func matches(_ title: String) -> [Destination] {
        let tasks = store.people.filter { $0.symbol == "person" }
        let asks = store.destinations(store.snapshot.waiting)
        let query = title.lowercased()
        if query.contains("pr ") || query.contains("prs") || query.contains("pull request") {
            return asks.filter { $0.matches("PR #") || $0.matches("pull request") }
        }
        if query.contains("quota") || query.contains("limit") {
            return tasks.filter { $0.matches("quota") || $0.matches("limit") }
        }
        if query.contains("working") || query.contains("busy") { return tasks.filter { $0.state == "Working" } }
        if query.contains("waiting") || query.contains("ask") || query.contains("inbox") { return asks }
        let terms = query.split(separator: " ").map(String.init).filter { !["show","all","the","for","and"].contains($0) }
        return (tasks + store.searchableRows).filter { row in terms.allSatisfy { row.matches($0) } }
    }

    var body: some View {
        let title = store.selectedPanel
        let results = matches(title)
        HStack(spacing: 0) {
            Sidebar(title: "Panels") {
                VStack(alignment: .leading, spacing: 11) {
                    Text("Ask for any panel").font(.headline)
                    TextField("What do you want to see?", text: $words).inputBox()
                    ForEach(["PRs waiting on me", "Crews stuck on quota"], id: \.self) { sample in
                        Button(sample) { words = sample }.linkStyle()
                    }
                    Text("Search local asks and tasks by keyword. Quota matches mentions in crew reports.").hint()
                    Button {
                        let value = words.trimmed
                        if !store.panels.contains(value) { store.panels.append(value) }
                        if !store.pins.contains(value) { store.pins.append(value) }
                        store.selectedPanel = value
                        words = ""
                    } label: {
                        Label("Create & pin", systemImage: "pin").frame(maxWidth: .infinity)
                    }.buttonStyle(ActionStyle()).disabled(words.trimmed.isEmpty)
                }.padding(16).panel(Color.panel)
                ForEach(["Pinned", "Other panels"], id: \.self) { group in
                    let list = store.panels.filter { store.pins.contains($0) == (group == "Pinned") }
                    if !list.isEmpty { Text(group).eyebrow() }
                    ForEach(list, id: \.self) { item in
                        PickRow(title: item, caption: "\(matches(item).count) matches", icon: "pin", selected: item == title) {
                            store.selectedPanel = item
                        }
                    }
                }
            }
            ScrollView {
                VStack(alignment: .leading, spacing: 16) {
                    Text(title).heading()
                    HStack {
                        let complete = store.snapshot.work?.freshness == "fresh" && store.offline == nil
                        Text(complete ? "Local query" : "Partial results").pill(complete ? .success : .waiting)
                        Spacer()
                        Button {
                            if store.pins.contains(title) { store.pins.removeAll { $0 == title } }
                            else { store.pins.append(title) }
                        } label: { Label(store.pins.contains(title) ? "Unpin" : "Pin", systemImage: "pin").linkStyle() }
                    }
                    if results.isEmpty { Text("No matches in this snapshot.").hint() }
                    ForEach(results.indices, id: \.self) { index in
                        let row = results[index]
                        PickRow(title: row.title, caption: row.detail, icon: row.symbol, badge: row.state, action: row.open)
                    }
                }.frame(maxWidth: .infinity, alignment: .leading).padding(26)
            }
        }
    }
}
