// Draws every TBitKey icon as vector art (the TBit chip), so each size is
// rendered sharp instead of scaled from a bitmap:
//   macos/Resources/AppIcon.icns                   app icon, 16–1024 px
//   macos/Resources/StatusV(@2x).png, StatusE(@2x) menu bar icons, 18 pt (18 / 36 px)
//   windows/res/TBitKey.ico                        app icon, 16–256 px
//   windows/res/TrayV.ico, TrayE.ico               tray icons, 16–64 px
//   docs/images/icon.png                          README header, 256 px
//   windows/res/about.rgba                         About page artwork for Slint: 192×192
//                                                  premultiplied RGBA (no PNG decoder needed)
//   windows/res/window-icon.rgba                   settings window icon (title bar, taskbar):
//                                                  48×48 straight RGBA, the small "T" chip
// App icon: the diamond chip on a green board with gold/silver pins, dark die,
// cyan "TBit" and a red LED (tools/icon/tbit-source.png is the reference art).
// Status/tray icons: an upright chip that fills the whole square with a large
// cyan V (Vietnamese) or E (English); pins are left out below 24 px.
// Run from the repo root:
//   swiftc -O tools/icon/make-icons.swift -o /tmp/mkicon && /tmp/mkicon
import AppKit
import Foundation

let fm = FileManager.default
let root = URL(fileURLWithPath: fm.currentDirectoryPath)
let srgb = CGColorSpace(name: CGColorSpace.sRGB)!

func rgb(_ hex: UInt32, _ a: CGFloat = 1) -> CGColor {
    CGColor(srgbRed: CGFloat(hex >> 16 & 0xff) / 255, green: CGFloat(hex >> 8 & 0xff) / 255,
            blue: CGFloat(hex & 0xff) / 255, alpha: a)
}

let cyan = rgb(0x5DF2FF)

func context(_ px: Int) -> CGContext {
    let ctx = CGContext(data: nil, width: px, height: px, bitsPerComponent: 8, bytesPerRow: 0,
                        space: srgb, bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)!
    ctx.setShouldAntialias(true)
    ctx.interpolationQuality = .high
    return ctx
}

func png(_ ctx: CGContext) -> Data {
    NSBitmapImageRep(cgImage: ctx.makeImage()!).representation(using: .png, properties: [:])!
}

func linear(_ ctx: CGContext, _ colors: [CGColor], from a: CGPoint, to b: CGPoint) {
    let g = CGGradient(colorsSpace: srgb, colors: colors as CFArray, locations: nil)!
    ctx.drawLinearGradient(g, start: a, end: b, options: [.drawsBeforeStartLocation, .drawsAfterEndLocation])
}

/// Text centred on `center` (cap height, not line box), with an optional glow.
func drawText(_ ctx: CGContext, _ string: String, size: CGFloat, center: CGPoint,
              weight: NSFont.Weight, glow: CGFloat) {
    NSGraphicsContext.saveGraphicsState()
    NSGraphicsContext.current = NSGraphicsContext(cgContext: ctx, flipped: false)
    let font = NSFont.systemFont(ofSize: size, weight: weight)
    let text = NSAttributedString(string: string, attributes: [.font: font, .foregroundColor: NSColor(cgColor: cyan)!])
    let w = text.size().width
    if glow > 0 { ctx.setShadow(offset: .zero, blur: glow, color: rgb(0x00D8FF, 0.9)) }
    text.draw(at: CGPoint(x: center.x - w / 2, y: center.y - font.capHeight / 2 + font.descender))
    NSGraphicsContext.restoreGraphicsState()
}

/// Pins (alternating gold/silver) along the four sides between `inner` and `outer` half-sizes.
func drawPins(_ ctx: CGContext, center c: CGPoint, inner: CGFloat, outer: CGFloat,
              count: Int, span: CGFloat, width: CGFloat) {
    let gold = [rgb(0xFFE27A), rgb(0xC9961E)]
    let silver = [rgb(0xF4F6F8), rgb(0x9AA3AD)]
    for side in 0..<4 {
        ctx.saveGState()
        ctx.translateBy(x: c.x, y: c.y)
        ctx.rotate(by: CGFloat(side) * .pi / 2)
        for i in 0..<count {
            let t = count == 1 ? 0 : (CGFloat(i) / CGFloat(count - 1) - 0.5) * 2 * span
            let r = CGRect(x: t - width / 2, y: inner, width: width, height: outer - inner)
            ctx.saveGState()
            ctx.addPath(CGPath(roundedRect: r, cornerWidth: width * 0.3, cornerHeight: width * 0.3, transform: nil))
            ctx.clip()
            linear(ctx, i % 2 == 0 ? gold : silver, from: CGPoint(x: r.minX, y: 0), to: CGPoint(x: r.maxX, y: 0))
            ctx.restoreGState()
        }
        ctx.restoreGState()
    }
}

