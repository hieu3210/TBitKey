import AppKit
import CryptoKit
import Foundation
import Security

/// In-app updates from GitHub releases. Release builds bake the repo's releases
/// API URL into Info.plist (`TBKUpdateFeed`); local builds have none.
///
/// Install: download the DMG, check its SHA-256 against the release's
/// SHA256SUMS.txt, copy TBitKey.app out of it, then a small shell script swaps
/// the bundle once this process has quit and opens the new one.
///
/// With automatic updates on, it checks every few hours and installs a new
/// version by itself once the user has not touched the keyboard or mouse for a
/// while, provided the app is signed with a certificate: macOS then keeps the
/// Accessibility permission across the update (ad-hoc signed builds lose it).
final class Updater: ObservableObject {
    enum Status: Equatable {
        case idle, checking, latest, failed, installing
        case available(version: String, url: URL)
        case downloading(version: String, progress: Double)
        case installFailed(url: URL)
    }

    @Published private(set) var status: Status = .idle

    static let feed: URL? = (Bundle.main.infoDictionary?["TBKUpdateFeed"] as? String)
        .flatMap { $0.isEmpty ? nil : URL(string: $0) }
    /// Full version including any pre-release suffix (1.0.0-rc.1).
    static var currentVersion: String {
        let info = Bundle.main.infoDictionary
        return info?["TBKVersion"] as? String ?? info?["CFBundleShortVersionString"] as? String ?? Engine.version
    }

    /// The release list; older builds baked in `.../releases/latest`, which hides pre-releases.
    static var listURL: URL? {
        guard var s = feed?.absoluteString else { return nil }
        while s.hasSuffix("/") { s.removeLast() }
        if s.hasSuffix("/latest") { s.removeLast("/latest".count) }
        return URL(string: s + "?per_page=20")
    }

    var isBusy: Bool {
        switch status {
        case .checking, .downloading, .installing: return true
        default: return false
        }
    }

    private var timer: Timer?
    private var lastCheck: Date?
    private var release: Release?
    private var progressObservation: NSKeyValueObservation?

    static let checkInterval: TimeInterval = 6 * 3600
    /// No keyboard or mouse input for this long before installing by itself.
    static let idleBeforeInstall: TimeInterval = 120

    /// Checks shortly after launch and then every few hours while `enabled()`
    /// is true; installs what it finds once the user is idle.
    func schedule(enabled: @escaping () -> Bool) {
        guard Self.feed != nil else { return }
        timer?.invalidate()
        timer = Timer.scheduledTimer(withTimeInterval: 60, repeats: true) { [weak self] _ in
            guard let self, enabled() else { return }
            if self.lastCheck.map({ Date().timeIntervalSince($0) > Self.checkInterval }) ?? true {
                self.check()
            } else {
                self.installIfIdle()
            }
        }
        DispatchQueue.main.asyncAfter(deadline: .now() + 10) { [weak self] in
            if enabled() { self?.check() }
        }
        cleanupLeftovers()
    }

    /// Signed with a certificate (not ad-hoc)? Only then does macOS keep the
    /// Accessibility permission when the app is replaced by a newer build.
    static let hasStableSignature: Bool = {
        var code: SecCode?
        var staticCode: SecStaticCode?
        var info: CFDictionary?
        guard SecCodeCopySelf([], &code) == errSecSuccess, let code,
              SecCodeCopyStaticCode(code, [], &staticCode) == errSecSuccess, let staticCode,
              SecCodeCopySigningInformation(staticCode, SecCSFlags(rawValue: kSecCSSigningInformation), &info) == errSecSuccess,
              let dict = info as? [String: Any],
              let certs = dict[kSecCodeInfoCertificates as String] as? [Any]
        else { return false }
        return !certs.isEmpty
    }()

    /// Seconds since the last keyboard or mouse event.
    private static var idleTime: TimeInterval {
        guard let any = CGEventType(rawValue: ~0) else { return 0 }
        return CGEventSource.secondsSinceLastEventType(.combinedSessionState, eventType: any)
    }

    /// Automatic install: an update is waiting, it can be installed in place
    /// without losing the permission, and nobody is typing.
    private func installIfIdle() {
        guard case .available = status, Self.hasStableSignature, Self.canReplaceInPlace,
              Self.idleTime >= Self.idleBeforeInstall
        else { return }
        install()
    }

    // MARK: Check

    func check() {
        guard let url = Self.listURL, !isBusy else { return }
        status = .checking
        lastCheck = Date()
        URLSession.shared.dataTask(with: Self.request(url)) { [weak self] data, response, _ in
            let ok = (response as? HTTPURLResponse)?.statusCode == 200
            let releases = ok ? data.map(Self.parseReleases) : nil
            DispatchQueue.main.async {
                guard let self else { return }
                guard let releases else { self.status = .failed; return }
                if let r = Self.pick(releases, current: Self.currentVersion), let page = URL(string: r.html_url) {
                    self.release = r
                    self.status = .available(version: r.version, url: page)
                } else {
                    self.status = .latest
                }
            }
        }.resume()
    }

