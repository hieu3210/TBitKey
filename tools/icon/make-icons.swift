// Renders the TBitKey app icon and writes:
//   macos/Resources/AppIcon.icns   (via iconutil)
//   windows/res/TBitKey.ico        (PNG-compressed ICO entries)
// Run from the repo root:  swiftc -O tools/icon/make-icons.swift -o /tmp/mkicon && /tmp/mkicon
import AppKit
import Foundation

func render(_ px: Int, margin: CGFloat = 0.098) -> Data {
    let s = CGFloat(px)
    let cs = CGColorSpace(name: CGColorSpace.sRGB)!
    let ctx = CGContext(data: nil, width: px, height: px, bitsPerComponent: 8, bytesPerRow: 0,
                        space: cs, bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)!
    // Background: rounded square with the macOS grid margin (~10%) and a blue→violet gradient.
    let inset = s * margin
    let rect = CGRect(x: inset, y: inset, width: s - 2 * inset, height: s - 2 * inset)
    let bg = CGPath(roundedRect: rect, cornerWidth: rect.width * 0.225, cornerHeight: rect.width * 0.225, transform: nil)
    ctx.saveGState()
    ctx.addPath(bg)
    ctx.clip()
    let grad = CGGradient(colorsSpace: cs, colors: [
        CGColor(srgbRed: 0.15, green: 0.39, blue: 0.92, alpha: 1),
        CGColor(srgbRed: 0.45, green: 0.25, blue: 0.86, alpha: 1),
    ] as CFArray, locations: [0, 1])!
    ctx.drawLinearGradient(grad, start: CGPoint(x: rect.minX, y: rect.maxY),
                           end: CGPoint(x: rect.maxX, y: rect.minY), options: [])
    ctx.restoreGState()

    // Keycap.
    let k = rect.insetBy(dx: rect.width * 0.17, dy: rect.width * 0.17)
    let cap = CGPath(roundedRect: k, cornerWidth: k.width * 0.2, cornerHeight: k.width * 0.2, transform: nil)
    ctx.setShadow(offset: CGSize(width: 0, height: -s * 0.012), blur: s * 0.03,
                  color: CGColor(gray: 0, alpha: 0.28))
    ctx.addPath(cap)
    ctx.setFillColor(CGColor(gray: 1, alpha: 1))
    ctx.fillPath()
    ctx.setShadow(offset: .zero, blur: 0, color: nil)

    // Letter "T" on the keycap.
    let ns = NSGraphicsContext(cgContext: ctx, flipped: false)
    NSGraphicsContext.current = ns
    let font = NSFont.systemFont(ofSize: k.height * 0.66, weight: .heavy)
    let ink = NSColor(srgbRed: 0.16, green: 0.22, blue: 0.55, alpha: 1)
    let text = NSAttributedString(string: "T", attributes: [.font: font, .foregroundColor: ink])
    let size = text.size()
    let origin = CGPoint(x: k.midX - size.width / 2 - k.width * 0.04,
                         y: k.midY - size.height / 2 + k.height * 0.02)
    text.draw(at: origin)
    NSGraphicsContext.current = nil

    // Acute tone mark (dấu sắc) in an accent colour, top-right of the letter.
    let a = CGMutablePath()
    a.move(to: CGPoint(x: k.minX + k.width * 0.62, y: k.minY + k.height * 0.80))
    a.addLine(to: CGPoint(x: k.minX + k.width * 0.72, y: k.minY + k.height * 0.90))
    ctx.addPath(a)
    ctx.setStrokeColor(CGColor(srgbRed: 0.98, green: 0.45, blue: 0.16, alpha: 1))
    ctx.setLineWidth(k.width * 0.075)
    ctx.setLineCap(.round)
    ctx.strokePath()

    let rep = NSBitmapImageRep(cgImage: ctx.makeImage()!)
    return rep.representation(using: .png, properties: [:])!
}

let fm = FileManager.default
let root = URL(fileURLWithPath: fm.currentDirectoryPath)
let iconset = URL(fileURLWithPath: NSTemporaryDirectory()).appendingPathComponent("TBitKey.iconset")
try? fm.removeItem(at: iconset)
try fm.createDirectory(at: iconset, withIntermediateDirectories: true)
for base in [16, 32, 128, 256, 512] {
    try render(base).write(to: iconset.appendingPathComponent("icon_\(base)x\(base).png"))
    try render(base * 2).write(to: iconset.appendingPathComponent("icon_\(base)x\(base)@2x.png"))
}
let icns = root.appendingPathComponent("macos/Resources/AppIcon.icns")
let p = Process()
p.executableURL = URL(fileURLWithPath: "/usr/bin/iconutil")
p.arguments = ["-c", "icns", iconset.path, "-o", icns.path]
try p.run()
p.waitUntilExit()
precondition(p.terminationStatus == 0, "iconutil failed")

// ICO: header, directory, then PNG payloads. Windows draws the full square, so
// use a thin margin instead of the macOS grid one.
let sizes = [16, 20, 24, 32, 40, 48, 64, 256]
let pngs = sizes.map { render($0, margin: 0.02) }
var ico = Data([0, 0, 1, 0, UInt8(sizes.count), 0])
var offset = 6 + 16 * sizes.count
func le16(_ v: Int) -> [UInt8] { [UInt8(v & 0xff), UInt8(v >> 8 & 0xff)] }
func le32(_ v: Int) -> [UInt8] { le16(v & 0xffff) + le16(v >> 16) }
for (n, png) in zip(sizes, pngs) {
    ico.append(contentsOf: [UInt8(n == 256 ? 0 : n), UInt8(n == 256 ? 0 : n), 0, 0] + le16(1) + le16(32)
               + le32(png.count) + le32(offset))
    offset += png.count
}
pngs.forEach { ico.append($0) }
let icoURL = root.appendingPathComponent("windows/res/TBitKey.ico")
try fm.createDirectory(at: icoURL.deletingLastPathComponent(), withIntermediateDirectories: true)
try ico.write(to: icoURL)
try render(512).write(to: URL(fileURLWithPath: NSTemporaryDirectory()).appendingPathComponent("tbitkey-icon-preview.png"))
print("wrote \(icns.path) and \(icoURL.path)")
