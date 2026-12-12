import SwiftUI

extension Color {
    init(hex: Int) {
        self.init(.sRGB, red: Double(hex >> 16) / 255,
                  green: Double((hex >> 8) & 255) / 255, blue: Double(hex & 255) / 255)
    }
    static let panel = Color(hex: 0x090d16)
    static let raised = Color(hex: 0x101725)
    static let ink = Color(hex: 0xe9f1ff)
    static let secondaryInk = Color(hex: 0xa7b4cc)
    static let line = Color(hex: 0x87c6ff).opacity(0.16)
    static let focus = Color(hex: 0x62f0ff)
    static let success = Color(hex: 0x5cf2a8)
    static let waiting = Color(hex: 0xffc857)
    static let urgent = Color(hex: 0xff5f7e)
}

extension View {
    func panel(_ fill: Color = .raised, stroke: Color = .line) -> some View {
        background(fill, in: RoundedRectangle(cornerRadius: 12))
            .overlay(RoundedRectangle(cornerRadius: 12).strokeBorder(stroke))
    }

    func eyebrow(_ color: Color = .secondaryInk) -> some View {
        font(.system(size: 11, weight: .semibold, design: .monospaced))
            .tracking(1).textCase(.uppercase).foregroundStyle(color)
    }

    func pill(_ color: Color) -> some View {
        font(.system(size: 12, weight: .semibold)).foregroundStyle(color)
            .padding(.horizontal, 10).padding(.vertical, 5)
            .background(color.opacity(0.08), in: Capsule())
            .overlay(Capsule().strokeBorder(color.opacity(0.2)))
    }
}

struct BrandMark: View {
    var body: some View {
        Canvas { context, size in
            context.scaleBy(x: size.width / 24, y: size.height / 24)
            var arch = Path()
            arch.addLines([CGPoint(x: 3, y: 21), CGPoint(x: 3, y: 6), CGPoint(x: 12, y: 2),
                           CGPoint(x: 21, y: 6), CGPoint(x: 21, y: 21), CGPoint(x: 17, y: 21),
                           CGPoint(x: 17, y: 9), CGPoint(x: 12, y: 6.7), CGPoint(x: 7, y: 9),
                           CGPoint(x: 7, y: 21)])
            arch.closeSubpath()
            context.stroke(arch, with: .color(.focus), lineWidth: 1.9)
            var door = Path()
            door.addLines([CGPoint(x: 10, y: 21), CGPoint(x: 10, y: 11),
                           CGPoint(x: 14, y: 9.2), CGPoint(x: 14, y: 21)])
            context.fill(door, with: .color(.focus))
        }
        .frame(width: 26, height: 26)
    }
}

struct Dashboard: View {
    let store: Store
    @AppStorage("largeType") var largeType = false

    var body: some View {
        ZStack {
            VStack(spacing: 0) {
                header
                Divider()
                Group {
                    switch store.page {
                    case .agents: Agents(store: store)
                    case .inbox: Inbox(store: store)
                    case .cockpit: Cockpit(store: store)
                    case .panels: Panels(store: store)
                    case .more: More(store: store)
                    }
                }
                .frame(maxWidth: .infinity, maxHeight: .infinity)
                .background(RadialGradient(colors: [Color(hex: 0x10242f), .panel],
                                           center: .topTrailing, startRadius: 0, endRadius: 700))
            }
            .disabled(store.dialog != nil || store.review != nil)
            .accessibilityHidden(store.dialog != nil || store.review != nil)
            if let dialog = store.dialog {
                Overlay(close: store.dismiss) {
                    switch dialog {
                    case .search: Search(store: store)
                    case .alerts: Alerts(store: store)
                    case .task: NewTask(store: store)
                    case .live: LiveCall(store: store)
                    }
                }.disabled(store.review != nil)
            }
            if let review = store.review {
                Overlay(close: { store.review = nil }) { Confirmation(store: store, proposal: review) }
            }
        }
        .safeAreaInset(edge: .bottom, spacing: 0) { status }
        .background(Color.panel)
        .frame(minWidth: 1030, minHeight: 670)
        .font(.custom("Avenir Next", size: largeType ? 17 : 15))
        .foregroundStyle(Color.ink)
        .buttonStyle(.plain)
        .tint(Color.focus)
        .preferredColorScheme(.dark)
        .ignoresSafeArea()
    }

    @ViewBuilder private var status: some View {
        if let staged = store.staged {
            HStack {
                Text("Sending to \(staged.destination) in 3 s…")
                Button("Undo") { store.undo() }.buttonStyle(ActionStyle())
            }.bar()
        } else if let pending = store.pending {
            HStack {
                Text(store.sending ? "Sending…" : "Waiting for confirmation · \(pending.destination)")
                if !store.sending && !store.pollingReceipt {
                    Button("Check receipt") { Task { await store.checkReceipt() } }.foregroundStyle(Color.focus)
                }
            }.bar()
        } else if let issue = store.offline ?? store.notice {
            HStack {
                Text(issue).lineLimit(3)
                if store.offline == nil {
                    Button("Dismiss") { store.notice = nil }.foregroundStyle(Color.focus)
                }
            }.bar()
        } else if store.snapshot.readOnly {
            Label("read-only in this tracer · Start the native owner to enable actions", systemImage: "lock").bar()
        }
    }

