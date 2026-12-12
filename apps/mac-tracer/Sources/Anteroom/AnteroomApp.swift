import AppKit
import SwiftUI
import UserNotifications

@main
struct AnteroomApp: App {
    @NSApplicationDelegateAdaptor(AppDelegate.self) private var delegate
    var body: some Scene {
        Settings { EmptyView() }
    }
}

@MainActor
final class AppDelegate: NSObject, NSApplicationDelegate, NSWindowDelegate, UNUserNotificationCenterDelegate {
    private let store = Store(directory: CommandLine.arguments.dropFirst().first.map {
        URL(fileURLWithPath: $0, isDirectory: true)
    })
    private var window: NSWindow!
    private var statusItem: NSStatusItem!

    func applicationDidFinishLaunching(_ notification: Notification) {
        NSApp.setActivationPolicy(.regular)
        window = NSWindow(contentRect: NSRect(x: 0, y: 0, width: 1280, height: 804),
                          styleMask: [.titled, .closable, .resizable, .miniaturizable, .fullSizeContentView],
                          backing: .buffered, defer: false)
        window.title = "Anteroom"
        window.titleVisibility = .hidden
        window.titlebarAppearsTransparent = true
        window.isMovableByWindowBackground = true
        window.isReleasedWhenClosed = false
        window.appearance = NSAppearance(named: .darkAqua)
        let host = NSHostingView(rootView: Dashboard(store: store))
        host.sizingOptions = []
        window.contentView = host
        window.contentMinSize = NSSize(width: 1030, height: 670)
        window.delegate = self
        let name = "AnteroomDashboard"
        if !window.setFrameUsingName(name) || window.frame.width < 1030 || window.frame.height < 670 {
            window.setContentSize(NSSize(width: 1280, height: 804))
            window.center()
        }
        window.setFrameAutosaveName(name)
        showWindow()

        statusItem = NSStatusBar.system.statusItem(withLength: NSStatusItem.variableLength)
        if let button = statusItem.button {
            button.image = NSImage(systemSymbolName: "tray", accessibilityDescription: "Open Anteroom Inbox")
            button.imagePosition = .imageLeading
            button.title = " –"
            button.target = self
            button.action = #selector(openInbox)
        }

        if Bundle.main.bundleIdentifier != nil {
            let center = UNUserNotificationCenter.current()
            center.delegate = self
            center.requestAuthorization(options: [.alert, .sound]) { _, _ in }
        }
        store.onInboxChange = { [weak self] count, arrivals in
            guard let count else {
                self?.statusItem.button?.title = " –"
                self?.statusItem.button?.toolTip = "Inbox unavailable"
                return
            }
            self?.statusItem.button?.title = " \(count)"
            self?.statusItem.button?.toolTip = "\(count) waiting on you"
            if Bundle.main.bundleIdentifier != nil {
                for id in arrivals { self?.notify(id) }
            }
        }

        // Poll for urgent questions even while the window is closed.
        Task {
            while !Task.isCancelled {
                await store.refresh()
                try? await Task.sleep(for: .seconds(3))
            }
        }
    }

    func applicationShouldTerminateAfterLastWindowClosed(_ sender: NSApplication) -> Bool { false }

    func applicationShouldHandleReopen(_ sender: NSApplication, hasVisibleWindows flag: Bool) -> Bool {
        showWindow()
        return true
    }

    func applicationDidBecomeActive(_ notification: Notification) {
        Task { await store.refresh() }
    }

    func windowWillClose(_ notification: Notification) {
        store.dismiss()
        store.undo()
    }

    private func showWindow() {
        NSApp.activate()
        if window.isMiniaturized { window.deminiaturize(nil) }
        window.makeKeyAndOrderFront(nil)
    }

    @objc private func openInbox() {
        store.navigate(.inbox)
        showWindow()
    }

    private func notify(_ id: String) {
        guard UserDefaults.standard.object(forKey: "urgentAlerts") as? Bool != false else { return }
        let content = UNMutableNotificationContent()
        content.title = "Urgent question"
        content.body = "An agent is waiting for your answer in Anteroom."
        content.sound = .default
        let request = UNNotificationRequest(identifier: id, content: content, trigger: nil)
        UNUserNotificationCenter.current().add(request) { [weak self] error in
            if error != nil {
                Task { @MainActor in self?.store.notice = "Couldn’t post the notification. Check System Settings." }
            }
        }
    }

    nonisolated func userNotificationCenter(_ center: UNUserNotificationCenter,
                                            willPresent notification: UNNotification) async
        -> UNNotificationPresentationOptions {
        [.banner, .sound]
    }

    nonisolated func userNotificationCenter(_ center: UNUserNotificationCenter,
                                            didReceive response: UNNotificationResponse) async {
        let id = response.notification.request.identifier
        await MainActor.run {
            store.navigate(.inbox, id: id)
            showWindow()
        }
    }
}
