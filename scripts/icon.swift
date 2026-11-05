import AppKit
let size = 1024
let image = NSImage(size: NSSize(width: size, height: size))
image.lockFocus()
let background = NSBezierPath(roundedRect: NSRect(x: 50, y: 50, width: 924, height: 924), xRadius: 206, yRadius: 206)
NSColor(calibratedRed: 0.10, green: 0.14, blue: 0.20, alpha: 1).setFill()
background.fill()
let inset = NSBezierPath(roundedRect: NSRect(x: 72, y: 72, width: 880, height: 880), xRadius: 190, yRadius: 190)
NSColor(calibratedRed: 0.30, green: 0.40, blue: 0.53, alpha: 0.5).setStroke()
inset.lineWidth = 2
inset.stroke()
let bolt = NSBezierPath()
bolt.move(to: NSPoint(x: 580, y: 816))
bolt.line(to: NSPoint(x: 285, y: 445))
bolt.line(to: NSPoint(x: 472, y: 445))
bolt.line(to: NSPoint(x: 426, y: 212))
bolt.line(to: NSPoint(x: 748, y: 593))
bolt.line(to: NSPoint(x: 550, y: 593))
bolt.close()
NSColor(calibratedRed: 0.65, green: 0.79, blue: 0.94, alpha: 1).setFill()
bolt.fill()
image.unlockFocus()
let bitmap = NSBitmapImageRep(data: image.tiffRepresentation!)!
try bitmap.representation(using: .png, properties: [:])!.write(to: URL(fileURLWithPath: CommandLine.arguments[1]))
