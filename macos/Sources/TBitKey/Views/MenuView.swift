import SwiftUI

struct MenuView: View {
    @EnvironmentObject var app: AppController
    @EnvironmentObject var settings: Settings
    @EnvironmentObject var l10n: L10n
    @Environment(\.openWindow) private var openWindow

    var body: some View {
        if !app.hasPermission {
            Button("⚠︎ " + l10n.t("permission.title")) { openSettings() }
            Divider()
        } else if app.tapFailed {
            Button("⚠︎ " + l10n.t("warning.tap_failed")) { app.openAccessibilitySettings() }
            Divider()
        }
        if app.secureInput {
            Text("⚠︎ " + l10n.t("warning.secure_input"))
            Divider()
        }
        switch app.updater.status {
        case let .available(version, _):
            Button("⬆︎ " + l10n.t("menu.update", version)) { app.updater.install() }
            Divider()
        case let .downloading(version, progress):
            Text("⬆︎ " + l10n.t("update.downloading", version) + " \(Int(progress * 100))%")
            Divider()
        case .installing:
            Text("⬆︎ " + l10n.t("update.installing"))
            Divider()
        case let .installFailed(url):
            Button("⚠︎ " + l10n.t("menu.update_failed")) { NSWorkspace.shared.open(url) }
            Divider()
        default:
            EmptyView()
        }
        Button {
            app.toggle()
        } label: {
            Text((settings.enabled ? "✓ " : "    ") + l10n.t("menu.vietnamese"))
        }
        Button {
            app.toggle()
        } label: {
            Text((settings.enabled ? "    " : "✓ ") + l10n.t("menu.english"))
        }
        Text(l10n.t("menu.switch_hint", settings.hotkey.symbol))
        Divider()
        Picker(l10n.t("menu.input_method"), selection: $settings.inputMethod) {
            ForEach(InputMethod.allCases) { Text(l10n.t($0.titleKey)).tag($0) }
        }
        Picker(l10n.t("menu.charset"), selection: $settings.charset) {
            ForEach(Charset.allCases) { Text(l10n.t($0.titleKey)).tag($0) }
        }
        Button(l10n.t("menu.convert_clipboard")) { app.convertClipboard() }
        Divider()
        Button(l10n.t("menu.settings")) { openSettings() }
            .keyboardShortcut(",")
        Button(l10n.t("menu.quit")) { NSApp.terminate(nil) }
            .keyboardShortcut("q")
    }

    private func openSettings() {
        openWindow(id: "settings")
        NSApp.activate(ignoringOtherApps: true)
    }
}
