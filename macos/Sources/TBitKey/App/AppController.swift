import AppKit
import Combine
import SwiftUI

/// Owns the engine, the keyboard hook and the settings; keeps them in sync.
final class AppController: ObservableObject {
    static let shared = AppController()

    let settings = Settings()
    let l10n = L10n.shared
    let engine = Engine()
    let updater = Updater()
    private(set) lazy var hook = KeyboardHook(engine: engine)

    @Published var hasPermission = KeyboardHook.hasPermission
    @Published var notice: String?

    private var permissionTimer: Timer?
    private var currentApp: String?
    private var cancellables = Set<AnyCancellable>()

    private init() {
        settings.onChange = { [weak self] in self?.applySettings() }
        hook.onToggle = { [weak self] in self?.toggle() }
        // Menu and settings observe the controller; forward update status changes.
        updater.objectWillChange.sink { [weak self] in self?.objectWillChange.send() }.store(in: &cancellables)
        applySettings()

        NSWorkspace.shared.notificationCenter.addObserver(
            forName: NSWorkspace.didActivateApplicationNotification, object: nil, queue: .main
        ) { [weak self] note in
            let app = note.userInfo?[NSWorkspace.applicationUserInfoKey] as? NSRunningApplication
            self?.appActivated(app?.bundleIdentifier)
        }
        currentApp = NSWorkspace.shared.frontmostApplication?.bundleIdentifier
    }

    func start() {
        updater.schedule { [weak self] in self?.settings.checkUpdates ?? false }
        if KeyboardHook.hasPermission {
            hasPermission = true
            hook.start()
        } else {
            KeyboardHook.requestPermission()
            waitForPermission()
        }
    }

    private func waitForPermission() {
        permissionTimer?.invalidate()
        permissionTimer = Timer.scheduledTimer(withTimeInterval: 1, repeats: true) { [weak self] t in
            guard let self, KeyboardHook.hasPermission else { return }
            t.invalidate()
            self.hasPermission = true
            self.hook.start()
        }
    }

    func applySettings() {
        l10n.setLanguage(settings.language)
        engine.apply(settings)
        engine.setMacros(settings.macros)
        hook.hotkey = settings.hotkey
        hook.browserFix = settings.browserFix && Self.browsers.contains(currentApp ?? "")
        hook.timing = Self.terminals.contains(currentApp ?? "") ? .terminal : .standard
        engine.enabled = settings.enabled && !isExcluded(currentApp)
        objectWillChange.send()
    }

    var isVietnamese: Bool { settings.enabled }

    func toggle() {
        settings.enabled.toggle()
        if settings.rememberPerApp, let app = currentApp {
            settings.appStates[app] = settings.enabled
            settings.save()
        }
        if settings.enabled, isExcluded(currentApp) { engine.enabled = false }
    }

    static let browsers: Set<String> = [
        "com.google.Chrome", "com.google.Chrome.beta", "com.google.Chrome.canary", "org.chromium.Chromium",
        "com.apple.Safari", "com.apple.SafariTechnologyPreview", "org.mozilla.firefox",
        "org.mozilla.firefoxdeveloperedition", "com.microsoft.edgemac", "com.brave.Browser",
        "company.thebrowser.Browser", "com.operasoftware.Opera", "com.vivaldi.Vivaldi",
        "com.coccoc.Coccoc", "ru.yandex.desktop.yandex-browser", "app.zen-browser.zen",
    ]

    /// Terminals read keys as a byte stream and need longer pauses between the
    /// Backspaces and the new text (list from XKey).
    static let terminals: Set<String> = [
        "com.apple.Terminal", "com.googlecode.iterm2", "io.alacritty", "com.mitchellh.ghostty",
        "net.kovidgoyal.kitty", "com.github.wez.wezterm", "com.raphaelamorim.rio", "dev.warp.Warp-Stable",
        "co.zeit.hyper", "org.tabby", "com.termius-dmg.mac",
    ]

    private func isExcluded(_ bundleId: String?) -> Bool {
        guard let id = bundleId else { return false }
        return settings.excludedApps.contains(id)
    }

    private func appActivated(_ bundleId: String?) {
        engine.reset()
        currentApp = bundleId
        guard let id = bundleId, id != Bundle.main.bundleIdentifier else { return }
        if settings.rememberPerApp, let saved = settings.appStates[id], saved != settings.enabled {
            settings.enabled = saved // triggers applySettings
        } else {
            applySettings()
        }
    }

    // MARK: Actions

    func convertClipboard() {
        let pb = NSPasteboard.general
        guard let text = pb.string(forType: .string) else { return }
        // Clipboard text in a legacy charset is converted to Unicode precomposed;
        // the source charset is the one chosen for typing, or TCVN3 when typing in Unicode.
        let from: Charset = settings.charset == .unicode ? .tcvn3 : settings.charset
        let out = Engine.convert(text, from: from, to: .unicode)
        pb.clearContents()
        pb.setString(out, forType: .string)
        notice = l10n.t("charset.clipboard_done")
    }

    func openAccessibilitySettings() {
        if let url = URL(string: "x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility") {
            NSWorkspace.shared.open(url)
        }
    }
}
