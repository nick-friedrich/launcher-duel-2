// Measures one launcher from the outside: sends keys, watches the screen, prints CSV.
// measure APP BINARY HOTKEYCODE BLOCK PART   (PART: launch, open, type, resize or memory)
// Adapted from the first video's tool: display 2 at 120 Hz, in five short parts.
import AppKit
import ScreenCaptureKit

let args = CommandLine.arguments
let app = args[1], binary = args[2], hotkey = CGKeyCode(args[3])!, block = args[4]
// The panel's upper left corner is at 684,190 on every 2048 points wide display. The region starts 70 points before.
let screen = NSScreen.screens.last!
let region = CGRect(x: 614, y: 120, width: 820, height: 700)
let refresh = 1000.0 / Double(screen.maximumFramesPerSecond)
let W = 820, H = 700
// The panel starts at 70,70 in the region. Results only: no field, so no blinking caret.
let results = (x: 90..<730, y: 150..<250)

struct Frame { let time: UInt64; let luma: [UInt8] }
let info: mach_timebase_info_data_t = { var i = mach_timebase_info_data_t(); mach_timebase_info(&i); return i }()
func ms(_ from: UInt64, _ to: UInt64) -> Double {
    to < from ? -1 : Double(to - from) * Double(info.numer) / Double(info.denom) / 1e6
}

final class Watcher: NSObject, SCStreamOutput {
    let lock = NSLock()
    var frames: [Frame] = []
    func stream(_ s: SCStream, didOutputSampleBuffer b: CMSampleBuffer, of type: SCStreamOutputType) {
        guard let list = CMSampleBufferGetSampleAttachmentsArray(b, createIfNecessary: false) as? [[SCStreamFrameInfo: Any]],
              let a = list.first, a[.status] as? Int == SCFrameStatus.complete.rawValue,
              let time = a[.displayTime] as? UInt64, let image = b.imageBuffer else { return }
        CVPixelBufferLockBaseAddress(image, .readOnly)
        defer { CVPixelBufferUnlockBaseAddress(image, .readOnly) }
        let row = CVPixelBufferGetBytesPerRow(image)
        let p = CVPixelBufferGetBaseAddress(image)!.assumingMemoryBound(to: UInt8.self)
        var luma = [UInt8](repeating: 0, count: W * H)
        luma.withUnsafeMutableBufferPointer { out in
            for y in 0..<H { for x in 0..<W { out[y * W + x] = p[y * row + x * 4 + 1] } }  // green
        }
        lock.lock(); frames.append(Frame(time: time, luma: luma)); lock.unlock()
    }
    /// Keeps only the newest frame, the "before" picture of the next trial.
    func reset() { lock.lock(); frames = Array(frames.suffix(1)); lock.unlock() }
    func take() -> [Frame] { lock.lock(); defer { lock.unlock() }; return frames }
}

func changed(_ a: Frame, _ b: Frame, _ r: (x: Range<Int>, y: Range<Int>)) -> Int {
    var n = 0
    for y in r.y { for x in r.x where abs(Int(a.luma[y * W + x]) - Int(b.luma[y * W + x])) > 10 { n += 1 } }
    return n
}

func key(_ code: CGKeyCode, _ text: String? = nil, pid: pid_t? = nil, flags: CGEventFlags = []) -> UInt64 {
    let at = mach_absolute_time()
    for down in [true, false] {
        let e = CGEvent(keyboardEventSource: nil, virtualKey: code, keyDown: down)!
        e.flags = flags
        if let text { let u = Array(text.utf16); e.keyboardSetUnicodeString(stringLength: u.count, unicodeString: u) }
        if let pid { e.postToPid(pid) } else { e.post(tap: .cghidEventTap) }
    }
    return at
}
func pause(_ s: Double) async { try? await Task.sleep(nanoseconds: UInt64((s + Double.random(in: 0...0.017)) * 1e9)) }
func out(_ metric: String, _ value: Double) {
    if args[5] == "memory" && metric.hasPrefix("resize") { return }
    fflush(stdout); print("\(block),\(app),\(metric),\(String(format: "%.2f", value))") }

func usage(_ pid: pid_t) -> rusage_info_v4 {
    var u = rusage_info_v4()
    withUnsafeMutablePointer(to: &u) { p in
        p.withMemoryRebound(to: rusage_info_t?.self, capacity: 1) { _ = proc_pid_rusage(pid, RUSAGE_INFO_V4, $0) }
    }
    return u
}
func visible(_ pid: pid_t) -> Bool {
    let list = CGWindowListCopyWindowInfo([.optionOnScreenOnly], kCGNullWindowID) as! [[String: Any]]
    return list.contains { $0[kCGWindowOwnerPID as String] as? pid_t == pid }
}

/// First changed frame and the first one that already looks like the end result.
func latency(_ name: String, _ sent: UInt64, _ frames: [Frame]) {
    guard let before = frames.last(where: { $0.time <= sent }) ?? frames.first, let last = frames.last else { return }
    let after = frames.filter { $0.time > sent }
    guard let first = after.first(where: { changed($0, before, results) > 150 }) else { out(name + "_missed", 1); return }
    out(name + "_first", ms(sent, first.time))
    if let done = after.first(where: { $0.time >= first.time && changed($0, last, results) < 60 }) { out(name + "_done", ms(sent, done.time)) }
}

