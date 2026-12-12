import AppKit
import SwiftUI

final class AppDelegate: NSObject, NSApplicationDelegate {
    func applicationDidFinishLaunching(_ notification: Notification) {
        NSApp.setActivationPolicy(.accessory)
        AppController.shared.start()
    }
}

enum StatusIcon {
    private static func load(_ name: String) -> NSImage? {
        // StatusX.png (18 px) + StatusX@2x.png (36 px): drawn pixel-exact for 1x and Retina.
        guard let image = Bundle.main.image(forResource: name) else { return nil }
        image.size = NSSize(width: 18, height: 18)
        image.isTemplate = false
        return image
    }
    private static let vietnamese = load("StatusV")
    private static let english = load("StatusE")
    static func image(vietnamese on: Bool) -> NSImage? { on ? vietnamese : english }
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
            // The TBit chip with "V" (Vietnamese) or "E" (English); text if the image is missing.
            if let icon = StatusIcon.image(vietnamese: app.isVietnamese) {
                Image(nsImage: icon)
            } else {
                Text(app.isVietnamese ? "V" : "E").font(.system(size: 13, weight: .bold, design: .rounded))
            }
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

        Window("TBitKey", id: "about") {
            AboutWindowView()
                .environmentObject(app)
                .environmentObject(app.settings)
                .environmentObject(l10n)
        }
        .windowResizability(.contentSize)
        .defaultPosition(.center)

        Window("TBitKey", id: "update") {
            UpdateWindowView()
                .environmentObject(app)
                .environmentObject(app.settings)
                .environmentObject(l10n)
        }
        .windowResizability(.contentSize)
        .defaultPosition(.center)
    }
}
