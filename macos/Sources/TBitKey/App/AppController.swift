import AppKit
import Carbon.HIToolbox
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
    /// Another app enabled Secure Input: macOS sends no keys to any event tap.
    @Published var secureInput = false
    /// Permission looks granted but the tap could not be created (a stale
    /// Accessibility entry after an update).
    @Published var tapFailed = false
    private var healthTimer: Timer?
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
        healthTimer = Timer.scheduledTimer(withTimeInterval: 2, repeats: true) { [weak self] _ in
            guard let self else { return }
            let secure = IsSecureEventInputEnabled()
            if secure != self.secureInput { self.secureInput = secure }
        }
        updater.schedule { [weak self] in self?.settings.checkUpdates ?? false }
        if KeyboardHook.hasPermission, hook.start() {
            hasPermission = true
        } else {
            // Not allowed yet, or allowed for an older build only (the entry no
            // longer matches this app's signature): start from a clean entry so
            // the user only has to switch TBitKey on.
            hasPermission = false
            KeyboardHook.resetPermission()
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
            self.tapFailed = !self.hook.start()
        }
    }

    func applySettings() {
        l10n.setLanguage(settings.language)
        engine.apply(settings)
        engine.setMacros(settings.macros)
        engine.setEmojis(settings.emojis)
        hook.hotkey = settings.hotkey
        hook.autocompleteFix = settings.browserFix
        hook.frontmost = currentApp ?? ""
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
