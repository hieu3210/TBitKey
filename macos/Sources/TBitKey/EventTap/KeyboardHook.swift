import AppKit
import Carbon.HIToolbox
import CoreGraphics

/// Global keyboard hook built on CGEventTap (needs Accessibility permission).
///
/// For each key it asks the engine what to do; when the engine replaces text,
/// the original key is swallowed and Backspace + Unicode text events are posted.
/// Events we post carry `marker` in `eventSourceUserData` so we skip them.
///
/// The tap runs on its own high-priority thread, so a busy main thread (UI,
/// app switches) never delays keys or makes macOS disable the tap mid-word.
final class KeyboardHook {
    private static let marker: Int64 = 0x5442_4B59 // "TBKY"

    private let engine: Engine
    private var tap: CFMachPort?
    private var runLoop: CFRunLoop?
    private let source = CGEventSource(stateID: .privateState)

    /// Pauses (µs) while replacing text: after each Backspace, between the
    /// Backspaces and the new text, and after the text. Posting everything back to
    /// back lets some apps apply a Backspace after the text that follows it
    /// (WebKit, Electron, terminals), which deletes the wrong characters.
    /// Values follow XKey's tuned defaults.
    struct Timing: Equatable {
        var backspace: useconds_t
        var wait: useconds_t
        var text: useconds_t
        static let standard = Timing(backspace: 1000, wait: 3000, text: 1500)
        static let terminal = Timing(backspace: 8000, wait: 25000, text: 8000)
    }

    // Written on the main thread, read on the tap thread.
    private let configLock = NSLock()
    private var _hotkey: Hotkey = .ctrlShift
    private var _autocompleteFix = false
    private var _frontmost = ""
    /// The "fix inline suggestions" setting.
    var autocompleteFix: Bool {
        get { configLock.lock(); defer { configLock.unlock() }; return _autocompleteFix }
        set { configLock.lock(); _autocompleteFix = newValue; configLock.unlock() }
    }
    /// Bundle id of the frontmost app; used when a key event names no target.
    var frontmost: String {
        get { configLock.lock(); defer { configLock.unlock() }; return _frontmost }
        set { configLock.lock(); _frontmost = newValue; configLock.unlock() }
    }
    var hotkey: Hotkey {
        get { configLock.lock(); defer { configLock.unlock() }; return _hotkey }
        set { configLock.lock(); _hotkey = newValue; configLock.unlock() }
    }

    /// Apps that show an inline suggestion (selected text after the caret)
    /// while typing: browser address bars, launchers, Excel cells. Corrections
    /// first type a placeholder that replaces the suggestion.
    static let autocompleteApps: Set<String> = [
        "com.google.Chrome", "com.google.Chrome.beta", "com.google.Chrome.canary", "org.chromium.Chromium",
        "com.apple.Safari", "com.apple.SafariTechnologyPreview", "org.mozilla.firefox",
        "org.mozilla.firefoxdeveloperedition", "com.microsoft.edgemac", "com.brave.Browser",
        "company.thebrowser.Browser", "company.thebrowser.dia", "com.operasoftware.Opera",
        "com.vivaldi.Vivaldi", "com.coccoc.Coccoc", "ru.yandex.desktop.yandex-browser",
        "app.zen-browser.zen", "com.openai.atlas",
        "com.apple.Spotlight", "com.apple.campo", "com.raycast.macos", "com.runningwithcrayons.Alfred",
        "com.microsoft.Excel",
    ]

    /// Launcher panels whose search field completes inline and brings the
    /// suggestion back after every edit. Spotlight's panel belongs to
    /// `com.apple.campo` on macOS 26 and later.
    static let launchers: Set<String> = [
        "com.apple.Spotlight", "com.apple.campo", "com.raycast.macos", "com.runningwithcrayons.Alfred",
    ]

    /// Terminals read keys as a byte stream and need longer pauses between the
    /// Backspaces and the new text (list from XKey).
    static let terminals: Set<String> = [
        "com.apple.Terminal", "com.googlecode.iterm2", "io.alacritty", "com.mitchellh.ghostty",
        "net.kovidgoyal.kitty", "com.github.wez.wezterm", "com.raphaelamorim.rio", "dev.warp.Warp-Stable",
        "co.zeit.hyper", "org.tabby", "com.termius-dmg.mac",
    ]

    /// Bundle ids by pid (tap thread only).
    private var bundleCache: [pid_t: String] = [:]
    private let systemWide: AXUIElement = {
        let e = AXUIElementCreateSystemWide()
        AXUIElementSetMessagingTimeout(e, 0.05)
        return e
    }()