    struct Asset: Decodable {
        let name: String
        let browser_download_url: String
        let size: Int?
    }

    struct Release: Decodable {
        let tag_name: String
        let html_url: String
        let prerelease: Bool?
        let draft: Bool?
        let assets: [Asset]?

        var version: String { tag_name.hasPrefix("v") ? String(tag_name.dropFirst()) : tag_name }
        func asset(_ suffix: String) -> Asset? {
            assets?.first { $0.name.hasSuffix(suffix) && $0.browser_download_url.hasPrefix("https://") }
        }
    }

    /// A list of releases, or a single one (the old `/latest` feed).
    static func parseReleases(_ data: Data) -> [Release] {
        let d = JSONDecoder()
        let all = (try? d.decode([Release].self, from: data)) ?? (try? d.decode(Release.self, from: data)).map { [$0] } ?? []
        return all.filter { $0.draft != true && $0.html_url.hasPrefix("https://") }
    }

    /// Newest release newer than `current`; pre-releases only for users already on one.
    static func pick(_ releases: [Release], current: String) -> Release? {
        let wantsPre = current.contains("-")
        return releases
            .filter { (wantsPre || $0.prerelease != true) && isNewer($0.version, than: current) }
            .reduce(nil as Release?) { best, r in
                guard let b = best else { return r }
                return isNewer(r.version, than: b.version) ? r : b
            }
    }

    /// Numeric dotted comparison; a pre-release (1.0.0-rc.1) sorts before the release
    /// and pre-releases compare part by part (rc.2 > rc.1, rc.10 > rc.9).
    static func isNewer(_ a: String, than b: String) -> Bool {
        func parts(_ v: String) -> ([Int], [Substring]?) {
            let main = v.split(separator: "-", maxSplits: 1)
            let nums = main[0].split(separator: ".").map { Int($0) ?? 0 }
            let pre = main.count > 1 ? main[1].split(separator: ".") : nil
            return (nums + Array(repeating: 0, count: max(0, 3 - nums.count)), pre)
        }
        let (x, xPre) = parts(a), (y, yPre) = parts(b)
        for (p, q) in zip(x, y) where p != q { return p > q }
        switch (xPre, yPre) {
        case (nil, .some): return true
        case let (.some(p), .some(q)):
            for (s, t) in zip(p, q) where s != t {
                if let m = Int(s), let n = Int(t) { return m > n }
                return s > t
            }
            return p.count > q.count
        default: return false
        }
    }

    private static func request(_ url: URL) -> URLRequest {
        var req = URLRequest(url: url, timeoutInterval: 30)
        req.setValue("application/vnd.github+json", forHTTPHeaderField: "Accept")
        req.setValue("TBitKey/\(currentVersion)", forHTTPHeaderField: "User-Agent")
        return req
    }

    // MARK: Install

    private static var workDir: URL {
        FileManager.default.temporaryDirectory.appendingPathComponent("TBitKey-update", isDirectory: true)
    }

    private func cleanupLeftovers() {
        let old = Bundle.main.bundleURL.path + ".old"
        if FileManager.default.fileExists(atPath: old) { try? FileManager.default.removeItem(atPath: old) }
    }

    /// Can the running bundle be replaced in place?
    private static var canReplaceInPlace: Bool {
        let app = Bundle.main.bundleURL
        let fm = FileManager.default
        return app.pathExtension == "app"
            && !app.path.contains("/AppTranslocation/")
            && !app.path.hasPrefix("/Volumes/")
            && fm.isWritableFile(atPath: app.deletingLastPathComponent().path)
            && fm.isWritableFile(atPath: app.path)
    }

    func install() {
        guard case let .available(version, page) = status, let r = release,
              let dmg = r.asset("-macOS.dmg"), let dmgURL = URL(string: dmg.browser_download_url),
              let sums = r.asset("SHA256SUMS.txt"), let sumsURL = URL(string: sums.browser_download_url)
        else { return }
        status = .downloading(version: version, progress: 0)
        let fail = { [weak self] in
            DispatchQueue.main.async {
                self?.progressObservation = nil
                self?.status = .installFailed(url: page)
            }
        }
        URLSession.shared.dataTask(with: Self.request(sumsURL)) { [weak self] data, response, _ in
            guard (response as? HTTPURLResponse)?.statusCode == 200, let data,
                  let expected = Self.checksum(in: String(decoding: data, as: UTF8.self), for: dmg.name)
            else { return fail() }
            self?.download(dmgURL, name: dmg.name, expected: expected, version: version, page: page, fail: fail)
        }.resume()
    }

