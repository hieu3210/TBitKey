import AppKit
import Carbon.HIToolbox
import CoreGraphics

/// Global keyboard hook built on CGEventTap (needs Accessibility permission).
///
/// For each key it asks the engine what to do; when the engine replaces text,
/// the original key is swallowed and Backspace + Unicode text events are posted.
/// Events we post carry `marker` in `eventSourceUserData` so we skip them.
final class KeyboardHook {
    private static let marker: Int64 = 0x5442_4B59 // "TBKY"

    private let engine: Engine
    private var tap: CFMachPort?
    private var runLoopSource: CFRunLoopSource?
    private let source = CGEventSource(stateID: .privateState)

    var hotkey: Hotkey = .ctrlShift
    /// The frontmost app is a web browser and the address-bar fix is on.
    var browserFix = false
    /// Called when the switch hotkey is pressed.
    var onToggle: (() -> Void)?

    // Modifier-only hotkey state (⌃⇧ / ⌥⇧): fire on release if no key was pressed.
    private var hotkeyArmed = false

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

    @discardableResult
    func start() -> Bool {
        if tap != nil { return true }
        let mask: CGEventMask =
            (1 << CGEventType.keyDown.rawValue) | (1 << CGEventType.flagsChanged.rawValue) |
            (1 << CGEventType.leftMouseDown.rawValue) | (1 << CGEventType.rightMouseDown.rawValue) |
            (1 << CGEventType.otherMouseDown.rawValue)
        let me = Unmanaged.passUnretained(self).toOpaque()
        guard let t = CGEvent.tapCreate(
            tap: .cgSessionEventTap, place: .headInsertEventTap, options: .defaultTap,
            eventsOfInterest: mask,
            callback: { proxy, type, event, refcon in
                guard let refcon else { return Unmanaged.passUnretained(event) }
                let hook = Unmanaged<KeyboardHook>.fromOpaque(refcon).takeUnretainedValue()
                return hook.handle(proxy: proxy, type: type, event: event)
            },
            userInfo: me
        ) else { return false }
        tap = t
        runLoopSource = CFMachPortCreateRunLoopSource(kCFAllocatorDefault, t, 0)
        CFRunLoopAddSource(CFRunLoopGetMain(), runLoopSource, .commonModes)
        CGEvent.tapEnable(tap: t, enable: true)
        return true
    }

    func stop() {
        if let t = tap { CGEvent.tapEnable(tap: t, enable: false) }
        if let s = runLoopSource { CFRunLoopRemoveSource(CFRunLoopGetMain(), s, .commonModes) }
        tap = nil
        runLoopSource = nil
    }

    // MARK: - Event handling

    private func handle(proxy: CGEventTapProxy, type: CGEventType, event: CGEvent) -> Unmanaged<CGEvent>? {
        switch type {
        case .tapDisabledByTimeout, .tapDisabledByUserInput:
            if let t = tap { CGEvent.tapEnable(tap: t, enable: true) }
            return Unmanaged.passUnretained(event)
        case .leftMouseDown, .rightMouseDown, .otherMouseDown:
            engine.reset()
            return Unmanaged.passUnretained(event)
        case .flagsChanged:
            handleFlags(event)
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

        let keyCode = Int(event.getIntegerValueField(.keyboardEventKeycode))
        let flags = event.flags

        if isKeyHotkey(keyCode: keyCode, flags: flags) {
            onToggle?()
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
            var count = backspaces
            if browserFix, backspaces > 0 {
                // An inline suggestion may be selected after the caret: typing a
                // character replaces it, and one more Backspace removes that character.
                postText("\u{202F}", proxy: proxy)
                count += 1
            }
            for _ in 0..<count { postKey(CGKeyCode(kVK_Delete), proxy: proxy) }
            postText(text, proxy: proxy)
            return nil
        }
    }

    private func postKey(_ code: CGKeyCode, proxy: CGEventTapProxy) {
        for down in [true, false] {
            guard let e = CGEvent(keyboardEventSource: source, virtualKey: code, keyDown: down) else { continue }
            e.flags = []
            e.tapPostEvent(proxy)
        }
    }

    private func postText(_ text: String, proxy: CGEventTapProxy) {
        let units = Array(text.utf16)
        var i = 0
        while i < units.count {
            // Do not split a surrogate pair across events.
            var end = min(i + 16, units.count)
            if end < units.count, UTF16.isLeadSurrogate(units[end - 1]) { end -= 1 }
            var chunk = Array(units[i..<end])
            for down in [true, false] {
                guard let e = CGEvent(keyboardEventSource: source, virtualKey: 0, keyDown: down) else { continue }
                e.flags = []
                e.keyboardSetUnicodeString(stringLength: chunk.count, unicodeString: &chunk)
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

    private func handleFlags(_ event: CGEvent) {
        engine.reset()
        let mods = event.flags.intersection([.maskCommand, .maskControl, .maskAlternate, .maskShift])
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
            onToggle?()
        } else if !target.contains(mods) {
            hotkeyArmed = false
        }
    }
}