/// Frames in which the panel's lower edge moved, and refreshes in between without a move.
func motion(_ sent: UInt64, _ frames: [Frame]) {
    let edge = (x: 74..<78, y: 150..<660)
    var moves: [UInt64] = []
    for (a, b) in zip(frames, frames.dropFirst()) where b.time > sent && changed(a, b, edge) >= 4 { moves.append(b.time) }
    guard let first = moves.first else { out("resize_none", 1); return }
    // The first 250 ms, where the edge moves by more than a pixel per frame.
    let fast = moves.filter { ms(first, $0) <= 250 }
    let skipped = zip(fast, fast.dropFirst()).map { max(0, Int((ms($0, $1) / refresh).rounded()) - 1) }.reduce(0, +)
    out("resize_moves", Double(fast.count)); out("resize_skipped", Double(skipped))
}

@main struct Main {
    static func main() async throws {
        let content = try await SCShareableContent.excludingDesktopWindows(false, onScreenWindowsOnly: true)
        let config = SCStreamConfiguration()
        config.sourceRect = region; config.width = W; config.height = H
        config.minimumFrameInterval = CMTime(value: 1, timescale: 240)
        config.pixelFormat = kCVPixelFormatType_32BGRA; config.showsCursor = false; config.queueDepth = 8
        let watcher = Watcher()
        let stream = SCStream(filter: SCContentFilter(display: content.displays.first { $0.displayID == screen.deviceDescription[NSDeviceDescriptionKey("NSScreenNumber")] as! CGDirectDisplayID }!, excludingWindows: []), configuration: config, delegate: nil)
        try stream.addStreamOutput(watcher, type: .screen, sampleHandlerQueue: DispatchQueue(label: "frames"))
        try await stream.startCapture()
        await pause(0.8)

        func launch(_ extra: [String]) throws -> Process {
            let p = Process(); p.executableURL = URL(fileURLWithPath: binary); p.arguments = extra
            p.environment = ProcessInfo.processInfo.environment.merging(["LAUNCHER_DEMO": "1"]) { $1 }
            p.standardError = FileHandle.nullDevice
            try p.run(); return p
        }

        let part = args[5]
        // Start of the process to the panel on screen, including listing the installed apps.
        for _ in 0..<(part == "launch" ? 5 : 0) {
            watcher.reset(); let at = mach_absolute_time()
            let p = try launch(["--show"]); await pause(2.2)
            latency("launch", at, watcher.take())
            p.terminate(); p.waitUntilExit(); await pause(0.7)
        }

        if part == "launch" { try await stream.stopCapture(); return }

        let process = try launch([]); let pid = process.processIdentifier
        defer { process.terminate() }
        await pause(2.5)
        let toggle = { key(hotkey, flags: [.maskControl, .maskAlternate]) }
        _ = toggle(); await pause(1); guard visible(pid) else { print("# hotkey did not open \(app)"); return }
        _ = toggle(); await pause(1); guard !visible(pid) else { print("# hotkey did not close \(app)"); return }

        for _ in 0..<(part == "open" ? 13 : 0) {
            watcher.reset(); let at = toggle(); await pause(0.65)
            latency("open", at, watcher.take())
            _ = toggle(); await pause(0.55)
        }
        if part == "open" { try await stream.stopCapture(); return }
        _ = toggle(); await pause(0.8)
        for _ in 0..<(part == "type" ? 13 : 0) {
            // System-wide, like a real keyboard, and only while the launcher is on screen.
            guard visible(pid) else { print("# \(app) lost focus"); return }
            watcher.reset(); let at = key(1, "s"); await pause(0.55)
            latency("type", at, watcher.take())
            guard visible(pid) else { print("# \(app) lost focus"); return }
            _ = key(51); await pause(0.55)
        }
        if part == "type" { try await stream.stopCapture(); return }
        // The memory part does the same 3 mode changes for every app before reading.
        for _ in 0..<(part == "resize" ? 7 : 3) {
            _ = key(125, pid: pid); await pause(0.25)
            watcher.reset(); var at = key(36, pid: pid); await pause(0.8); motion(at, watcher.take())
            watcher.reset(); at = key(53, pid: pid); await pause(0.8); motion(at, watcher.take())
        }
        if part == "resize" { try await stream.stopCapture(); return }
        out("footprint_open_mb", Double(usage(pid).ri_phys_footprint) / 1048576)
        _ = toggle(); await pause(10)
        out("footprint_hidden_mb", Double(usage(pid).ri_phys_footprint) / 1048576)
        let a = usage(pid); await pause(10); let b = usage(pid)
        let ticks = (b.ri_user_time + b.ri_system_time) - (a.ri_user_time + a.ri_system_time)
        out("idle_cpu_percent", ms(0, ticks) / 10000 * 100)
        try await stream.stopCapture()
    }
}
