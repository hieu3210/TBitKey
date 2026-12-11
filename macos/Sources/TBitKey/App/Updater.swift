import AppKit
import Foundation

/// Looks for a newer release. The feed is a GitHub "latest release" API URL baked
/// into Info.plist (`TBKUpdateFeed`) by release builds; local builds have none.
final class Updater: ObservableObject {
    enum Status: Equatable {
        case idle, checking, latest, failed
        case available(version: String, url: URL)
    }

    @Published private(set) var status: Status = .idle

    static let feed: URL? = (Bundle.main.infoDictionary?["TBKUpdateFeed"] as? String)
        .flatMap { $0.isEmpty ? nil : URL(string: $0) }
    /// Full version including any pre-release suffix (1.0.0-rc.1).
    static var currentVersion: String {
        let info = Bundle.main.infoDictionary
        return info?["TBKVersion"] as? String ?? info?["CFBundleShortVersionString"] as? String ?? Engine.version
    }

    private var timer: Timer?
    private var lastCheck: Date?

    /// Checks shortly after launch and then once a day while `enabled()` is true.
    func schedule(enabled: @escaping () -> Bool) {
        guard Self.feed != nil else { return }
        timer?.invalidate()
        timer = Timer.scheduledTimer(withTimeInterval: 3600, repeats: true) { [weak self] _ in
            guard let self, enabled() else { return }
            if let last = self.lastCheck, Date().timeIntervalSince(last) < 86_000 { return }
            self.check()
        }
        DispatchQueue.main.asyncAfter(deadline: .now() + 10) { [weak self] in
            if enabled() { self?.check() }
        }
    }

    func check() {
        guard let feed = Self.feed, status != .checking else { return }
        status = .checking
        lastCheck = Date()
        var req = URLRequest(url: feed, timeoutInterval: 20)
        req.setValue("application/vnd.github+json", forHTTPHeaderField: "Accept")
        req.setValue("TBitKey/\(Self.currentVersion)", forHTTPHeaderField: "User-Agent")
        URLSession.shared.dataTask(with: req) { [weak self] data, response, _ in
            let ok = (response as? HTTPURLResponse)?.statusCode == 200
            let release = ok ? data.flatMap { try? JSONDecoder().decode(Release.self, from: $0) } : nil
            DispatchQueue.main.async {
                guard let self else { return }
                guard let r = release, let url = URL(string: r.html_url) else {
                    self.status = .failed
                    return
                }
                let version = r.tag_name.hasPrefix("v") ? String(r.tag_name.dropFirst()) : r.tag_name
                self.status = Self.isNewer(version, than: Self.currentVersion)
                    ? .available(version: version, url: url) : .latest
            }
        }.resume()
    }

    private struct Release: Decodable {
        let tag_name: String
        let html_url: String
    }

    /// Numeric dotted comparison; a pre-release suffix (1.0.0-beta) sorts before the release.
    static func isNewer(_ a: String, than b: String) -> Bool {
        func parts(_ v: String) -> ([Int], Bool) {
            let main = v.split(separator: "-", maxSplits: 1)
            let nums = main[0].split(separator: ".").map { Int($0) ?? 0 }
            return (nums + Array(repeating: 0, count: max(0, 3 - nums.count)), main.count > 1)
        }
        let (x, xPre) = parts(a), (y, yPre) = parts(b)
        for (p, q) in zip(x, y) where p != q { return p > q }
        return yPre && !xPre
    }
}
