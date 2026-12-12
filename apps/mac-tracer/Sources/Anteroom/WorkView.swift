import SwiftUI

struct WorkView: View {
    let store: Store
    let work: Work

    private var projects: [Work.Project] {
        work.projects.sorted { ($0.latestAt ?? "") > ($1.latestAt ?? "") }
    }

    private var project: Work.Project? {
        projects.first { $0.key == store.projectKey } ?? projects.first
    }

    private var job: Work.Job? {
        project?.tasks.first { $0.key == store.taskKey } ?? project?.tasks.first
    }

    private var card: Work.Card? {
        work.cards.first { $0.id == store.cardID } ??
            work.cards.first { $0.id == work.chiefCardId } ?? work.cards.first
    }

    var body: some View {
        HStack(spacing: 0) {
            Sidebar(title: "Work") {
                HStack(spacing: 12) {
                    Button("Projects") { store.showingCards = false }
                        .pill(store.showingCards ? .secondaryInk : .focus)
                    Button("Cards · \(work.cards.count)") { store.showingCards = true }
                        .pill(store.showingCards ? .focus : .secondaryInk)
                }
                if store.showingCards {
                    ForEach(work.cards) { item in
                        SelectionRow(selected: card?.id == item.id, action: { store.cardID = item.id }) {
                            Text(item.from).eyebrow(item.id == work.chiefCardId ? .focus : .secondaryInk)
                            Text(item.title).fontWeight(.semibold)
                        }
                    }
                } else {
                    projectList
                }
            }
            ScrollView {
                VStack(alignment: .leading, spacing: 16) {
                    if store.showingCards {
                        if store.snapshot.sources["infinitary"] != "fresh" {
                            Text("Cards may be out of date.").foregroundStyle(Color.waiting)
                        }
                        if let card { cardDetail(card) }
                        else { Text("No open cards.") }
                    } else {
                        if work.freshness != "fresh" {
                            Text("Projects may be out of date.").foregroundStyle(Color.waiting)
                        }
                        if let job { taskDetail(job) }
                        else { Text("No current or recent tasks.") }
                    }
                }
                .frame(maxWidth: .infinity, alignment: .leading).padding(28)
            }
            .id(store.showingCards ? card?.id : job?.key)
        }
    }

    private var projectList: some View {
        ForEach(projects, id: \.key) { item in
            let open = project?.key == item.key
            Button {
                store.projectKey = item.key
                store.taskKey = nil
            } label: {
                HStack {
                    Image(systemName: open ? "folder.fill" : "folder").foregroundStyle(Color.focus)
                    VStack(alignment: .leading, spacing: 4) {
                        Text(item.name.isEmpty ? item.key : item.name).fontWeight(.bold)
                        Text(item.summary).font(.system(size: 13)).foregroundStyle(Color.secondaryInk)
                    }
                    Spacer()
                    Image(systemName: open ? "chevron.down" : "chevron.right").font(.caption)
                }.contentShape(Rectangle())
            }
            if open {
                ForEach(item.tasks, id: \.key) { task in
                    SelectionRow(selected: task.key == job?.key, action: { store.taskKey = task.key }) {
                        Text("\(task.key) · \(task.lane)").eyebrow(task.lane == "waiting" ? .waiting : .focus)
                        Text(task.title).fontWeight(.semibold)
                    }
                }
            }
        }
    }

    @ViewBuilder private func taskDetail(_ task: Work.Job) -> some View {
        HStack {
            Text("\(task.key) · \(task.status)").eyebrow(.focus)
            Spacer()
            Text([task.lane, task.activity].filter { !$0.isEmpty }.joined(separator: " · ")).pill(.focus)
        }
        Text(task.title).font(.system(size: 25, weight: .bold))
        if task.freshness != "fresh" {
            Text("Task details and crew reports may be out of date.").foregroundStyle(Color.waiting)
        }
        if !task.goal.isEmpty { Text(task.goal) }
        if !task.outcome.isEmpty {
            Text(task.outcome).frame(maxWidth: .infinity, alignment: .leading).padding(14)
                .panel(Color.focus.opacity(0.06))
        }
        Divider()
        Text("Crew reports").eyebrow()
        if task.lines.isEmpty { Text("No reports yet.").foregroundStyle(Color.secondaryInk) }
        ForEach(task.lines.indices, id: \.self) { index in
            let line = task.lines[index]
            VStack(alignment: .leading, spacing: 5) {
                HStack {
                    Text(line.kind).eyebrow(line.kind == "report" ? .success : .secondaryInk)
                    Text(deadline(line.at) == .distantPast ? line.at : deadline(line.at).formatted())
                        .font(.system(size: 12)).foregroundStyle(Color.secondaryInk)
                }
                Text(line.text).textSelection(.enabled)
            }
        }
        let related = work.cards.filter { $0.from == task.key }
        if !related.isEmpty {
            Divider()
            Text("Related cards").eyebrow()
            ForEach(related) { item in
                Button {
                    store.cardID = item.id
                    store.showingCards = true
                } label: {
                    HStack {
                        Text(item.title)
                        Image(systemName: "arrow.right")
                    }.foregroundStyle(Color.focus)
                }
            }
        }
    }

    @ViewBuilder private func cardDetail(_ card: Work.Card) -> some View {
        HStack {
            Text("\(card.kind) · \(card.from)").eyebrow(.focus)
            Spacer()
            Label("Read-only", systemImage: "lock").pill(.secondaryInk)
        }
        Text(card.title).font(.system(size: 25, weight: .bold))
        Text(card.body).textSelection(.enabled)
        Divider()
        Text("Thread").eyebrow()
        Text(card.thread.isEmpty ? "No replies yet." : card.thread)
            .frame(maxWidth: .infinity, alignment: .leading).padding(16).panel()
        if !card.actions.isEmpty {
            Text("Options in Infinitary").eyebrow()
            Text(card.actions.joined(separator: "  ·  ")).foregroundStyle(Color.secondaryInk)
        }
    }
}
