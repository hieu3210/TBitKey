import AppKit
import SwiftUI

final class AppDelegate: NSObject, NSApplicationDelegate {
    func applicationDidFinishLaunching(_ notification: Notification) {
        NSApp.setActivationPolicy(.accessory)
        AppController.shared.start()
    }
}

@main
struct TBitKeyApp: App {
    @NSApplicationDelegateAdaptor(AppDelegate.self) private var delegate
    @ObservedObject private var app = AppController.shared
    @ObservedObject private var l10n = L10n.shared

    var body: some Scene {
        MenuBarExtra {
            MenuView()
                .environmentObject(app)
                .environmentObject(app.settings)
                .environmentObject(l10n)
        } label: {
            // "V" for Vietnamese, "E" for English, like classic Vietnamese keyboards.
            Text(app.isVietnamese ? "V" : "E").font(.system(size: 13, weight: .bold, design: .rounded))
        }
        .menuBarExtraStyle(.menu)

        Window("TBitKey", id: "settings") {
            SettingsView()
                .environmentObject(app)
                .environmentObject(app.settings)
                .environmentObject(l10n)
        }
        .windowResizability(.contentSize)
        .defaultPosition(.center)
    }
}
