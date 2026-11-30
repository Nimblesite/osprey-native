import AppKit
import XCTest

@testable import OspreyShared

// A person's selection across a told page ([UI-COMPONENTS-FRAMED], [UI-MACHINE-SELF-TEST]): the
// self-test runner drags from one word to another through the window's real events, reads and
// copies what the selection group joined, selects all, clicks it away and presses a button where
// it is drawn, over a told frame handed to Tally's opened store.

@MainActor
final class SelectionJourneyTests: RenderingTestCase {
    private var folders: [URL] = []

    override func tearDown() async throws {
        for folder in folders { try? FileManager.default.removeItem(at: folder) }
        folders = []
        try await super.tearDown()
    }

    private func folder(_ name: String) -> URL {
        let folder = FileManager.default.temporaryDirectory.appendingPathComponent("\(name)-\(UUID().uuidString)")
        folders.append(folder)
        return folder
    }

    private func text(_ words: String) -> Tree { .object(["kind": .string("text"), "text": .string(words), "role": .string("body")]) }

    /// A selectable page: a heading, two paragraphs and a button, in one selection group.
    private var page: Tree {
        .object(["kind": .string("framed"), "style": .object(["selectionGroup": .bool(true), "top": .number(24), "left": .number(24)]),
                 "body": .object(["kind": .string("stack"), "axis": .string("vertical"), "gap": .number(12), "children": .array([
                     text("Field notes"),
                     text("The quick brown fox jumps over the lazy dog."),
                     text("A second paragraph names the harbour."),
                     .object(["kind": .string("button"), "label": .string("Count it"), "enabled": .bool(true), "event": .number(1)]),
                 ])])])
    }

    /// Plays `steps` over the told page, with Tally behind it; whether every step held.
    private func play(_ steps: [(String, Any)], patience: String = "10", extra: [String] = []) async throws -> Bool {
        let shared = SharedStore(adapters: [])
        shared.start(arguments: [], dark: false)
        let store = RegionStore(shared: shared)
        let wire = FrameWire()
        wire.region("root", page)
        shared.adopt(try wire.read())
        XCTAssertNotNil(store.root, "The told page is the root region")
        let script = folder("script").appendingPathExtension("json")
        let lines = try steps.map { verb, word in
            String(decoding: try JSONSerialization.data(withJSONObject: [verb: word]), as: UTF8.self)
        }
        try "{\"steps\": [\(lines.joined(separator: ","))]}".write(to: script, atomically: true, encoding: .utf8)
        let options = try XCTUnwrap(SelfTestOptions.parse(["--self-test", script.path, folder("shots").path, "--headless", "--patience", patience] + extra))
        return await SelfTestRun(options: options, store: store).run()
    }

    func testASelectionIsDraggedReadCopiedWidenedAndClickedAway() async throws {
        let passed = try await play([
            ("wait", "lazy dog"),
            ("select", ["quick", "lazy"]),
            ("selected", "quick brown fox jumps over the lazy"),
            ("copy", "quick brown fox jumps over the lazy"),
            ("select", ["harbour", "quick"]),
            ("selected-contains", "brown fox jumps over the lazy dog."),
            ("selected-contains", "A second paragraph names the harbour"),
            ("select-all", ""),
            ("selected-contains", "Field notes"),
            ("selected-contains", "names the harbour."),
            ("click", "lazy"),
            ("selected", ""),
            ("shot", "page"),
            ("press", "Count it"),
        ])
        XCTAssertTrue(passed, "Every selection step holds over the told page")
    }

    func testASelectionStepThatCannotHoldGivesUpByName() async throws {
        for steps in [[("select", ["nowhere", "lazy"] as Any)], [("selected", "words nobody selected")], [("copy", "never copied")],
                      [("click", "absent")], [("press", "No such button")], [("select-all", "")], [("paste-image", "")]] {
            let passed = try await play([("wait", "lazy dog")] + steps, patience: "1")
            XCTAssertFalse(passed, "\(steps) gives up when it cannot hold")
        }
    }

    func testAShotIsRecordedAsItsGoldenThenHeldToIt() async throws {
        let goldens = folder("goldens")
        let shot: [(String, Any)] = [("wait", "lazy dog"), ("shot", "page")]
        let recorded = try await play(shot, extra: ["--goldens", goldens.path, "--update-goldens"])
        XCTAssertTrue(recorded, "Updating writes the golden")
        let golden = goldens.appendingPathComponent("page.png")
        let data = try Data(contentsOf: golden)
        let held = try await play(shot, extra: ["--goldens", goldens.path])
        XCTAssertTrue(held, "The same page matches its golden")

        let empty = folder("no-goldens")
        let missing = try await play(shot, patience: "1", extra: ["--goldens", empty.path])
        XCTAssertFalse(missing, "A shot with no golden fails")

        try Data("not a picture".utf8).write(to: golden)
        let unreadable = try await play(shot, patience: "1", extra: ["--goldens", goldens.path])
        XCTAssertFalse(unreadable, "A golden that is no picture cannot be compared")

        let size = try XCTUnwrap(NSBitmapImageRep(data: data))
        let picture = try XCTUnwrap(NSBitmapImageRep(bitmapDataPlanes: nil, pixelsWide: size.pixelsWide, pixelsHigh: size.pixelsHigh, bitsPerSample: 8,
                                                     samplesPerPixel: 4, hasAlpha: true, isPlanar: false, colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0))
        for y in 0..<picture.pixelsHigh { for x in 0..<picture.pixelsWide { picture.setColor(NSColor(deviceRed: 1, green: 0, blue: 0, alpha: 1), atX: x, y: y) } }
        try XCTUnwrap(picture.representation(using: .png, properties: [:])).write(to: golden)
        let differs = try await play(shot, patience: "1", extra: ["--goldens", goldens.path])
        XCTAssertFalse(differs, "A page unlike its golden fails")
    }
}
