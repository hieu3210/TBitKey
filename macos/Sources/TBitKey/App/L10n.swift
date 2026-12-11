import Foundation
import SwiftUI

/// Bilingual strings loaded from `shared/i18n/{vi,en}.json`
/// (copied into the app's Resources by build.sh).
final class L10n: ObservableObject {
    static let shared = L10n()

    @Published private(set) var code = "vi"
    private var tables: [String: [String: String]] = [:]

    private init() {
        for lang in ["vi", "en"] { tables[lang] = Self.loadTable(lang) }
        setLanguage("system")
    }

    /// "system", "vi" or "en".
    func setLanguage(_ pref: String) {
        let resolved: String
        if pref == "system" {
            let preferred = Locale.preferredLanguages.first ?? "vi"
            resolved = preferred.hasPrefix("vi") ? "vi" : "en"
        } else {
            resolved = pref == "en" ? "en" : "vi"
        }
        if resolved != code { code = resolved } else { objectWillChange.send() }
    }

    func t(_ key: String) -> String {
        tables[code]?[key] ?? tables["en"]?[key] ?? key
    }

    func t(_ key: String, _ arg: String) -> String {
        String(format: t(key), arg)
    }

    private static func loadTable(_ lang: String) -> [String: String] {
        var candidates: [URL] = []
        if let u = Bundle.main.url(forResource: lang, withExtension: "json", subdirectory: "i18n") { candidates.append(u) }
        // Running from the source tree (swift run): ../../../shared/i18n
        let src = URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent().deletingLastPathComponent().deletingLastPathComponent()
            .deletingLastPathComponent().deletingLastPathComponent()
        candidates.append(src.appendingPathComponent("shared/i18n/\(lang).json"))
        for url in candidates {
            if let data = try? Data(contentsOf: url),
               let dict = try? JSONDecoder().decode([String: String].self, from: data) {
                return dict
            }
        }
        return [:]
    }
}
