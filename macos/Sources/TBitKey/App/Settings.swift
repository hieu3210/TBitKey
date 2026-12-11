import Foundation
import ServiceManagement
import SwiftUI

struct Macro: Codable, Hashable, Identifiable {
    var id = UUID()
    var key: String
    var value: String
    enum CodingKeys: String, CodingKey { case key, value }
}

enum Hotkey: String, CaseIterable, Codable, Identifiable {
    case ctrlShift = "ctrl+shift", altShift = "alt+shift", ctrlSpace = "ctrl+space", altZ = "alt+z"
    var id: String { rawValue }
    var symbol: String {
        switch self {
        case .ctrlShift: return "⌃⇧"
        case .altShift: return "⌥⇧"
        case .ctrlSpace: return "⌃Space"
        case .altZ: return "⌥Z"
        }
    }
}

/// User settings, saved as JSON with the same schema as Windows
/// (`shared/config-schema.json`); macros go to `macros.txt`.
final class Settings: ObservableObject {
    struct Stored: Codable {
        var version = 1
        var enabled = true
        var inputMethod: InputMethod = .telex
        var charset: Charset = .unicode
        var modernTone = false
        var spellCheck = true
        var telexBrackets = false
        var browserFix = true
        var macroEnabled = true
        var language = "system"
        var hotkey: Hotkey = .ctrlShift
        var launchAtLogin = false
        var checkUpdates = true
        var rememberPerApp = true
        var excludedApps: [String] = []
        var appStates: [String: Bool] = [:]

        init() {}

        /// Missing keys keep their defaults, so older or hand-edited files still load.
        init(from decoder: Decoder) throws {
            let c = try decoder.container(keyedBy: CodingKeys.self)
            func v<T: Decodable>(_ k: CodingKeys, _ d: T) -> T { (try? c.decodeIfPresent(T.self, forKey: k)) ?? d }
            let d = Stored()
            version = v(.version, d.version)
            enabled = v(.enabled, d.enabled)
            inputMethod = v(.inputMethod, d.inputMethod)
            charset = v(.charset, d.charset)
            modernTone = v(.modernTone, d.modernTone)
            spellCheck = v(.spellCheck, d.spellCheck)
            telexBrackets = v(.telexBrackets, d.telexBrackets)
            browserFix = v(.browserFix, d.browserFix)
            macroEnabled = v(.macroEnabled, d.macroEnabled)
            language = v(.language, d.language)
            hotkey = v(.hotkey, d.hotkey)
            launchAtLogin = v(.launchAtLogin, d.launchAtLogin)
            checkUpdates = v(.checkUpdates, d.checkUpdates)
            rememberPerApp = v(.rememberPerApp, d.rememberPerApp)
            excludedApps = v(.excludedApps, d.excludedApps)
            appStates = v(.appStates, d.appStates)
        }
    }

    @Published var enabled = true { didSet { changed() } }
    @Published var inputMethod: InputMethod = .telex { didSet { changed() } }
    @Published var charset: Charset = .unicode { didSet { changed() } }
    @Published var modernTone = false { didSet { changed() } }
    @Published var spellCheck = true { didSet { changed() } }
    @Published var telexBrackets = false { didSet { changed() } }
    @Published var browserFix = true { didSet { changed() } }
    @Published var macroEnabled = true { didSet { changed() } }
    @Published var language = "system" { didSet { changed() } }
    @Published var hotkey: Hotkey = .ctrlShift { didSet { changed() } }
    @Published var rememberPerApp = true { didSet { changed() } }
    @Published var checkUpdates = true { didSet { changed() } }
    @Published var excludedApps: [String] = [] { didSet { changed() } }
    @Published var macros: [Macro] = [] { didSet { if !loading { saveMacros(); onChange?() } } }
    @Published var launchAtLogin = false {
        didSet {
            guard !loading else { return }
            do {
                if launchAtLogin { try SMAppService.mainApp.register() } else { try SMAppService.mainApp.unregister() }
            } catch {
                NSLog("TBitKey: login item: \(error.localizedDescription)")
            }
            changed()
        }
    }
    var appStates: [String: Bool] = [:]

    /// Called after any change (the app re-applies settings to the engine).
    var onChange: (() -> Void)?
    private var loading = false

    static let directory: URL = {
        let base = FileManager.default.urls(for: .applicationSupportDirectory, in: .userDomainMask)[0]
        let dir = base.appendingPathComponent("TBitKey", isDirectory: true)
        try? FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        return dir
    }()
    private var configURL: URL { Self.directory.appendingPathComponent("config.json") }
    private var macrosURL: URL { Self.directory.appendingPathComponent("macros.txt") }

    init() { load() }

    func load() {
        loading = true
        defer { loading = false }
        let s = (try? Data(contentsOf: configURL)).flatMap { try? JSONDecoder().decode(Stored.self, from: $0) } ?? Stored()
        enabled = s.enabled
        inputMethod = s.inputMethod
        charset = s.charset
        modernTone = s.modernTone
        spellCheck = s.spellCheck
        telexBrackets = s.telexBrackets
        browserFix = s.browserFix
        macroEnabled = s.macroEnabled
        language = s.language
        hotkey = s.hotkey
        launchAtLogin = s.launchAtLogin
        checkUpdates = s.checkUpdates
        rememberPerApp = s.rememberPerApp
        excludedApps = s.excludedApps
        appStates = s.appStates
        macros = Self.parseMacros((try? String(contentsOf: macrosURL, encoding: .utf8)) ?? Self.defaultMacros)
    }

    func save() {
        var s = Stored()
        s.enabled = enabled
        s.inputMethod = inputMethod
        s.charset = charset
        s.modernTone = modernTone
        s.spellCheck = spellCheck
        s.telexBrackets = telexBrackets
        s.browserFix = browserFix
        s.macroEnabled = macroEnabled
        s.language = language
        s.hotkey = hotkey
        s.launchAtLogin = launchAtLogin
        s.checkUpdates = checkUpdates
        s.rememberPerApp = rememberPerApp
        s.excludedApps = excludedApps
        s.appStates = appStates
        let enc = JSONEncoder()
        enc.outputFormatting = [.prettyPrinted, .sortedKeys]
        if let data = try? enc.encode(s) { try? data.write(to: configURL, options: .atomic) }
    }

    private func changed() {
        guard !loading else { return }
        save()
        onChange?()
    }

    // MARK: Macros (key<TAB>value lines, compatible with the core's loader)

    static let defaultMacros = "vn\tViệt Nam\nhn\tHà Nội\nhcm\tThành phố Hồ Chí Minh\nko\tkhông\n"

    static func parseMacros(_ text: String) -> [Macro] {
        text.split(whereSeparator: \.isNewline).compactMap { line in
            let l = String(line)
            if l.hasPrefix(";") || l.hasPrefix("#") { return nil }
            guard let sep = l.firstIndex(of: "\t") ?? l.firstIndex(of: ":") else { return nil }
            let k = l[..<sep].trimmingCharacters(in: .whitespaces)
            let v = l[l.index(after: sep)...].trimmingCharacters(in: .whitespaces)
            return k.isEmpty || v.isEmpty ? nil : Macro(key: k, value: v)
        }
    }

    static func macrosText(_ macros: [Macro]) -> String {
        macros.filter { !$0.key.isEmpty && !$0.value.isEmpty }
            .map { "\($0.key)\t\($0.value)" }.joined(separator: "\n") + "\n"
    }

    private func saveMacros() {
        try? Self.macrosText(macros).write(to: macrosURL, atomically: true, encoding: .utf8)
    }
}