/// The dark die: rounded square, glossy gradient, thin light rim.
func drawDie(_ ctx: CGContext, _ rect: CGRect, radius: CGFloat, rim: CGFloat) {
    let path = CGPath(roundedRect: rect, cornerWidth: radius, cornerHeight: radius, transform: nil)
    ctx.saveGState()
    ctx.setShadow(offset: CGSize(width: 0, height: -rect.width * 0.02), blur: rect.width * 0.06, color: rgb(0, 0.6))
    ctx.addPath(path)
    ctx.setFillColor(rgb(0x1A1B1E))
    ctx.fillPath()
    ctx.restoreGState()

    ctx.saveGState()
    ctx.addPath(path)
    ctx.clip()
    linear(ctx, [rgb(0x6A6E74), rgb(0x2C2E32), rgb(0x141517)],
           from: CGPoint(x: rect.minX, y: rect.maxY), to: CGPoint(x: rect.maxX, y: rect.minY))
    // Soft highlight in the upper left.
    let hl = CGGradient(colorsSpace: srgb, colors: [rgb(0xFFFFFF, 0.28), rgb(0xFFFFFF, 0)] as CFArray, locations: nil)!
    let hc = CGPoint(x: rect.minX + rect.width * 0.32, y: rect.maxY - rect.height * 0.28)
    ctx.drawRadialGradient(hl, startCenter: hc, startRadius: 0, endCenter: hc, endRadius: rect.width * 0.7, options: [])
    ctx.restoreGState()

    if rim > 0 {
        ctx.addPath(CGPath(roundedRect: rect.insetBy(dx: rim / 2, dy: rim / 2), cornerWidth: radius, cornerHeight: radius, transform: nil))
        ctx.setStrokeColor(rgb(0xB8C4CC, 0.55))
        ctx.setLineWidth(rim)
        ctx.strokePath()
    }
}

/// App icon: the diamond chip.
func renderApp(_ px: Int) -> CGContext {
    let ctx = context(px)
    let s = CGFloat(px)
    let c = CGPoint(x: s / 2, y: s / 2)

    // Board: a square turned 45°, its corners near the canvas edges.
    let half = s * 0.335
    ctx.saveGState()
    ctx.translateBy(x: c.x, y: c.y)
    ctx.rotate(by: .pi / 4)
    let board = CGRect(x: -half, y: -half, width: 2 * half, height: 2 * half)
    let boardPath = CGPath(roundedRect: board, cornerWidth: s * 0.035, cornerHeight: s * 0.035, transform: nil)
    ctx.saveGState()
    ctx.setShadow(offset: CGSize(width: 0, height: -s * 0.012), blur: s * 0.03, color: rgb(0, 0.45))
    ctx.addPath(boardPath)
    ctx.setFillColor(rgb(0x0E4F16))
    ctx.fillPath()
    ctx.restoreGState()
    ctx.saveGState()
    ctx.addPath(boardPath)
    ctx.clip()
    linear(ctx, [rgb(0x3DBA4A), rgb(0x1E8A2C), rgb(0x0F5A19)], from: CGPoint(x: -half, y: half), to: CGPoint(x: half, y: -half))
    ctx.restoreGState()
    ctx.addPath(CGPath(roundedRect: board.insetBy(dx: s * 0.006, dy: s * 0.006), cornerWidth: s * 0.03, cornerHeight: s * 0.03, transform: nil))
    ctx.setStrokeColor(rgb(0xB9F5A0, 0.35))
    ctx.setLineWidth(max(1, s * 0.008))
    ctx.strokePath()

    // Pins, then the die over their inner ends.
    let die = half * 0.66
    if px >= 32 {
        drawPins(ctx, center: .zero, inner: die * 0.9, outer: half * 0.93, count: px >= 64 ? 8 : 5,
                 span: die * 0.78, width: max(1, s * (px >= 64 ? 0.016 : 0.03)))
    }
    drawDie(ctx, CGRect(x: -die, y: -die, width: 2 * die, height: 2 * die), radius: s * 0.03, rim: max(0.5, s * 0.006))
    ctx.restoreGState()

    // Red LED on the top corner of the board.
    if px >= 32 {
        let led = CGPoint(x: c.x, y: c.y + half * 1.414 * 0.84)
        let r = s * 0.02
        ctx.saveGState()
        ctx.setShadow(offset: .zero, blur: s * 0.03, color: rgb(0xFF3B1F, 0.9))
        ctx.addEllipse(in: CGRect(x: led.x - r, y: led.y - r, width: 2 * r, height: 2 * r))
        ctx.setFillColor(rgb(0xFF4A24))
        ctx.fillPath()
        ctx.restoreGState()
        ctx.addEllipse(in: CGRect(x: led.x - r * 0.45, y: led.y, width: r * 0.6, height: r * 0.6))
        ctx.setFillColor(rgb(0xFFE0D0, 0.9))
        ctx.fillPath()
    }

    // "TBit" upright across the die; below 64 px a single large "T" stays legible.
    if px >= 64 {
        drawText(ctx, "TBit", size: s * 0.19, center: c, weight: .heavy, glow: s * 0.02)
    } else {
        drawText(ctx, "T", size: s * 0.5, center: c, weight: .black, glow: 0)
    }
    return ctx
}

