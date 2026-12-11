import SwiftUI
import UniformTypeIdentifiers

enum SettingsPage: String, CaseIterable, Identifiable {
    case general, typing, charset, macros, apps, about
    var id: String { rawValue }
    var icon: String {
        switch self {
        case .general: return "gearshape"
        case .typing: return "keyboard"
        case .charset: return "textformat.abc"
        case .macros: return "text.badge.plus"
        case .apps: return "square.grid.2x2"
        case .about: return "info.circle"
        }
    }
}

/// Transient UI state (kept outside views so the app builds without SwiftUI's
/// macro plugins, e.g. with the Command Line Tools only).
final class UIState: ObservableObject {
    static let shared = UIState()
    @Published var page: SettingsPage? = .general
    @Published var sample = "Tieengs Vieetj thaatj ddepj!"
    @Published var convertFrom: Charset = .tcvn3
    @Published var convertTo: Charset = .unicode
    @Published var convertInput = ""
    @Published var newKey = ""
    @Published var newValue = ""
    @Published var macroSelection = Set<Macro.ID>()
    @Published var appSelection = Set<String>()
}

struct SettingsView: View {
    @EnvironmentObject var app: AppController
    @EnvironmentObject var l10n: L10n
    @ObservedObject private var ui = UIState.shared

    var body: some View {
        NavigationSplitView {
            List(SettingsPage.allCases, selection: $ui.page) { p in
                Label(l10n.t("settings.\(p.rawValue)"), systemImage: p.icon).tag(p)
            }
            .navigationSplitViewColumnWidth(190)
        } detail: {
            VStack(spacing: 0) {
                if !app.hasPermission { PermissionBanner() }
                Group {
                    switch ui.page ?? .general {
                    case .general: GeneralPage()
                    case .typing: TypingPage()
                    case .charset: CharsetPage()
                    case .macros: MacrosPage()
                    case .apps: AppsPage()
                    case .about: AboutPage()
                    }
                }
                .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topLeading)
            }
        }
        .frame(width: 720, height: 500)
        .navigationTitle(l10n.t("settings.title"))
    }
}

struct PermissionBanner: View {
    @EnvironmentObject var app: AppController
    @EnvironmentObject var l10n: L10n

    var body: some View {
        HStack(alignment: .top, spacing: 12) {
            Image(systemName: "lock.shield").font(.title2).foregroundStyle(.orange)
            VStack(alignment: .leading, spacing: 6) {
                Text(l10n.t("permission.title")).font(.headline)
                Text(l10n.t("permission.body")).font(.callout).foregroundStyle(.secondary)
                HStack {
                    Button(l10n.t("permission.open")) { app.openAccessibilitySettings() }
                        .buttonStyle(.borderedProminent)
                    ProgressView().controlSize(.small)
                    Text(l10n.t("permission.waiting")).font(.caption).foregroundStyle(.secondary)
                }
            }
            Spacer()
        }
        .padding(14)
        .background(.orange.opacity(0.08))
    }
}

// MARK: - Pages

struct GeneralPage: View {
    @EnvironmentObject var settings: Settings
    @EnvironmentObject var l10n: L10n

    var body: some View {
        Form {
            Picker(l10n.t("general.language"), selection: $settings.language) {
                Text(l10n.t("general.language.system")).tag("system")
                Text(l10n.t("general.language.vi")).tag("vi")
                Text(l10n.t("general.language.en")).tag("en")
            }
            Picker(l10n.t("general.hotkey"), selection: $settings.hotkey) {
                ForEach(Hotkey.allCases) { Text($0.symbol).tag($0) }
            }
            Toggle(l10n.t("general.launch_at_login"), isOn: $settings.launchAtLogin)
        }
        .formStyle(.grouped)
    }
}

struct TypingPage: View {
    @EnvironmentObject var app: AppController
    @EnvironmentObject var settings: Settings
    @EnvironmentObject var l10n: L10n
    @ObservedObject private var ui = UIState.shared

    var body: some View {
        Form {
            Picker(l10n.t("typing.method"), selection: $settings.inputMethod) {
                ForEach(InputMethod.allCases) { Text(l10n.t($0.titleKey)).tag($0) }
            }
            .pickerStyle(.segmented)
            Toggle(isOn: $settings.modernTone) {
                Text(l10n.t("typing.modern_tone"))
                Text(l10n.t("typing.modern_tone.help"))
            }
            Toggle(isOn: $settings.spellCheck) {
                Text(l10n.t("typing.spell_check"))
                Text(l10n.t("typing.spell_check.help"))
            }
            if settings.inputMethod == .telex {
                Toggle(l10n.t("typing.brackets"), isOn: $settings.telexBrackets)
            }
            Toggle(isOn: $settings.browserFix) {
                Text(l10n.t("typing.browser_fix"))
                Text(l10n.t("typing.browser_fix.help"))
            }
            Section(l10n.t("typing.try")) {
                TextField(l10n.t("typing.try.placeholder"), text: $ui.sample)
                    .textFieldStyle(.roundedBorder)
                LabeledContent(l10n.t("typing.try.result")) {
                    Text(app.engine.preview(ui.sample))
                        .font(.title3.weight(.medium))
                        .textSelection(.enabled)
                }
                // Re-render when options change.
                .id("\(settings.inputMethod)\(settings.modernTone)\(settings.spellCheck)\(settings.telexBrackets)")
            }
        }
        .formStyle(.grouped)
    }
}

