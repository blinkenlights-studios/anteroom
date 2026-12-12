import SwiftUI

struct ProjectTree: View {
    @Bindable var store: Store
    @State private var folded: Set<String> = []
    @State private var expanded: Set<String> = []
    @State private var hiddenCrew: Set<String> = []

    var body: some View {
        Sidebar(title: "Agents") {
            HStack {
                Text("Projects").eyebrow()
                Spacer()
                Button { store.directory = true } label: {
                    Label("Directory", systemImage: "person.2").linkStyle()
                }
            }
            if store.snapshot.work?.freshness == "stale" {
                Text("Project list may be out of date.").foregroundStyle(Color.waiting)
            }
            if store.snapshot.projects.isEmpty { Text("No projects available.").hint() }
            VStack(spacing: 10) {
                ForEach(store.snapshot.projects, id: \.key) { project in
                    branch(project)
                }
            }
            HStack {
                Text("Agent threads").eyebrow()
                Spacer()
                if store.snapshot.goals.contains(where: \.expired) {
                    Button(store.showExpired ? "Hide expired" : "Show expired") {
                        store.showExpired.toggle()
                    }.linkStyle()
                }
            }.padding(.top, 8)
            ForEach(store.goals) { goal in
                let waiting = store.snapshot.questions.contains { $0.key.object == goal.id }
                PickRow(title: goal.id, caption: "\(goal.messages.count) messages · \(goal.chief) leads",
                        icon: "checkmark.shield", selected: goal.id == store.goalID,
                        badge: waiting ? "Needs you" : goal.expired ? "Expired" : "") {
                    store.navigate(.agents, id: goal.id)
                }
            }
            if store.goals.isEmpty { Text("No active threads.").hint() }
        }
    }

    private func branch(_ project: Work.Project) -> some View {
        let initial = project.key == store.snapshot.projects.first?.key || project.tasks.contains { $0.key == store.taskKey }
        let open = !folded.contains(project.key) && (initial || expanded.contains(project.key))
        return VStack(spacing: 0) {
            Button {
                if open { folded.insert(project.key); expanded.remove(project.key) }
                else { expanded.insert(project.key); folded.remove(project.key) }
            } label: {
                HStack(alignment: .firstTextBaseline) {
                    Image(systemName: open ? "chevron.down" : "chevron.right").font(.caption)
                    VStack(alignment: .leading, spacing: 5) {
                        HStack {
                            Text(project.key).fontWeight(.heavy)
                            Text(project.name).lineLimit(1)
                            Spacer()
                            if let latest = project.latestAt { Text(age(latest)).hint().lineLimit(1) }
                        }
                        Text(project.summary).hint()
                    }
                }.padding(13).background(Color(hex: 0x13212e)).contentShape(Rectangle())
            }
            if open {
                ForEach(project.tasks) { job in taskRow(job) }
                if project.tasks.isEmpty { Text("No current or recent tasks.").hint().padding() }
            }
        }
        .clipShape(RoundedRectangle(cornerRadius: 13)).panel(Color(hex: 0x0b1320))
    }

    private func taskRow(_ job: Work.Job) -> some View {
        let open = !hiddenCrew.contains(job.key)
        let color: Color = job.lane == "working" ? .success : job.lane == "waiting" ? .waiting : .focus
        return VStack(alignment: .leading, spacing: 9) {
            HStack {
                Button {
                    if open { hiddenCrew.insert(job.key) } else { hiddenCrew.remove(job.key) }
                } label: {
                    Image(systemName: open ? "chevron.down" : "chevron.right").font(.caption).padding(3)
                }.help("Show or hide crew")
                Button { store.openTask(job.key) } label: {
                    VStack(alignment: .leading, spacing: 4) {
                        Text(job.title.isEmpty ? job.key : job.title).font(.system(size: 15, weight: .bold)).lineLimit(2)
                        HStack {
                            Dot(color: color)
                            Text([job.key, job.lane.capitalized, job.activity].filter { !$0.isEmpty }.joined(separator: " · ")).hint()
                        }
                    }
                    Spacer()
                    Image(systemName: "chevron.right").hint()
                }
            }
            if open {
                HStack {
                    Rectangle().fill(Color.line).frame(width: 1)
                    Button { store.openTask(job.key) } label: {
                        HStack(spacing: 10) {
                            Image(systemName: "person").foregroundStyle(Color.focus)
                                .frame(width: 30, height: 30).panel(Color.focus.opacity(0.08))
                            VStack(alignment: .leading, spacing: 4) {
                                Text("\(job.key) · Crew").font(.system(size: 14, weight: .bold))
                                Text(job.lines.first?.text ?? job.crewState.capitalized).hint().lineLimit(2)
                            }
                            Spacer()
                        }.padding(9).panel(Color(hex: 0x080e19), stroke: .clear)
                    }
                }.padding(.leading, 10)
            }
        }.padding(.leading, 24).padding(.trailing, 10).padding(.vertical, 11)
            .background(job.key == store.taskKey ? Color.focus.opacity(0.1) : .clear)
    }
}

struct TaskDetail: View {
    let store: Store
    let job: Work.Job

    var body: some View {
        HStack {
            Text("\(job.key) · \(job.status)").eyebrow(.focus)
            Spacer()
            Text([job.lane, job.activity].filter { !$0.isEmpty }.joined(separator: " · ")).pill(.focus)
        }
        Text(job.title).font(.system(size: 24, weight: .bold))
        if job.freshness != "fresh" { Text("Crew data may be out of date.").foregroundStyle(Color.waiting) }
        VStack(alignment: .leading, spacing: 8) {
            Text("Goal").eyebrow()
            Text(job.goal.isEmpty ? "No goal supplied." : job.goal)
            if !job.outcome.isEmpty {
                Text("Outcome").eyebrow()
                Text(job.outcome)
            }
        }.frame(maxWidth: .infinity, alignment: .leading).padding(16).panel(Color.panel)
        HStack(alignment: .top, spacing: 24) {
            VStack(alignment: .leading, spacing: 14) {
                Text("Crew reports").eyebrow()
                if job.lines.isEmpty { Text("No reports yet.").hint() }
                ForEach(job.lines.indices, id: \.self) { index in
                    let line = job.lines[index]
                    VStack(alignment: .leading, spacing: 6) {
                        HStack {
                            Dot(color: .focus)
                            Text(line.kind).eyebrow(.focus)
                            Spacer()
                            Text(timestamp(line.at)).hint()
                        }
                        Text(line.text).textSelection(.enabled)
                    }
                }
            }.frame(maxWidth: .infinity, alignment: .leading)
            VStack(alignment: .leading, spacing: 12) {
                Text("Related cards").eyebrow()
                let related = store.snapshot.work?.cards.filter { $0.from == job.key } ?? []
                if related.isEmpty { Text("No open cards.").hint() }
                ForEach(related) { card in
                    PickRow(title: card.title, caption: card.kind.capitalized) { store.openCard(card.id) }
                }
            }.frame(width: 223, alignment: .leading)
        }.padding(16).panel()
    }
}
