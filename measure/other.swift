import AppKit
let app = NSApplication.shared; app.setActivationPolicy(.regular)
let f = NSScreen.screens.last!.frame
let w = NSWindow(contentRect: NSRect(x: f.minX + 100, y: 100, width: 300, height: 200), styleMask: [.titled], backing: .buffered, defer: false)
w.title = "Focus test"; w.makeKeyAndOrderFront(nil); app.activate(ignoringOtherApps: true)
DispatchQueue.main.asyncAfter(deadline: .now() + 2) { exit(0) }
app.run()