struct CharsetPage: View {
    @EnvironmentObject var settings: Settings
    @EnvironmentObject var l10n: L10n
    @ObservedObject private var ui = UIState.shared

    var body: some View {
        Form {
            Picker(selection: $settings.charset) {
                ForEach(Charset.allCases) { Text(l10n.t($0.titleKey)).tag($0) }
            } label: {
                Text(l10n.t("charset.output"))
                Text(l10n.t("charset.output.help"))
            }
            Section(l10n.t("charset.converter")) {
                HStack {
                    Picker(l10n.t("charset.from"), selection: $ui.convertFrom) {
                        ForEach(Charset.allCases) { Text(l10n.t($0.titleKey)).tag($0) }
                    }
                    Button { swap(&ui.convertFrom, &ui.convertTo) } label: { Image(systemName: "arrow.left.arrow.right") }
                        .help(l10n.t("charset.swap"))
                    Picker(l10n.t("charset.to"), selection: $ui.convertTo) {
                        ForEach(Charset.allCases) { Text(l10n.t($0.titleKey)).tag($0) }
                    }
                }
                TextEditor(text: $ui.convertInput)
                    .font(.body)
                    .frame(height: 70)
                    .overlay(alignment: .topLeading) {
                        if ui.convertInput.isEmpty {
                            Text(l10n.t("charset.input.placeholder")).foregroundStyle(.tertiary).padding(6)
                        }
                    }
                let output = Engine.convert(ui.convertInput, from: ui.convertFrom, to: ui.convertTo)
                HStack(alignment: .top) {
                    Text(output).textSelection(.enabled).frame(maxWidth: .infinity, alignment: .leading)
                    Button(l10n.t("charset.copy")) {
                        NSPasteboard.general.clearContents()
                        NSPasteboard.general.setString(output, forType: .string)
                    }
                    .disabled(ui.convertInput.isEmpty)
                }
            }
        }
        .formStyle(.grouped)
    }
}

struct MacrosPage: View {
    @EnvironmentObject var settings: Settings
    @EnvironmentObject var l10n: L10n
    @ObservedObject private var ui = UIState.shared

    var body: some View {
        VStack(alignment: .leading, spacing: 10) {
            Toggle(l10n.t("macros.enable"), isOn: $settings.macroEnabled)
            Text(l10n.t("macros.hint")).font(.callout).foregroundStyle(.secondary)
            Table(settings.macros, selection: $ui.macroSelection) {
                TableColumn(l10n.t("macros.key")) { Text($0.key).monospaced() }.width(120)
                TableColumn(l10n.t("macros.value")) { Text($0.value) }
            }
            .overlay { if settings.macros.isEmpty { Text(l10n.t("macros.empty")).foregroundStyle(.secondary) } }
            HStack {
                TextField(l10n.t("macros.key"), text: $ui.newKey).frame(width: 120)
                TextField(l10n.t("macros.value"), text: $ui.newValue)
                Button(l10n.t("macros.add")) { add() }
                    .disabled(ui.newKey.trimmingCharacters(in: .whitespaces).isEmpty || ui.newValue.isEmpty)
                    .keyboardShortcut(.defaultAction)
                Button(l10n.t("macros.remove")) {
                    settings.macros.removeAll { ui.macroSelection.contains($0.id) }
                    ui.macroSelection.removeAll()
                }
                .disabled(ui.macroSelection.isEmpty)
            }
            HStack {
                Button(l10n.t("macros.import")) { importFile() }
                Button(l10n.t("macros.export")) { exportFile() }
            }
        }
        .padding(20)
    }

    private func add() {
        let k = ui.newKey.trimmingCharacters(in: .whitespaces)
        settings.macros.removeAll { $0.key.lowercased() == k.lowercased() }
        settings.macros.append(Macro(key: k, value: ui.newValue))
        ui.newKey = ""
        ui.newValue = ""
    }

    private func importFile() {
        let panel = NSOpenPanel()
        panel.allowedContentTypes = [.plainText]
        guard panel.runModal() == .OK, let url = panel.url,
              let text = try? String(contentsOf: url, encoding: .utf8) else { return }
        var merged = settings.macros
        for m in Settings.parseMacros(text) {
            merged.removeAll { $0.key.lowercased() == m.key.lowercased() }
            merged.append(m)
        }
        settings.macros = merged
    }