    private func bundleId(_ pid: pid_t) -> String? {
        if let id = bundleCache[pid] { return id }
        guard let id = NSRunningApplication(processIdentifier: pid)?.bundleIdentifier else { return nil }
        if bundleCache.count > 64 { bundleCache.removeAll() }
        bundleCache[pid] = id
        return id
    }

    /// The app with keyboard focus. Spotlight, Raycast and Alfred panels take
    /// focus without becoming the frontmost app, and session-level key events
    /// often name no target process, so Accessibility is asked first. Only
    /// called when text is replaced, not for every key.
    private func receiver(of event: CGEvent) -> String {
        var value: CFTypeRef?
        if AXUIElementCopyAttributeValue(systemWide, kAXFocusedApplicationAttribute as CFString, &value) == .success,
           let v = value, CFGetTypeID(v) == AXUIElementGetTypeID() {
            var pid: pid_t = 0
            // swiftlint:disable:next force_cast
            if AXUIElementGetPid(v as! AXUIElement, &pid) == .success, pid > 0, let id = bundleId(pid) {
                return id
            }
        }
        // Spotlight does not answer Accessibility while it opens or loads results
        // (the first word typed came out wrong); the window server still knows
        // its panel is on screen.
        if let id = visibleLauncher() { return id }
        let pid = pid_t(event.getIntegerValueField(.eventTargetUnixProcessID))
        if pid > 0, let id = bundleId(pid) { return id }
        return frontmost
    }
    /// A launcher panel on screen (floating windows only), from the window list.
    private func visibleLauncher() -> String? {
        let opts: CGWindowListOption = [.optionOnScreenOnly, .excludeDesktopElements]
        guard let windows = CGWindowListCopyWindowInfo(opts, kCGNullWindowID) as? [[String: Any]] else { return nil }
        for w in windows {
            guard (w[kCGWindowLayer as String] as? Int ?? 0) > 0,
                  let pid = w[kCGWindowOwnerPID as String] as? pid_t, pid > 0,
                  let id = bundleId(pid), Self.launchers.contains(id)
            else { continue }
            return id
        }
        return nil
    }

    /// Called on the main thread when the switch hotkey is pressed.
    var onToggle: (() -> Void)?

    // Modifier-only hotkey state (⌃⇧ / ⌥⇧): fire on release if no key was pressed.
    private var hotkeyArmed = false
    /// Modifiers seen in the last flagsChanged event (tap thread only).
    private var lastMods: CGEventFlags = []
    /// Physical keys currently held down (tap thread only).
    private var heldKeys = Set<Int64>()
    /// Keys used to carry Unicode text (A, B, F). The first one not physically
    /// held is used: if it were held, macOS would treat our event as a repeat of
    /// that key and press-and-hold (the accent menu) could swallow the text.
    /// Letters are never dead keys, so this also works with US International etc.
    private static let carrierKeys: [CGKeyCode] = [0, 11, 3]

    init(engine: Engine) {
        self.engine = engine
        source?.userData = Self.marker
    }

    var isRunning: Bool { tap.map { CGEvent.tapIsEnabled(tap: $0) } ?? false }

    static var hasPermission: Bool { AXIsProcessTrusted() }

    static func requestPermission() {
        let key = kAXTrustedCheckOptionPrompt.takeUnretainedValue() as String
        _ = AXIsProcessTrustedWithOptions([key: true] as CFDictionary)
    }

    /// Removes TBitKey's Accessibility entry. An entry made for a build with a
    /// different code signature (an update, before releases were signed with a
    /// fixed certificate) still shows as enabled but no longer applies, and the
    /// user had to remove and re-add the app by hand. After this, the prompt
    /// adds a fresh entry and switching it on is enough.
    static func resetPermission() {
        guard let id = Bundle.main.bundleIdentifier else { return }
        let p = Process()
        p.executableURL = URL(fileURLWithPath: "/usr/bin/tccutil")
        p.arguments = ["reset", "Accessibility", id]
        p.standardOutput = FileHandle.nullDevice
        p.standardError = FileHandle.nullDevice
        do { try p.run() } catch { return }
        p.waitUntilExit()
    }

    @discardableResult
    func start() -> Bool {
        if tap != nil { return true }
        var ok = false
        let ready = DispatchSemaphore(value: 0)
        let thread = Thread { [weak self] in
            guard let self, let t = self.createTap() else {
                ready.signal()
                return
            }
            let src = CFMachPortCreateRunLoopSource(kCFAllocatorDefault, t, 0)
            CFRunLoopAddSource(CFRunLoopGetCurrent(), src, .commonModes)
            CGEvent.tapEnable(tap: t, enable: true)
            self.tap = t
            _ = self.visibleLauncher() // the first window-list query is slow (~80 ms): pay it now
            self.runLoop = CFRunLoopGetCurrent()
            ok = true
            ready.signal()
            CFRunLoopRun()
        }
        thread.name = "TBitKey.EventTap"
        thread.qualityOfService = .userInteractive
        thread.start()
        ready.wait()
        return ok
    }

