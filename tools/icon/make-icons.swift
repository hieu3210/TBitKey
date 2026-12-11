// Builds every icon from tools/icon/tbit-source.png (the TBit chip artwork):
//   macos/Resources/AppIcon.icns              app icon
//   macos/Resources/StatusV.png, StatusE.png  menu bar icons (44 px = 22 pt @2x)
//   windows/res/TBitKey.ico                   app icon
//   windows/res/TrayV.ico, TrayE.ico          tray icons
//   windows/res/about.rgba                    About page artwork for Slint: 192×192
//                                             premultiplied RGBA, so no PNG decoder is needed
// The status/tray variants cover the chip's centre with a dark disc and a
// large cyan V (Vietnamese) or E (English), readable at 16–22 px.
// Run from the repo root:
//   swiftc -O tools/icon/make-icons.swift -o /tmp/mkicon && /tmp/mkicon
import AppKit
import Foundation

let fm = FileManager.default
let root = URL(fileURLWithPath: fm.currentDirectoryPath)
guard let source = NSImage(contentsOf: root.appendingPathComponent("tools/icon/tbit-source.png")),
      let sourceCG = source.cgImage(forProposedRect: nil, context: nil, hints: nil)
else { fatalError("tools/icon/tbit-source.png not found (run from the repo root)") }

func context(_ px: Int) -> CGContext {
    CGContext(data: nil, width: px, height: px, bitsPerComponent: 8, bytesPerRow: 0,
              space: CGColorSpace(name: CGColorSpace.sRGB)!,
              bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)!
}

func png(_ ctx: CGContext) -> Data {
    NSBitmapImageRep(cgImage: ctx.makeImage()!).representation(using: .png, properties: [:])!
}

/// The chip artwork scaled to `px`, with `margin` (fraction) of transparent border.
func renderApp(_ px: Int, margin: CGFloat = 0) -> Data {
    let ctx = context(px)
    ctx.interpolationQuality = .high
    let s = CGFloat(px), m = s * margin
    ctx.draw(sourceCG, in: CGRect(x: m, y: m, width: s - 2 * m, height: s - 2 * m))
    return png(ctx)
}

/// Chip + dark centre disc + letter.
func renderStatus(_ px: Int, letter: String) -> Data {
    let ctx = context(px)
    ctx.interpolationQuality = .high
    let s = CGFloat(px)
    ctx.draw(sourceCG, in: CGRect(x: 0, y: 0, width: s, height: s))

    let r = s * 0.30
    let disc = CGRect(x: s / 2 - r, y: s / 2 - r, width: 2 * r, height: 2 * r)
    ctx.saveGState()
    ctx.addEllipse(in: disc)
    ctx.clip()
    let grad = CGGradient(colorsSpace: CGColorSpace(name: CGColorSpace.sRGB)!, colors: [
        CGColor(srgbRed: 0.30, green: 0.31, blue: 0.33, alpha: 1),
        CGColor(srgbRed: 0.07, green: 0.07, blue: 0.08, alpha: 1),
    ] as CFArray, locations: [0, 1])!
    ctx.drawRadialGradient(grad, startCenter: CGPoint(x: s * 0.45, y: s * 0.56), startRadius: 0,
                           endCenter: CGPoint(x: s / 2, y: s / 2), endRadius: r, options: [])
    ctx.restoreGState()
    ctx.addEllipse(in: disc.insetBy(dx: s * 0.006, dy: s * 0.006))
    ctx.setStrokeColor(CGColor(srgbRed: 0.55, green: 0.95, blue: 1, alpha: 0.55))
    ctx.setLineWidth(max(1, s * 0.012))
    ctx.strokePath()

    NSGraphicsContext.current = NSGraphicsContext(cgContext: ctx, flipped: false)
    let font = NSFont.systemFont(ofSize: r * 1.5, weight: .black)
    let text = NSAttributedString(string: letter, attributes: [
        .font: font,
        .foregroundColor: NSColor(srgbRed: 0.35, green: 0.95, blue: 1, alpha: 1),
    ])
    let size = text.size()
    // Centre on the cap height rather than the line box.
    let y = s / 2 - font.capHeight / 2 + font.descender
    text.draw(at: CGPoint(x: s / 2 - size.width / 2, y: y))
    NSGraphicsContext.current = nil
    return png(ctx)
}

func write(_ data: Data, _ path: String) throws {
    let url = root.appendingPathComponent(path)
    try fm.createDirectory(at: url.deletingLastPathComponent(), withIntermediateDirectories: true)
    try data.write(to: url)
}

/// ICO with PNG-compressed entries.
func ico(_ sizes: [Int], _ render: (Int) -> Data) -> Data {
    let pngs = sizes.map(render)
    var out = Data([0, 0, 1, 0, UInt8(sizes.count), 0])
    var offset = 6 + 16 * sizes.count
    func le16(_ v: Int) -> [UInt8] { [UInt8(v & 0xff), UInt8(v >> 8 & 0xff)] }
    func le32(_ v: Int) -> [UInt8] { le16(v & 0xffff) + le16(v >> 16) }
    for (n, p) in zip(sizes, pngs) {
        let b = UInt8(n >= 256 ? 0 : n)
        out.append(contentsOf: [b, b, 0, 0] + le16(1) + le16(32) + le32(p.count) + le32(offset))
        offset += p.count
    }
    pngs.forEach { out.append($0) }
    return out
}

// macOS app icon. The artwork is 330 px, so the 512 px entries are upscaled.
let iconset = URL(fileURLWithPath: NSTemporaryDirectory()).appendingPathComponent("TBitKey.iconset")
try? fm.removeItem(at: iconset)
try fm.createDirectory(at: iconset, withIntermediateDirectories: true)
for base in [16, 32, 128, 256, 512] {
    try renderApp(base, margin: 0.04).write(to: iconset.appendingPathComponent("icon_\(base)x\(base).png"))
    // No 1024 px entry: upscaling the 330 px artwork adds size, not detail.
    if base < 512 {
        try renderApp(base * 2, margin: 0.04).write(to: iconset.appendingPathComponent("icon_\(base)x\(base)@2x.png"))
    }
}
let p = Process()
p.executableURL = URL(fileURLWithPath: "/usr/bin/iconutil")
p.arguments = ["-c", "icns", iconset.path, "-o", root.appendingPathComponent("macos/Resources/AppIcon.icns").path]
try p.run()
p.waitUntilExit()
precondition(p.terminationStatus == 0, "iconutil failed")

for letter in ["V", "E"] {
    try write(renderStatus(44, letter: letter), "macos/Resources/Status\(letter).png")
    try write(ico([16, 20, 24, 32, 40, 48, 64], { renderStatus($0, letter: letter) }), "windows/res/Tray\(letter).ico")
}
try write(ico([16, 20, 24, 32, 40, 48, 64, 256], { renderApp($0) }), "windows/res/TBitKey.ico")
do {
    let ctx = context(192)
    ctx.interpolationQuality = .high
    ctx.draw(sourceCG, in: CGRect(x: 0, y: 0, width: 192, height: 192))
    // CGContext rows are top-down already; copy them without row padding.
    let data = ctx.data!.assumingMemoryBound(to: UInt8.self)
    var raw = Data(capacity: 192 * 192 * 4)
    for row in 0..<192 { raw.append(data + row * ctx.bytesPerRow, count: 192 * 4) }
    try write(raw, "windows/res/about.rgba")
}
print("icons written")
