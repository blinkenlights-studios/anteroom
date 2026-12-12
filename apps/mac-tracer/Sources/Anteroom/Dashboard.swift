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

    var body: some View {
        VStack(spacing: 0) {
            header
            Divider()
            if let offline = store.offline {
                Text(offline).foregroundStyle(Color.waiting).padding(10)
            }
            if let pending = store.pending {
                HStack {
                    Text(store.sending ? "Sending…" : "Waiting for confirmation · \(pending.id)")
                    if !store.sending {
                        Button("Check receipt") { Task { await store.checkReceipt() } }
                            .foregroundStyle(Color.focus)
                    }
                }.padding(10)
            } else if let notice = store.notice {
                HStack {
                    Text(notice)
                    Button("Dismiss") { store.notice = nil }.foregroundStyle(Color.focus)
                }.padding(10)
            }
            Group {
                switch store.page {
                case .agents: Agents(store: store)
                case .inbox: Inbox(store: store)
                case .work:
                    if let work = store.snapshot.work {
                        WorkView(store: store, work: work)
                    } else {
                        Label("No work data available from this core.", systemImage: "folder")
                            .foregroundStyle(Color.secondaryInk)
                    }
                }
            }
            .frame(maxWidth: .infinity, maxHeight: .infinity)
            .background(RadialGradient(colors: [Color(hex: 0x10242f), .panel],
                                       center: .topTrailing, startRadius: 0, endRadius: 700))
        }
        .background(Color.panel)
        .frame(minWidth: 890, minHeight: 580)
        .font(.custom("Avenir Next", size: 15))
        .foregroundStyle(Color.ink)
        .buttonStyle(.plain)
        .tint(Color.focus)
        .preferredColorScheme(.dark)
        .ignoresSafeArea()
    }

    private var header: some View {
        HStack(spacing: 8) {
            BrandMark()
            Text("Anteroom").font(.custom("Avenir Next", size: 20).weight(.bold)).padding(.trailing, 22)
            ForEach(Page.allCases, id: \.self) { page in
                let selected = page == store.page
                Button {
                    store.navigate(page)
                } label: {
                    HStack(spacing: 7) {
                        Image(systemName: page.symbol)
                        Text(page.rawValue).fontWeight(.semibold)
                        if page == .inbox && !store.snapshot.questions.isEmpty {
                            Text("\(store.snapshot.questions.count)")
                                .font(.system(size: 12, weight: .bold)).foregroundStyle(Color.focus)
                                .padding(4).frame(minWidth: 21).background(Color.focus.opacity(0.14), in: Capsule())
                        }
                    }
                    .padding(.horizontal, 10).frame(maxHeight: .infinity)
                    .contentShape(Rectangle())
                    .foregroundStyle(selected ? Color.focus : .secondaryInk)
                    .overlay(alignment: .bottom) {
                        if selected { Rectangle().fill(Color.focus).frame(height: 2).shadow(color: .focus, radius: 5) }
                    }
                }
                .accessibilityAddTraits(selected ? .isSelected : [])
            }
            Spacer()
            Circle().fill(store.offline == nil ? Color.success : .waiting).frame(width: 7, height: 7)
            Text(store.offline == nil ? "Local core" : "Offline").font(.system(size: 13)).foregroundStyle(Color.secondaryInk)
            Button { Task { await store.refresh() } } label: {
                Image(systemName: "arrow.clockwise").padding(8)
            }.help("Refresh").keyboardShortcut("r")
        }
        .padding(.leading, 82).padding(.trailing, 18).frame(height: 64)
        .background(Color(hex: 0x0b101b))
    }
}

struct Sidebar<Content: View>: View {
    let title: String
    @ViewBuilder var content: Content

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 16) {
                Text(title).font(.system(size: 28, weight: .bold))
                content
            }
            .frame(maxWidth: .infinity, alignment: .leading).padding(22)
        }
        .frame(width: 310)
        .background(Color(hex: 0x080d16))
        .overlay(alignment: .trailing) { Rectangle().fill(Color.line).frame(width: 1) }
    }
}

struct SelectionRow<Content: View>: View {
    let selected: Bool
    let action: () -> Void
    @ViewBuilder var content: Content

    var body: some View {
        Button(action: action) {
            VStack(alignment: .leading, spacing: 8) { content }
                .frame(maxWidth: .infinity, alignment: .leading).padding(14)
                .panel(selected ? Color(hex: 0x10222f) : .raised,
                       stroke: selected ? Color.focus.opacity(0.44) : .line)
                .contentShape(Rectangle())
        }
        .accessibilityAddTraits(selected ? .isSelected : [])
    }
}