    private func download(_ url: URL, name: String, expected: String, version: String, page: URL, fail: @escaping () -> Void) {
        let task = URLSession.shared.downloadTask(with: Self.request(url)) { [weak self] tmp, response, _ in
            guard let self, let tmp, (response as? HTTPURLResponse)?.statusCode == 200 else { return fail() }
            let fm = FileManager.default
            let dir = Self.workDir
            try? fm.removeItem(at: dir)
            let file = dir.appendingPathComponent(name)
            do {
                try fm.createDirectory(at: dir, withIntermediateDirectories: true)
                try fm.moveItem(at: tmp, to: file)
            } catch { return fail() }
            guard let data = try? Data(contentsOf: file, options: .mappedIfSafe),
                  Self.sha256(data) == expected
            else { return fail() }
            DispatchQueue.main.async {
                self.progressObservation = nil
                self.status = .installing
            }
            if Self.canReplaceInPlace, let app = Self.extractApp(from: file, into: dir), self.launchSwap(newApp: app, dir: dir) {
                DispatchQueue.main.async { NSApp.terminate(nil) }
            } else {
                // Not replaceable here (read-only folder, translocated…): let the user drag it.
                DispatchQueue.main.async {
                    NSWorkspace.shared.open(file)
                    self.status = .available(version: version, url: page)
                }
            }
        }
        progressObservation = task.progress.observe(\.fractionCompleted) { [weak self] p, _ in
            DispatchQueue.main.async {
                guard let self, case .downloading = self.status else { return }
                self.status = .downloading(version: version, progress: p.fractionCompleted)
            }
        }
        task.resume()
    }

    static func checksum(in sums: String, for name: String) -> String? {
        for line in sums.split(whereSeparator: \.isNewline) {
            let f = line.split(whereSeparator: \.isWhitespace)
            guard f.count >= 2 else { continue }
            let file = f[1].hasPrefix("*") ? f[1].dropFirst() : f[1]
            if file == name, f[0].count == 64, f[0].allSatisfy(\.isHexDigit) { return f[0].lowercased() }
        }
        return nil
    }

    static func sha256(_ data: Data) -> String {
        SHA256.hash(data: data).map { String(format: "%02x", $0) }.joined()
    }

    @discardableResult
    private static func run(_ tool: String, _ args: [String]) -> Bool {
        let p = Process()
        p.executableURL = URL(fileURLWithPath: tool)
        p.arguments = args
        p.standardOutput = FileHandle.nullDevice
        p.standardError = FileHandle.nullDevice
        do { try p.run() } catch { return false }
        p.waitUntilExit()
        return p.terminationStatus == 0
    }

    /// Mounts the DMG, copies TBitKey.app out (same bundle id only), unmounts.
    private static func extractApp(from dmg: URL, into dir: URL) -> URL? {
        let mount = dir.appendingPathComponent("mnt")
        try? FileManager.default.createDirectory(at: mount, withIntermediateDirectories: true)
        guard run("/usr/bin/hdiutil", ["attach", "-nobrowse", "-readonly", "-noautoopen", "-mountpoint", mount.path, dmg.path])
        else { return nil }
        defer { run("/usr/bin/hdiutil", ["detach", "-force", mount.path]) }
        let src = mount.appendingPathComponent("TBitKey.app")
        let dst = dir.appendingPathComponent("TBitKey.app")
        guard Bundle(url: src)?.bundleIdentifier == Bundle.main.bundleIdentifier,
              run("/usr/bin/ditto", [src.path, dst.path])
        else { return nil }
        return dst
    }

    /// Starts a detached script that waits for this process to quit, swaps the
    /// bundle (rolling back on failure) and opens the new app.
    private func launchSwap(newApp: URL, dir: URL) -> Bool {
        let script = """
        PID="$1"; NEW="$2"; DEST="$3"; TMP="$4"
        i=0
        while kill -0 "$PID" 2>/dev/null && [ $i -lt 300 ]; do sleep 0.1; i=$((i+1)); done
        rm -rf "$DEST.old"
        if mv "$DEST" "$DEST.old"; then
          if ditto "$NEW" "$DEST"; then rm -rf "$DEST.old"; else rm -rf "$DEST"; mv "$DEST.old" "$DEST"; fi
        fi
        xattr -dr com.apple.quarantine "$DEST" 2>/dev/null
        open "$DEST"
        rm -rf "$TMP"
        """
        let file = dir.appendingPathComponent("install.sh")
        guard (try? script.write(to: file, atomically: true, encoding: .utf8)) != nil else { return false }
        let p = Process()
        p.executableURL = URL(fileURLWithPath: "/bin/sh")
        p.arguments = [file.path, String(ProcessInfo.processInfo.processIdentifier), newApp.path, Bundle.main.bundleURL.path, dir.path]
        p.standardOutput = FileHandle.nullDevice
        p.standardError = FileHandle.nullDevice
        do { try p.run() } catch { return false }
        return true
    }
}