    private func createTap() -> CFMachPort? {
        let mask: CGEventMask =
            (1 << CGEventType.keyDown.rawValue) | (1 << CGEventType.keyUp.rawValue) |
            (1 << CGEventType.flagsChanged.rawValue) | (1 << CGEventType.leftMouseDown.rawValue) | (1 << CGEventType.rightMouseDown.rawValue) |
            (1 << CGEventType.otherMouseDown.rawValue)
        let me = Unmanaged.passUnretained(self).toOpaque()
        return CGEvent.tapCreate(
            tap: .cgSessionEventTap, place: .headInsertEventTap, options: .defaultTap,
            eventsOfInterest: mask,
            callback: { proxy, type, event, refcon in
                guard let refcon else { return Unmanaged.passUnretained(event) }
                let hook = Unmanaged<KeyboardHook>.fromOpaque(refcon).takeUnretainedValue()
                return hook.handle(proxy: proxy, type: type, event: event)
            },
            userInfo: me
        )
    }

    func stop() {
        if let t = tap { CGEvent.tapEnable(tap: t, enable: false) }
        if let rl = runLoop { CFRunLoopStop(rl) }
        tap = nil
        runLoop = nil
    }

    // MARK: - Event handling

    private func handle(proxy: CGEventTapProxy, type: CGEventType, event: CGEvent) -> Unmanaged<CGEvent>? {
        switch type {
        case .tapDisabledByTimeout, .tapDisabledByUserInput:
            heldKeys.removeAll() // key-ups may have been missed
            // Keys typed while the tap was off never reached the engine, so its
            // idea of the current word is stale: start over instead of deleting
            // characters that are not part of the word.
            engine.reset()
            hotkeyArmed = false
            if let t = tap { CGEvent.tapEnable(tap: t, enable: true) }
            return Unmanaged.passUnretained(event)
        case .leftMouseDown, .rightMouseDown, .otherMouseDown:
            engine.reset()
            return Unmanaged.passUnretained(event)
        case .flagsChanged:
            handleFlags(event)
            return Unmanaged.passUnretained(event)
        case .keyUp:
            if event.getIntegerValueField(.eventSourceUserData) != Self.marker {
                heldKeys.remove(event.getIntegerValueField(.keyboardEventKeycode))
            }
            return Unmanaged.passUnretained(event)
        case .keyDown:
            break
        default:
            return Unmanaged.passUnretained(event)
        }

        if event.getIntegerValueField(.eventSourceUserData) == Self.marker {
            return Unmanaged.passUnretained(event)
        }
        hotkeyArmed = false
        heldKeys.insert(event.getIntegerValueField(.keyboardEventKeycode))

        let keyCode = Int(event.getIntegerValueField(.keyboardEventKeycode))
        let flags = event.flags

        if isKeyHotkey(keyCode: keyCode, flags: flags) {
            toggleOnMain()
            return nil
        }

        // Shortcuts and Option-characters: not typing, forget the word.
        if flags.contains(.maskCommand) || flags.contains(.maskControl) || flags.contains(.maskAlternate) {
            engine.reset()
            return Unmanaged.passUnretained(event)
        }

        switch keyCode {
        case kVK_Delete:
            return apply(engine.backspace(), proxy: proxy, event: event)
        case kVK_Return, kVK_ANSI_KeypadEnter, kVK_Tab, kVK_Escape, kVK_ForwardDelete,
             kVK_LeftArrow, kVK_RightArrow, kVK_UpArrow, kVK_DownArrow,
             kVK_Home, kVK_End, kVK_PageUp, kVK_PageDown:
            engine.reset()
            return Unmanaged.passUnretained(event)
        default:
            break
        }

        var length = 0
        var chars = [UniChar](repeating: 0, count: 4)
        event.keyboardGetUnicodeString(maxStringLength: 4, actualStringLength: &length, unicodeString: &chars)
        guard length == 1, let scalar = Unicode.Scalar(chars[0]) else {
            engine.reset()
            return Unmanaged.passUnretained(event)
        }
        return apply(engine.process(scalar), proxy: proxy, event: event)
    }

