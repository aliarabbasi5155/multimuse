// Draws the MultiMuse icon (three overlapping account circles) into design/icon.png, 1024x1024.
import AppKit
let size = 1024.0
let img = NSImage(size: NSSize(width: size, height: size))
img.lockFocus()
NSColor(red: 0.08, green: 0.08, blue: 0.10, alpha: 1).setFill()
NSBezierPath(roundedRect: NSRect(x: 80, y: 80, width: 864, height: 864), xRadius: 190, yRadius: 190).fill()
let colors: [NSColor] = [NSColor(red: 0.49, green: 0.36, blue: 1, alpha: 0.95), NSColor(red: 1, green: 0.42, blue: 0.42, alpha: 0.9), NSColor(red: 0.18, green: 0.77, blue: 0.71, alpha: 0.9)]
let centers = [(512.0, 600.0), (390.0, 400.0), (634.0, 400.0)]
for (c, p) in zip(colors, centers) { c.setFill(); NSBezierPath(ovalIn: NSRect(x: p.0 - 175, y: p.1 - 175, width: 350, height: 350)).fill() }
img.unlockFocus()
let rep = NSBitmapImageRep(data: img.tiffRepresentation!)!
try! rep.representation(using: .png, properties: [:])!.write(to: URL(fileURLWithPath: "design/icon.png"))
