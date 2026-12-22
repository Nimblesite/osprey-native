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
    private var page: Tree { page() }

    /// The selectable page, with `more` below its button.
    private func page(_ more: [Tree] = []) -> Tree {
        .object(["kind": .string("framed"), "style": .object(["selectionGroup": .bool(true), "top": .number(24), "left": .number(24)]),
                 "body": .object(["kind": .string("stack"), "axis": .string("vertical"), "gap": .number(12), "children": .array([
                     text("Field notes"),
                     text("The quick brown fox jumps over the lazy dog."),
                     text("A second paragraph names the harbour."),
                     .object(["kind": .string("button"), "label": .string("Count it"), "enabled": .bool(true), "event": .number(1)]),
                 ] + more)])])
    }

    /// Plays `steps` over the told page, with Tally behind it; whether every step held.
    private func play(_ steps: [(String, Any)], patience: String = "10", extra: [String] = [], on told: Tree? = nil) async throws -> Bool {
        let shared = SharedStore(adapters: [])
        shared.start(arguments: [], dark: false)
        let store = RegionStore(shared: shared)
        let wire = FrameWire()
        wire.region("root", told ?? page)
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
            let passed = try await play([("wait", "lazy dog")] + steps, patience: "0.15")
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
        let missing = try await play(shot, patience: "0.15", extra: ["--goldens", empty.path])
        XCTAssertFalse(missing, "A shot with no golden fails")

        try Data("not a picture".utf8).write(to: golden)
        let unreadable = try await play(shot, patience: "0.15", extra: ["--goldens", goldens.path])
        XCTAssertFalse(unreadable, "A golden that is no picture cannot be compared")

        let size = try XCTUnwrap(NSBitmapImageRep(data: data))
        let picture = try XCTUnwrap(NSBitmapImageRep(bitmapDataPlanes: nil, pixelsWide: size.pixelsWide, pixelsHigh: size.pixelsHigh, bitsPerSample: 8,
                                                     samplesPerPixel: 4, hasAlpha: true, isPlanar: false, colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0))
        if let raw = picture.bitmapData {
            let total = picture.bytesPerRow * picture.pixelsHigh
            var at = 0
            while at + 3 < total {
                raw[at] = 255
                raw[at + 1] = 0
                raw[at + 2] = 0
                raw[at + 3] = 255
                at += 4
            }
        }
        try XCTUnwrap(picture.representation(using: .png, properties: [:])).write(to: golden)
        let differs = try await play(shot, patience: "0.15", extra: ["--goldens", goldens.path])
        XCTAssertFalse(differs, "A page unlike its golden fails")
    }

    func testAPictureIsPastedIntoTheMessageFieldAndAnOpenPanelIsCancelled() async throws {
        defer { PastedImage.pasteboard = nil }
        let message = Tree.object(["kind": .string("field"), "label": .string("Message"), "multiline": .bool(true), "commit": .string("edit"),
                                   "value": .string("hi"), "event": .number(2)])
        let pasted = try await play([("wait", "lazy dog"), ("paste-image", "")], on: page([message]))
        XCTAssertTrue(pasted, "The run pastes once the message field holds the keyboard")
        let board = try XCTUnwrap(PastedImage.pasteboard, "It pastes from a pasteboard of its own")
        XCTAssertEqual(board.name.rawValue, "Osprey self-test paste", "Never the person's clipboard")
        XCTAssertNotNil(NSImage(pasteboard: board), "Holding a picture")
        let paste = NSApp.nextEvent(matching: .keyDown, until: Date(timeIntervalSinceNow: 1), inMode: .default, dequeue: true)
        XCTAssertEqual(paste?.charactersIgnoringModifiers, "v", "Its Cmd-V waits in the event queue")
        XCTAssertEqual(paste?.modifierFlags.contains(.command), true)
        for _ in 0..<200 where !PastedImage.receivers.isEmpty { try await Task.sleep(for: .milliseconds(5)) }
        XCTAssertTrue(PastedImage.receivers.isEmpty, "A finished run's window leaves, and its field takes no more pastes")

        let opener = Task { @MainActor in
            try await Task.sleep(for: .milliseconds(50))
            return NSOpenPanel().runModal()
        }
        let cancelled = try await play([("wait", "lazy dog"), ("panel", "cancel"), ("wait", "lazy dog")])
        XCTAssertTrue(cancelled, "The run cancels the open panel it was told to")
        let answer = try await opener.value
        XCTAssertEqual(answer, .cancel, "The panel was cancelled, not chosen from")
        let nothing = try await play([("wait", "lazy dog"), ("panel", "cancel")], patience: "0.15")
        XCTAssertFalse(nothing, "With no open panel showing, the step gives up")
    }
}