    private var header: some View {
        HStack(spacing: 6) {
            BrandMark()
            Text("Anteroom").font(.system(size: 18, weight: .heavy)).padding(.trailing, 12)
            ForEach(Page.allCases, id: \.self) { page in
                let selected = page == store.page
                Button { store.navigate(page) } label: {
                    HStack(spacing: 6) {
                        Image(systemName: page.symbol)
                        Text(page.rawValue).fontWeight(.bold)
                        if page == .inbox && !store.snapshot.waiting.isEmpty {
                            Text("\(store.snapshot.waiting.count)")
                                .font(.system(size: 12, weight: .bold)).foregroundStyle(Color.focus)
                                .padding(4).frame(minWidth: 21).background(Color.focus.opacity(0.14), in: Capsule())
                        }
                    }
                    .padding(.horizontal, 9).frame(maxHeight: .infinity)
                    .contentShape(Rectangle())
                    .foregroundStyle(selected ? Color.focus : .secondaryInk)
                    .overlay(alignment: .bottom) {
                        if selected { Rectangle().fill(Color.focus).frame(height: 2).shadow(color: .focus, radius: 5) }
                    }
                }.accessibilityAddTraits(selected ? .isSelected : [])
            }
            Spacer(minLength: 4)
            Button { store.present(.search) } label: {
                HStack(spacing: 3) {
                    Image(systemName: "magnifyingglass")
                    Text("⌘K").font(.caption.bold())
                }
            }.keyboardShortcut("k").help("Search").foregroundStyle(Color.secondaryInk)
            Button { store.present(.alerts) } label: {
                Image(systemName: store.snapshot.questions.isEmpty ? "bell" : "bell.badge")
                    .symbolRenderingMode(.palette).foregroundStyle(Color.waiting, Color.secondaryInk).padding(9)
            }.help("Notifications")
            Button { store.present(.task) } label: {
                Label("New task", systemImage: "plus")
            }.keyboardShortcut("n").buttonStyle(ActionStyle()).disabled(!store.canMessage)
        }
        .font(.system(size: 14)).lineLimit(1)
        .padding(.leading, 92).padding(.trailing, 24).frame(height: 68)
        .background(Color(hex: 0x0b101b))
    }
}

extension View {
    func bar() -> some View { padding(8).frame(maxWidth: .infinity).background(Color.raised) }
    func hint() -> some View { font(.system(size: 13)).foregroundStyle(Color.secondaryInk) }
    func heading() -> some View { font(.system(size: 29, weight: .heavy)).tracking(-0.7) }
    func linkStyle() -> some View { font(.system(size: 14, weight: .bold)).foregroundStyle(Color.focus) }
    func inputBox() -> some View {
        textFieldStyle(.plain).padding(11).panel(Color.panel, stroke: Color.focus.opacity(0.23))
    }
}

struct ActionStyle: ButtonStyle {
    @Environment(\.isEnabled) private var enabled
    var primary = true
    func makeBody(configuration: Configuration) -> some View {
        configuration.label.font(.system(size: 14, weight: .bold))
            .foregroundStyle(primary ? Color.panel : Color.ink)
            .padding(.horizontal, 16).padding(.vertical, 11)
            .panel(primary ? Color.focus : Color.raised, stroke: primary ? Color.clear : Color.line)
            .opacity(!enabled ? 0.4 : configuration.isPressed ? 0.75 : 1)
    }
}

struct Sidebar<Content: View>: View {
    let title: String
    @ViewBuilder var content: Content
    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 16) {
                Text(title).heading().padding(.bottom, 6)
                content
            }
            .frame(maxWidth: .infinity, alignment: .leading).padding(26)
        }
        .frame(minWidth: 346, idealWidth: 420, maxWidth: 420)
        .background(Color(hex: 0x080d16))
        .overlay(alignment: .trailing) { Rectangle().fill(Color.line).frame(width: 1) }
    }
}

struct PickRow: View {
    let title: String
    var caption = ""
    var icon = "infinity"
    var selected = false
    var badge = ""
    let action: () -> Void
    var body: some View {
        Button(action: action) {
            HStack(spacing: 12) {
                Image(systemName: icon).foregroundStyle(Color.focus)
                    .frame(width: 36, height: 36).panel(Color.focus.opacity(0.08))
                VStack(alignment: .leading, spacing: 4) {
                    Text(title).font(.system(size: 15, weight: .bold)).lineLimit(2)
                    if !caption.isEmpty { Text(caption).hint().lineLimit(2) }
                }
                Spacer(minLength: 2)
                if !badge.isEmpty { Text(badge).pill(badge == "Urgent" ? .urgent : .waiting) }
                Image(systemName: "chevron.right").font(.caption).foregroundStyle(Color.secondaryInk)
            }.padding(14).frame(minHeight: 68)
                .panel(selected ? Color(hex: 0x102a36) : Color(hex: 0x0d1421),
                       stroke: selected ? Color.focus.opacity(0.5) : .line)
                .contentShape(Rectangle())
        }.accessibilityAddTraits(selected ? .isSelected : [])
    }
}

struct Health: View {
    let store: Store
    var body: some View {
        HStack(spacing: 10) {
            ForEach(store.snapshot.sources.keys.sorted(), id: \.self) { name in
                let fresh = store.snapshot.sources[name] == "fresh"
                Button { store.more(.sources) } label: {
                    HStack(spacing: 5) {
                        Dot(color: fresh ? .success : .waiting)
                        Text((name == "inbox" ? "Anteroom" : name.capitalized) + (fresh ? "" : " · stale")).hint()
                    }
                }
            }
            Button { Task { await store.refresh() } } label: {
                Image(systemName: "arrow.clockwise").foregroundStyle(Color.secondaryInk)
            }.keyboardShortcut("r").help("Refresh")
        }
    }
}

struct Dot: View {
    let color: Color
    var body: some View {
        Circle().fill(color).frame(width: 7, height: 7).shadow(color: color.opacity(0.6), radius: 4)
    }
}
