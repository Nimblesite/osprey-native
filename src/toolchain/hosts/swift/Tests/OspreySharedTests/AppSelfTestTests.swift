import AppKit
import XCTest

@testable import OspreyShared

// An application's own self-test script, the one every desktop host plays ([UI-MACHINE-SELF-TEST]),
// played against the real SwiftUI window, hidden, by the application this suite is linked to:
// `swift-host` links Painting and runs the `Linked` class named for it.

/// When a window counts as still, told in pictures and times of our own.
final class SelfTestRestTests: XCTestCase {
    /// A 10 by 10 picture whose first `moved` pixels are black and the rest white.
    private func picture(moved: Int) throws -> Data {
        let image = try XCTUnwrap(NSBitmapImageRep(bitmapDataPlanes: nil, pixelsWide: 10, pixelsHigh: 10, bitsPerSample: 8, samplesPerPixel: 4, hasAlpha: true,
                                                   isPlanar: false, colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0))
        // Colours of the picture's own space: AppKit cannot write a grey one, such as `NSColor.black`, into it.
        for at in 0..<100 {
            let level: CGFloat = at < moved ? 0 : 1
            image.setColor(NSColor(deviceRed: level, green: level, blue: level, alpha: 1), atX: at % 10, y: at / 10)
        }
        return try XCTUnwrap(image.representation(using: .png, properties: [:]))
    }

    func testAWindowIsAtRestOnlyAfterStayingTheSameLongEnough() throws {
        let still = try picture(moved: 0)
        var rest = SelfTestRest()
        for time in [0.0, 0.03, 0.06, 0.14] { XCTAssertFalse(rest.reached(still, at: time), "\(time) s is too soon") }
        XCTAssertTrue(rest.reached(still, at: 0.15))
    }

    func testAMovingWindowIsNeverAtRestAndStartsTheWaitAgain() throws {
        var rest = SelfTestRest()
        for step in 0..<20 { XCTAssertFalse(rest.reached(try picture(moved: step * 5), at: Double(step) * 0.2), "step \(step) moved") }
        let last = try picture(moved: 95)
        XCTAssertFalse(rest.reached(last, at: 3.9))
        XCTAssertTrue(rest.reached(last, at: 3.96))
    }
}

@MainActor
class AppSelfTest: XCTestCase {
    private var folders: [URL] = []

    override func tearDown() async throws {
        for folder in folders { try? FileManager.default.removeItem(at: folder) }
        folders = []
        try await super.tearDown()
    }

    /// A fresh folder this test removes when it ends.
    func folder(_ name: String) -> URL {
        let folder = FileManager.default.temporaryDirectory.appendingPathComponent("\(name)-\(UUID().uuidString)")
        folders.append(folder)
        return folder
    }

    /// Plays `script` with `flags`; whether every step held, and where the pictures went.
    func play(script: String, _ flags: [String] = [], patience: String = "30") async throws -> (passed: Bool, shots: URL) {
        let shots = folder("shots")
        let options = try XCTUnwrap(SelfTestOptions.parse(["--self-test", script, shots.path, "--headless", "--patience", patience] + flags))
        let adapters = Adapters.standard(store: StoreAdapter(root: folder("store")))
        let run = SelfTestRun(options: options, store: makeStore(arguments: [], adapters: adapters))
        return (await run.run(), shots)
    }

    /// Plays steps written here, one verb each.
    func play(steps: [(String, String)], _ flags: [String] = [], patience: String = "30") async throws -> (passed: Bool, shots: URL) {
        let script = folder("script").appendingPathExtension("json")
        let lines = steps.map { verb, word in "{\"\(verb)\": \"\(word)\"}" }
        try "{\"steps\": [\(lines.joined(separator: ","))]}".write(to: script, atomically: true, encoding: .utf8)
        return try await play(script: script.path, flags, patience: patience)
    }

    /// The picture `name` in `shots`, decoded.
    func picture(_ shots: URL, _ name: String) throws -> NSBitmapImageRep {
        try XCTUnwrap(NSBitmapImageRep(data: Data(contentsOf: shots.appendingPathComponent("\(name).png"))), "\(name) is a picture")
    }
}

final class LinkedPaintingTests: AppSelfTest {
    func testPaintingsOwnScriptPlaysToTheEndInTheRealWindow() async throws {
        let script = Repo.src.appendingPathComponent("osprey/examples/painting/self-test.json").path
        let (passed, shots) = try await play(script: script)
        XCTAssertTrue(passed, "Every step of Painting's script holds")
        for shot in ["1-painting", "2-dashed-chosen"] {
            let image = try picture(shots, shot)
            XCTAssertEqual(image.pixelsWide, Int(SelfTestRun.size.width) * 2, "\(shot) is drawn at twice the window's width")
            let outline = try String(contentsOf: shots.appendingPathComponent("\(shot).access.txt"), encoding: .utf8)
            XCTAssertTrue(outline.contains("Clear"), "\(shot)'s outline names the Clear button: \(outline)")
        }
    }