    private func exportFile() {
        let panel = NSSavePanel()
        panel.nameFieldStringValue = "tbitkey-macros.txt"
        guard panel.runModal() == .OK, let url = panel.url else { return }
        try? Settings.macrosText(settings.macros).write(to: url, atomically: true, encoding: .utf8)
    }
}

struct AppsPage: View {
    @EnvironmentObject var settings: Settings
    @EnvironmentObject var l10n: L10n
    @ObservedObject private var ui = UIState.shared

    var body: some View {
        VStack(alignment: .leading, spacing: 10) {
            Toggle(l10n.t("apps.remember"), isOn: $settings.rememberPerApp)
            Divider()
            Text(l10n.t("apps.excluded")).font(.headline)
            Text(l10n.t("apps.excluded.help")).font(.callout).foregroundStyle(.secondary)
            List(settings.excludedApps, id: \.self, selection: $ui.appSelection) { id in
                HStack {
                    if let url = NSWorkspace.shared.urlForApplication(withBundleIdentifier: id) {
                        Image(nsImage: NSWorkspace.shared.icon(forFile: url.path))
                            .resizable().frame(width: 18, height: 18)
                        Text(FileManager.default.displayName(atPath: url.path))
                    } else {
                        Text(id)
                    }
                }
            }
            .overlay { if settings.excludedApps.isEmpty { Text(l10n.t("apps.empty")).foregroundStyle(.secondary) } }
            HStack {
                Button(l10n.t("apps.add")) { addApp() }
                Button(l10n.t("apps.remove")) {
                    settings.excludedApps.removeAll { ui.appSelection.contains($0) }
                    ui.appSelection.removeAll()
                }
                .disabled(ui.appSelection.isEmpty)
            }
        }
        .padding(20)
    }

    private func addApp() {
        let panel = NSOpenPanel()
        panel.allowedContentTypes = [.application]
        panel.directoryURL = URL(fileURLWithPath: "/Applications")
        panel.allowsMultipleSelection = true
        guard panel.runModal() == .OK else { return }
        for url in panel.urls {
            if let id = Bundle(url: url)?.bundleIdentifier, !settings.excludedApps.contains(id) {
                settings.excludedApps.append(id)
            }
        }
    }
}

struct AboutPage: View {
    @EnvironmentObject var app: AppController
    @EnvironmentObject var settings: Settings
    @EnvironmentObject var l10n: L10n

    var body: some View {
        VStack(spacing: 10) {
            Spacer()
            Image(nsImage: NSApp.applicationIconImage).resizable().frame(width: 96, height: 96)
            Text("TBitKey").font(.largeTitle.weight(.semibold))
            Text(l10n.t("app.tagline")).foregroundStyle(.secondary)
            Text(l10n.t("about.version", Updater.currentVersion)).font(.callout)
            Text(l10n.t("about.engine")).font(.caption).foregroundStyle(.secondary)
            Text(l10n.t("about.license")).font(.caption).foregroundStyle(.secondary)
            Divider().frame(width: 280).padding(.vertical, 6)
            if Updater.feed == nil {
                Text(l10n.t("update.unavailable")).font(.caption).foregroundStyle(.secondary)
            } else {
                Toggle(l10n.t("update.auto"), isOn: $settings.checkUpdates).toggleStyle(.checkbox)
                HStack {
                    Button(l10n.t("update.check")) { app.updater.check() }
                        .disabled(app.updater.isBusy)
                    updateStatus
                }
                if case .available = app.updater.status {
                    Text(l10n.t("update.reauth_note")).font(.caption).foregroundStyle(.secondary)
                        .multilineTextAlignment(.center).frame(maxWidth: 360)
                }
            }
            Spacer()
        }
        .frame(maxWidth: .infinity)
    }

    @ViewBuilder private var updateStatus: some View {
        switch app.updater.status {
        case .idle: EmptyView()
        case .checking: ProgressView().controlSize(.small)
        case .latest: Text(l10n.t("update.latest")).foregroundStyle(.secondary)
        case .failed: Text(l10n.t("update.failed")).foregroundStyle(.red)
        case let .available(version, url):
            Text(l10n.t("update.available", version))
            Button(l10n.t("update.install")) { app.updater.install() }.buttonStyle(.borderedProminent)
            Button(l10n.t("update.notes")) { NSWorkspace.shared.open(url) }
        case let .downloading(version, progress):
            Text(l10n.t("update.downloading", version))
            ProgressView(value: progress).frame(width: 120)
        case .installing:
            ProgressView().controlSize(.small)
            Text(l10n.t("update.installing")).foregroundStyle(.secondary)
        case let .installFailed(url):
            Text(l10n.t("update.install_failed")).foregroundStyle(.red)
            Button(l10n.t("update.download")) { NSWorkspace.shared.open(url) }
        }
    }
}