/// Menu bar / tray icon: an upright chip filling the square, with a large letter.
func renderStatus(_ px: Int, letter: String) -> CGContext {
    let ctx = context(px)
    let s = CGFloat(px)
    let c = CGPoint(x: s / 2, y: s / 2)
    let pins = px >= 24
    // Whole-pixel insets keep the die's edges crisp.
    let inset = pins ? (s * 0.12).rounded() : (px >= 20 ? 1 : 0.5)
    let die = CGRect(x: inset, y: inset, width: s - 2 * inset, height: s - 2 * inset)
    if pins {
        drawPins(ctx, center: c, inner: s / 2 - inset - 1, outer: s / 2, count: 3,
                 span: die.width * 0.3, width: max(1, (s * 0.07).rounded()))
    }
    drawDie(ctx, die, radius: s * 0.16, rim: px >= 32 ? s * 0.03 : 0)
    // Cyan rim so the chip reads on dark and light menu bars alike.
    ctx.addPath(CGPath(roundedRect: die.insetBy(dx: 0.5, dy: 0.5), cornerWidth: s * 0.16, cornerHeight: s * 0.16, transform: nil))
    ctx.setStrokeColor(rgb(0x5DF2FF, 0.55))
    ctx.setLineWidth(1)
    ctx.strokePath()
    drawText(ctx, letter, size: die.height * 0.86, center: c, weight: .black, glow: px >= 32 ? s * 0.03 : 0)
    return ctx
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

// macOS app icon, every size drawn directly.
let iconset = URL(fileURLWithPath: NSTemporaryDirectory()).appendingPathComponent("TBitKey.iconset")
try? fm.removeItem(at: iconset)
try fm.createDirectory(at: iconset, withIntermediateDirectories: true)
for base in [16, 32, 128, 256, 512] {
    try png(renderApp(base)).write(to: iconset.appendingPathComponent("icon_\(base)x\(base).png"))
    try png(renderApp(base * 2)).write(to: iconset.appendingPathComponent("icon_\(base)x\(base)@2x.png"))
}
let p = Process()
p.executableURL = URL(fileURLWithPath: "/usr/bin/iconutil")
p.arguments = ["-c", "icns", iconset.path, "-o", root.appendingPathComponent("macos/Resources/AppIcon.icns").path]
try p.run()
p.waitUntilExit()
precondition(p.terminationStatus == 0, "iconutil failed")

for letter in ["V", "E"] {
    try write(png(renderStatus(18, letter: letter)), "macos/Resources/Status\(letter).png")
    try write(png(renderStatus(36, letter: letter)), "macos/Resources/Status\(letter)@2x.png")
    try write(ico([16, 20, 24, 32, 40, 48, 64], { png(renderStatus($0, letter: letter)) }), "windows/res/Tray\(letter).ico")
}
try write(ico([16, 20, 24, 32, 40, 48, 64, 256], { png(renderApp($0)) }), "windows/res/TBitKey.ico")
do {
    let ctx = renderApp(192)
    // CGContext rows are top-down already; copy them without row padding.
    let data = ctx.data!.assumingMemoryBound(to: UInt8.self)
    var raw = Data(capacity: 192 * 192 * 4)
    for row in 0..<192 { raw.append(data + row * ctx.bytesPerRow, count: 192 * 4) }
    try write(raw, "windows/res/about.rgba")
}
do {
    // Window icons take straight (not premultiplied) alpha.
    let n = 48
    let ctx = renderApp(n)
    let data = ctx.data!.assumingMemoryBound(to: UInt8.self)
    var raw = Data(capacity: n * n * 4)
    for row in 0..<n {
        for col in 0..<n {
            let p = data + row * ctx.bytesPerRow + col * 4
            let a = Int(p[3])
            for c in 0..<3 { raw.append(a == 0 ? 0 : UInt8(min(255, (Int(p[c]) * 255 + a / 2) / a))) }
            raw.append(p[3])
        }
    }
    try write(raw, "windows/res/window-icon.rgba")
}
try write(png(renderApp(256)), "docs/images/icon.png") // README header
// Previews for review (not shipped).
let preview = URL(fileURLWithPath: CommandLine.arguments.count > 1 ? CommandLine.arguments[1] : NSTemporaryDirectory())
try png(renderApp(512)).write(to: preview.appendingPathComponent("app-512.png"))
for n in [16, 32, 64, 128] { try png(renderApp(n)).write(to: preview.appendingPathComponent("app-\(n).png")) }
for n in [16, 18, 20, 24, 32, 36] {
    try png(renderStatus(n, letter: "V")).write(to: preview.appendingPathComponent("status-V-\(n).png"))
    try png(renderStatus(n, letter: "E")).write(to: preview.appendingPathComponent("status-E-\(n).png"))
}
print("icons written")
