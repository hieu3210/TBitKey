import CTBitKey
import Foundation

enum InputMethod: String, CaseIterable, Codable, Identifiable {
    case telex, simpleTelex = "simple-telex", vni, viqr
    var id: String { rawValue }
    var code: UInt32 {
        switch self {
        case .telex: return UInt32(TBK_TELEX)
        case .simpleTelex: return UInt32(TBK_SIMPLE_TELEX)
        case .vni: return UInt32(TBK_VNI)
        case .viqr: return UInt32(TBK_VIQR)
        }
    }
    var titleKey: String {
        switch self {
        case .telex: return "method.telex"
        case .simpleTelex: return "method.simple_telex"
        case .vni: return "method.vni"
        case .viqr: return "method.viqr"
        }
    }
}

enum Charset: String, CaseIterable, Codable, Identifiable {
    case unicode, unicodeComposite = "unicode-composite", tcvn3, vniWindows = "vni-windows", viqr, viscii, cp1258
    var id: String { rawValue }
    var code: UInt32 {
        switch self {
        case .unicode: return UInt32(TBK_CS_UNICODE)
        case .unicodeComposite: return UInt32(TBK_CS_UNICODE_COMPOSITE)
        case .tcvn3: return UInt32(TBK_CS_TCVN3)
        case .vniWindows: return UInt32(TBK_CS_VNI_WINDOWS)
        case .viqr: return UInt32(TBK_CS_VIQR)
        case .viscii: return UInt32(TBK_CS_VISCII)
        case .cp1258: return UInt32(TBK_CS_CP1258)
        }
    }
    var titleKey: String {
        switch self {
        case .unicode: return "charset.unicode"
        case .unicodeComposite: return "charset.unicode_composite"
        case .tcvn3: return "charset.tcvn3"
        case .vniWindows: return "charset.vni_windows"
        case .viqr: return "charset.viqr"
        case .viscii: return "charset.viscii"
        case .cp1258: return "charset.cp1258"
        }
    }
}

/// What to do with a keystroke.
enum KeyAction {
    case passThrough
    case replace(backspaces: Int, text: String)
}

/// Thin Swift wrapper over the Rust engine (`core/include/tbitkey.h`).
/// Only used from the main thread (the event tap runs on the main run loop).
/// Thread-safe wrapper: the keyboard hook calls it from its own thread while
/// settings are applied from the main thread.
final class Engine {
    private let ptr: OpaquePointer
    private let lock = NSLock()

    init() { ptr = tbk_engine_new() }
    deinit { tbk_engine_free(ptr) }

    private func locked<T>(_ body: () -> T) -> T {
        lock.lock()
        defer { lock.unlock() }
        return body()
    }

    var enabled: Bool {
        get { locked { tbk_is_enabled(ptr) } }
        set { locked { tbk_set_enabled(ptr, newValue) } }
    }

    func apply(_ s: Settings) {
        locked {
            tbk_set_input_method(ptr, s.inputMethod.code)
            tbk_set_charset(ptr, s.charset.code)
            tbk_set_option(ptr, UInt32(TBK_OPT_MODERN_TONE), s.modernTone)
            tbk_set_option(ptr, UInt32(TBK_OPT_SPELL_CHECK), s.spellCheck)
            tbk_set_option(ptr, UInt32(TBK_OPT_TELEX_BRACKETS), s.telexBrackets)
            tbk_set_option(ptr, UInt32(TBK_OPT_MACRO), s.macroEnabled)
            tbk_set_option(ptr, UInt32(TBK_OPT_EMOJI), s.emojiEnabled)
            tbk_set_option(ptr, UInt32(TBK_OPT_W_TO_U), s.wToU)
        }
    }

    func setMacros(_ macros: [Macro]) {
        locked {
            tbk_macro_clear(ptr)
            for m in macros { tbk_macro_set(ptr, m.key, m.value) }
        }
    }

    func setEmojis(_ emojis: [Macro]) {
        locked {
            tbk_emoji_clear(ptr)
            for m in emojis { tbk_emoji_set(ptr, m.key, m.value) }
        }
    }

    static var defaultEmojis: String { String(cString: tbk_emoji_defaults()) }

    func reset() { locked { tbk_reset(ptr) } }

    func process(_ scalar: Unicode.Scalar) -> KeyAction {
        var r = TbkResult()
        locked { tbk_process_key(ptr, scalar.value, &r) }
        return Self.action(r)
    }

    func backspace() -> KeyAction {
        var r = TbkResult()
        locked { tbk_process_backspace(ptr, &r) }
        return Self.action(r)
    }

    /// Types `keys` through a fresh engine with the current settings ("Try it" box).
    func preview(_ keys: String) -> String {
        guard let c = locked({ tbk_type_text(ptr, keys) }) else { return keys }
        defer { tbk_string_free(c) }
        return String(cString: c)
    }

    static func convert(_ text: String, from: Charset, to: Charset) -> String {
        guard let c = tbk_convert(text, from.code, to.code) else { return text }
        defer { tbk_string_free(c) }
        return String(cString: c)
    }

    static var version: String { String(cString: tbk_version()) }

    private static func action(_ r: TbkResult) -> KeyAction {
        guard r.handled != 0 else { return .passThrough }
        let text = withUnsafeBytes(of: r.text) { raw in
            String(decoding: raw.prefix(Int(r.text_len)), as: UTF8.self)
        }
        return .replace(backspaces: Int(r.backspaces), text: text)
    }
}