    /// Goldens are written, then matched; a golden that differs, or none, fails the run by name.
    func testPicturesAreRecordedAsGoldensThenComparedWithThem() async throws {
        let goldens = folder("goldens")
        let steps = [("wait", "Clear"), ("press", "Dashed"), ("wait", "Solid"), ("invoke", "Clear"), ("wait", "Clear"),
                     ("sleep", "0.02"), ("shot", "pressed")]
        let recorded = try await play(steps: steps, ["--goldens", goldens.path, "--update-goldens"])
        XCTAssertTrue(recorded.passed, "Pressing a button by its name holds, and the golden is written")
        XCTAssertNotNil(try? Data(contentsOf: goldens.appendingPathComponent("pressed.png")), "The golden is written")
        let matched = try await play(steps: steps, ["--goldens", goldens.path])
        XCTAssertTrue(matched.passed, "The same journey matches its own golden")

        let blank = NSBitmapImageRep(bitmapDataPlanes: nil, pixelsWide: 4, pixelsHigh: 4, bitsPerSample: 8, samplesPerPixel: 4, hasAlpha: true,
                                     isPlanar: false, colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0)
        try XCTUnwrap(blank?.representation(using: .png, properties: [:])).write(to: goldens.appendingPathComponent("pressed.png"))
        let resized = try await play(steps: steps, ["--goldens", goldens.path])
        XCTAssertFalse(resized.passed, "A golden of another size cannot be compared, and fails")
        let shifted = NSBitmapImageRep(bitmapDataPlanes: nil, pixelsWide: Int(SelfTestRun.size.width) * 2, pixelsHigh: Int(SelfTestRun.size.height) * 2,
                                       bitsPerSample: 8, samplesPerPixel: 4, hasAlpha: true, isPlanar: false, colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0)
        try XCTUnwrap(shifted?.representation(using: .png, properties: [:])).write(to: goldens.appendingPathComponent("pressed.png"))
        let differed = try await play(steps: steps, ["--goldens", goldens.path])
        XCTAssertFalse(differed.passed, "A golden of the same size with different pixels fails")
        // One run hands over every picture, so a system without goldens is recorded from the run that refused it.
        let missing = try await play(steps: [("wait", "Clear"), ("shot", "unseen"), ("shot", "pressed"), ("shot", "last")], ["--goldens", goldens.path])
        XCTAssertFalse(missing.passed, "A shot with no golden fails")
        for shot in ["unseen", "pressed", "last"] { _ = try picture(missing.shots, shot) }
    }

    /// A step that never holds gives up after the patience allowed; a script that is not one fails.
    func testAStepThatNeverHoldsAndABrokenScriptFail() async throws {
        let started = Date()
        let waited = try await play(steps: [("wait", "Nothing by this name")], patience: "0.15")
        XCTAssertFalse(waited.passed, "Nothing shows the words")
        XCTAssertLessThan(Date().timeIntervalSince(started), 10, "Patience bounds the wait")
        let gone = try await play(steps: [("gone", "Clear")], patience: "0.15")
        XCTAssertFalse(gone.passed, "Clear never goes")
        let pressed = try await play(steps: [("press", "No such button")], patience: "0.15")
        XCTAssertFalse(pressed.passed, "No button has that name")
        let clicked = try await play(steps: [("click", "No such words")], patience: "0.15")
        XCTAssertFalse(clicked.passed, "No words to click")
        let keyed = try await play(steps: [("select-all", "")], patience: "0.15")
        XCTAssertFalse(keyed.passed, "Painting holds no field a key could reach")
        let pasted = try await play(steps: [("paste-image", "")], patience: "0.15")
        XCTAssertFalse(pasted.passed, "Painting holds no focused field to paste a picture into")
        let noPanel = try await play(steps: [("panel", "cancel")], patience: "0.15")
        XCTAssertFalse(noPanel.passed, "No open panel is showing to cancel")
        let broken = folder("broken").appendingPathExtension("json")
        try "{\"steps\": 3}".write(to: broken, atomically: true, encoding: .utf8)
        let refused = try await play(script: broken.path)
        XCTAssertFalse(refused.passed, "A script is a list of steps")
        let unknown = try await play(steps: [("dance", "Clear")], patience: "0.15")
        XCTAssertFalse(unknown.passed, "A verb no host knows is refused")
    }
}
