import SwiftUI

/// The menu bar menu. Same order as the Windows tray menu:
/// typing switch · input method · charset · options · clipboard · settings ·
/// about · updates · quit.
struct MenuView: View {
    @EnvironmentObject var app: AppController
    @EnvironmentObject var settings: Settings
    @EnvironmentObject var l10n: L10n
    @Environment(\.openWindow) private var openWindow

    var body: some View {
        if !app.hasPermission {
            Button("⚠︎ " + l10n.t("permission.title")) { open("settings") }
            Divider()
        } else if app.tapFailed {
            Button("⚠︎ " + l10n.t("warning.tap_failed")) { app.openAccessibilitySettings() }
            Divider()
        }
        if app.secureInput {
            Text("⚠︎ " + l10n.t("warning.secure_input"))
            Divider()
        }
        Toggle(isOn: Binding(get: { settings.enabled }, set: { _ in app.toggle() })) {
            Text(l10n.t("menu.vietnamese") + "   " + settings.hotkey.symbol)
        }
        Divider()
        Picker(l10n.t("menu.input_method"), selection: $settings.inputMethod) {
            ForEach(InputMethod.allCases) { Text(l10n.t($0.titleKey)).tag($0) }
        }
        Picker(l10n.t("menu.charset"), selection: $settings.charset) {
            ForEach(Charset.allCases) { Text(l10n.t($0.titleKey)).tag($0) }
        }
        Menu(l10n.t("menu.options")) {
            Toggle(l10n.t("typing.modern_tone"), isOn: $settings.modernTone)
            Toggle(l10n.t("typing.spell_check"), isOn: $settings.spellCheck)
            if settings.inputMethod == .telex {
                Toggle(l10n.t("typing.w_to_u"), isOn: $settings.wToU)
                Toggle(l10n.t("typing.brackets"), isOn: $settings.telexBrackets)
            }
            Toggle(l10n.t("typing.browser_fix"), isOn: $settings.browserFix)
            Divider()
            Toggle(l10n.t("macros.enable"), isOn: $settings.macroEnabled)
            Toggle(l10n.t("emoji.enable"), isOn: $settings.emojiEnabled)
            Divider()
            Toggle(l10n.t("apps.remember"), isOn: $settings.rememberPerApp)
            Toggle(l10n.t("general.launch_at_login"), isOn: $settings.launchAtLogin)
        }
        Divider()
        Button(l10n.t("menu.convert_clipboard")) { app.convertClipboard() }
        Button(l10n.t("menu.settings")) { open("settings") }
            .keyboardShortcut(",")
        Divider()
        Button(l10n.t("menu.about")) { open("about") }
        Button(updateTitle) { open("update") }
        Divider()
        Button(l10n.t("menu.quit")) { NSApp.terminate(nil) }
            .keyboardShortcut("q")
    }

    /// "Check for Updates…", or the available version / progress.
    private var updateTitle: String {
        switch app.updater.status {
        case let .available(version, _): return "⬆︎ " + l10n.t("menu.update", version) + "…"
        case let .downloading(version, progress):
            return l10n.t("update.downloading", version) + " \(Int(progress * 100))%"
        case .installing: return l10n.t("update.installing")
        case .installFailed: return l10n.t("menu.update_failed")
        default: return l10n.t("menu.check_update")
        }
    }

    private func open(_ id: String) {
        openWindow(id: id)
        NSApp.activate(ignoringOtherApps: true)
    }
}