    private func apply(_ action: KeyAction, proxy: CGEventTapProxy, event: CGEvent) -> Unmanaged<CGEvent>? {
        switch action {
        case .passThrough:
            return Unmanaged.passUnretained(event)
        case let .replace(backspaces, text):
            // An inline suggestion may be selected after the caret: typing a
            // character replaces it, and one more Backspace removes that character.
            let app = receiver(of: event)
            let fix = autocompleteFix && backspaces > 0 && Self.autocompleteApps.contains(app)
            let count = backspaces + (fix ? 1 : 0)
            // Stamp the posted events with the swallowed key's time (plus 1 ns each).
            // When typing fast the next real key is often already queued with a
            // later time; keeping our events earlier preserves the order for apps
            // that sort or drop key events by timestamp.
            var stamp = event.timestamp
            if fix, Self.launchers.contains(app) {
                // Spotlight & co. bring their suggestion back after each Backspace,
                // so the next Backspace removes the suggestion instead of a letter
                // ("tieengs" gave "tieếng"). Replace the suggestion with a
                // placeholder, select the placeholder and the letters to replace
                // (moving the selection is not an edit), and type over them.
                postText("\u{202F}", proxy: proxy, stamp: &stamp)
                usleep(8000)
                for _ in 0..<count {
                    postKey(CGKeyCode(kVK_LeftArrow), flags: .maskShift, proxy: proxy, stamp: &stamp)
                    usleep(1000)
                }
                postText(text, proxy: proxy, stamp: &stamp)
                usleep(3000)
                return nil
            }
            let pause = Self.terminals.contains(app) ? Timing.terminal : Timing.standard
            if fix {
                postText("\u{202F}", proxy: proxy, stamp: &stamp)
                usleep(1000)
            }
            for _ in 0..<count {
                postKey(CGKeyCode(kVK_Delete), proxy: proxy, stamp: &stamp)
                usleep(pause.backspace)
            }
            if count > 0 { usleep(pause.wait) }
            postText(text, proxy: proxy, stamp: &stamp)
            // Let the app take the text before the next real key is released to it.
            if count > 0 { usleep(pause.text) }
            return nil
        }
    }

    private func postKey(_ code: CGKeyCode, flags: CGEventFlags = [], proxy: CGEventTapProxy, stamp: inout CGEventTimestamp) {
        for down in [true, false] {
            guard let e = CGEvent(keyboardEventSource: source, virtualKey: code, keyDown: down) else { continue }
            e.flags = flags
            stamp &+= 1
            e.timestamp = stamp
            e.tapPostEvent(proxy)
        }
    }

    private func postText(_ text: String, proxy: CGEventTapProxy, stamp: inout CGEventTimestamp) {
        let units = Array(text.utf16)
        let carrier = Self.carrierKeys.first { !heldKeys.contains(Int64($0)) } ?? Self.carrierKeys[0]
        var i = 0
        while i < units.count {
            // Do not split a surrogate pair across events.
            var end = min(i + 16, units.count)
            if end < units.count, UTF16.isLeadSurrogate(units[end - 1]) { end -= 1 }
            var chunk = Array(units[i..<end])
            for down in [true, false] {
                guard let e = CGEvent(keyboardEventSource: source, virtualKey: carrier, keyDown: down) else { continue }
                e.flags = []
                e.keyboardSetUnicodeString(stringLength: chunk.count, unicodeString: &chunk)
                stamp &+= 1
                e.timestamp = stamp
                e.tapPostEvent(proxy)
            }
            i = end
        }
    }

    // MARK: - Hotkey

    private func isKeyHotkey(keyCode: Int, flags: CGEventFlags) -> Bool {
        let mods = flags.intersection([.maskCommand, .maskControl, .maskAlternate, .maskShift])
        switch hotkey {
        case .ctrlSpace: return keyCode == kVK_Space && mods == .maskControl
        case .altZ: return keyCode == kVK_ANSI_Z && mods == .maskAlternate
        default: return false
        }
    }

    private func toggleOnMain() {
        DispatchQueue.main.async { [weak self] in self?.onToggle?() }
    }

    private func handleFlags(_ event: CGEvent) {
        let mods = event.flags.intersection([.maskCommand, .maskControl, .maskAlternate, .maskShift])
        // Shift alone is part of typing ("Gias" → "Giá", "DDaauf" → "Đầu"): keep
        // the word. Pressing ⌘/⌃/⌥ starts a shortcut, so the word ends there.
        let newlyPressed = mods.subtracting(lastMods)
        lastMods = mods
        if !newlyPressed.intersection([.maskCommand, .maskControl, .maskAlternate]).isEmpty {
            engine.reset()
        }
        let target: CGEventFlags
        switch hotkey {
        case .ctrlShift: target = [.maskControl, .maskShift]
        case .altShift: target = [.maskAlternate, .maskShift]
        default: return
        }
        if mods == target {
            hotkeyArmed = true
        } else if mods.isEmpty, hotkeyArmed {
            hotkeyArmed = false
            engine.reset()
            toggleOnMain()
        } else if !target.contains(mods) {
            hotkeyArmed = false
        }
    }
}
