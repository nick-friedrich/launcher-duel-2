import CoreGraphics
let a = CommandLine.arguments
if a.count > 2 { CGWarpMouseCursorPosition(CGPoint(x: Double(a[1])!, y: Double(a[2])!)) }
else { let p = CGEvent(source: nil)!.location; print(p.x, p.y) }
