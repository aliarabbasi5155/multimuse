// Builds every app icon from design/icon-art.png (the artwork on a transparent background).
// From the repo root: swift design/icon.swift && npx tauri icon design/icon.png
import AppKit

let source = NSBitmapImageRep(data: try! Data(contentsOf: URL(fileURLWithPath: "design/icon-art.png")))!
let art = NSImage(size: NSSize(width: source.pixelsWide, height: source.pixelsHigh))
art.addRepresentation(source)

// The part of the picture that has something in it, so it can be centred and sized exactly.
var minX = source.pixelsWide, minY = source.pixelsHigh, maxX = 0, maxY = 0
for y in stride(from: 0, to: source.pixelsHigh, by: 2) {
    for x in stride(from: 0, to: source.pixelsWide, by: 2) where source.colorAt(x: x, y: y)!.alphaComponent > 0.1 {
        minX = min(minX, x); maxX = max(maxX, x); minY = min(minY, y); maxY = max(maxY, y)
    }
}
let crop = NSRect(x: minX, y: source.pixelsHigh - maxY, width: maxX - minX, height: maxY - minY)

let top = NSColor(srgbRed: 0.208, green: 0.224, blue: 0.271, alpha: 1)    // #353945
let bottom = NSColor(srgbRed: 0.090, green: 0.094, blue: 0.114, alpha: 1) // #17181D

enum Shape { case none, full, rounded(CGFloat, CGFloat), circle(CGFloat) } // inset, corner radius

/// One icon: `size` pixels square, the artwork `artHeight` pixels tall in its middle.
func write(_ path: String, size: Int, shape: Shape, artHeight: CGFloat, opaque: Bool = false) {
    let info = opaque ? CGImageAlphaInfo.noneSkipLast : CGImageAlphaInfo.premultipliedLast
    let context = CGContext(data: nil, width: size, height: size, bitsPerComponent: 8, bytesPerRow: 0,
                            space: CGColorSpace(name: CGColorSpace.sRGB)!, bitmapInfo: info.rawValue)!
    context.interpolationQuality = .high
    NSGraphicsContext.saveGraphicsState()
    NSGraphicsContext.current = NSGraphicsContext(cgContext: context, flipped: false)
    let side = CGFloat(size)
    let all = NSRect(x: 0, y: 0, width: side, height: side)
    var back: NSBezierPath?
    switch shape {
    case .none: break
    case .full: back = NSBezierPath(rect: all)
    case let .rounded(inset, radius):
        back = NSBezierPath(roundedRect: all.insetBy(dx: inset, dy: inset), xRadius: radius, yRadius: radius)
    case let .circle(inset): back = NSBezierPath(ovalIn: all.insetBy(dx: inset, dy: inset))
    }
    if let back { NSGradient(starting: top, ending: bottom)!.draw(in: back, angle: -90) }
    let width = artHeight * crop.width / crop.height
    art.draw(in: NSRect(x: (side - width) / 2, y: (side - artHeight) / 2, width: width, height: artHeight),
             from: crop, operation: .sourceOver, fraction: 1, respectFlipped: false,
             hints: [.interpolation: NSImageInterpolation.high.rawValue])
    NSGraphicsContext.restoreGraphicsState()
    let png = NSBitmapImageRep(cgImage: context.makeImage()!).representation(using: .png, properties: [:])!
    try! png.write(to: URL(fileURLWithPath: path))
}

// Desktop (macOS's rounded square with its margin; also the README). `tauri icon` makes the other sizes from it.
write("design/icon.png", size: 1024, shape: .rounded(100, 185), artHeight: 710)
// iPhone: full bleed and opaque, the system rounds it.
write("mobile/ios/MultiMuse/Assets.xcassets/AppIcon.appiconset/icon.png", size: 1024, shape: .full,
      artHeight: 790, opaque: true)
// Android: 48 dp legacy icons, and the 108 dp foreground whose artwork stays inside the launcher's circle.
for (density, scale) in [("mdpi", 1.0), ("hdpi", 1.5), ("xhdpi", 2.0), ("xxhdpi", 3.0), ("xxxhdpi", 4.0)] {
    let res = "mobile/android/app/src/main/res/mipmap-\(density)"
    let s = CGFloat(scale)
    write("\(res)/ic_launcher.png", size: Int(48 * s), shape: .rounded(2 * s, 9 * s), artHeight: 37 * s)
    write("\(res)/ic_launcher_round.png", size: Int(48 * s), shape: .circle(1 * s), artHeight: 34 * s)
    write("\(res)/ic_launcher_foreground.png", size: Int(108 * s), shape: .none, artHeight: 54 * s)
}
