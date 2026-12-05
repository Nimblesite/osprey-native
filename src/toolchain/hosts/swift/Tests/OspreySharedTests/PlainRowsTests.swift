import AppKit
import OspreyViewApp
import SwiftUI
import XCTest

@testable import OspreyShared

// A frame of plain view rows ([NATIVE-SHM-VIEW]), every kind a row can be, drawn by the real
// `SharedView` over Tally's real bridge: a row's binding reaches Tally as its typed event and
// Tally's next frame replaces the drawn one. Its scene rows draw on a canvas with its accessible
// elements, and its asks are answered, animated or diagnosed ([NATIVE-SHM-ASK], [NATIVE-SHM-SCENE]).

@MainActor
final class PlainRowsTests: RenderingTestCase {
    private static let ink: Int64 = 0x1010_10FF
    private static let fill: Int64 = 0xE0E8_F0FF

    /// Tally, opened over its bridge, with no adapters.
    private func tally(_ adapters: [any CapabilityAdapter] = []) throws -> SharedStore {
        let store = SharedStore(adapters: adapters)
        store.start(arguments: [], dark: false)
        XCTAssertNil(store.failure, "Tally opens")
        XCTAssertEqual(store.words(at: 2), "0", "Tally starts at nought")
        return store
    }

    /// Every row kind a frame can hold, wired to Tally's own bindings: 1 adds one, 3 renames, 4 restyles;
    /// with `scene`, the canvas has its scene rows.
    private func everyKind(scene: Bool) throws -> Shown {
        let wire = FrameWire()
        let ink = Self.ink
        wire.row(SharedKind.column.rawValue, colour: ink, background: 0xFFFF_FFFF, padding: 12, spacing: 6)
        wire.row(SharedKind.label.rawValue, parent: 0, words: "Plain rows", hint: "star", flags: SharedFlag.centred, colour: ink)
        wire.row(SharedKind.label.rawValue, parent: 0, words: "Unknown icon", hint: "no-such-symbol", colour: ink)
        wire.row(SharedKind.line.rawValue, parent: 0, spacing: 8)
        wire.row(SharedKind.press.rawValue, parent: 3, action: 1, words: "Add one", colour: ink, background: Self.fill, padding: 6, radius: 6)
        wire.row(SharedKind.press.rawValue, parent: 3, action: 0, words: "Held back", flags: SharedFlag.disabled, colour: ink)
        wire.row(SharedKind.gap.rawValue, parent: 3)
        wire.row(SharedKind.entry.rawValue, parent: 0, action: 3, hint: "Name", flags: SharedFlag.onCommit, colour: ink)
        wire.row(SharedKind.entry.rawValue, parent: 0, action: 3, hint: "Secret", flags: SharedFlag.secret, colour: ink)
        wire.row(SharedKind.toggle.rawValue, parent: 0, action: 4, words: "Night", flags: SharedFlag.chosen, colour: ink)
        wire.row(SharedKind.picker.rawValue, parent: 0, action: 4, words: "Choose", colour: ink)
        wire.row(SharedKind.choice.rawValue, parent: 10, words: "One", hint: "one", flags: SharedFlag.chosen, colour: ink)
        wire.row(SharedKind.choice.rawValue, parent: 10, words: "Two", hint: "two", colour: ink, background: Self.fill, padding: 4, radius: 4)
        wire.row(SharedKind.rule.rawValue, parent: 0, size: 2, colour: ink)
        wire.row(SharedKind.rule.rawValue, parent: 0)
        wire.row(SharedKind.image.rawValue, parent: 0, words: "/nowhere/picture.png")
        wire.row(SharedKind.scroll.rawValue, parent: 0, height: 40, spacing: 2)
        wire.row(SharedKind.label.rawValue, parent: 16, words: "Scrolled", colour: ink)
        wire.row(SharedKind.layer.rawValue, parent: 0)
        wire.row(SharedKind.label.rawValue, parent: 18, words: "Under", colour: ink)
        wire.row(SharedKind.label.rawValue, parent: 18, words: "Over", colour: ink)
        wire.row(SharedKind.menu.rawValue, parent: 0)
        wire.row(SharedKind.press.rawValue, parent: 21, action: 1, words: "Menu head", colour: ink)
        wire.row(SharedKind.press.rawValue, parent: 21, action: 1, words: "Menu item", colour: ink)
        wire.row(SharedKind.sheet.rawValue, parent: 0, action: 4, spacing: 4)
        wire.row(SharedKind.label.rawValue, parent: 24, words: "In the sheet", colour: ink)
        wire.row(SharedKind.editor.rawValue, parent: 0, action: 3, words: "Many lines", colour: ink, height: 50)
        wire.row(SharedKind.canvas.rawValue, parent: 0, action: 1)
        wire.row(SharedKind.menu.rawValue, parent: 0)
        guard scene else { return try wire.read() }
        wire.shape(SceneCode.scene, index: 27, (100, 50, 0, 0, 0))
        wire.shape(SceneCode.atlasEntry, words: "/nowhere/sprite.png")
        wire.shape(0, (50, 25, 40, 20, 0), colour: 0xFF00_00FF)
        wire.shape(SceneCode.element, index: 0, (10, 10, 20, 20, 0), words: "Scene button")
        wire.shape(SceneCode.point)
        wire.shape(SceneCode.element, index: 1, (40, 10, 50, 10, 5), words: "Scene slider")
        wire.shape(SceneCode.point, (0, 10, 0, 0, 0))
        wire.shape(SceneCode.element, index: 3, (10, 30, 20, 10, 0), colour: 1, words: "Chosen item")
        wire.shape(SceneCode.point)
        wire.shape(SceneCode.element, index: 4, (0, 0, 1, 1, 0), words: "Announced only")
        wire.shape(SceneCode.point)
        return try wire.read()
    }

    /// The window `SharedView` draws `store` in, in the light appearance.
    private func window(_ store: SharedStore) -> (NSHostingView<some View>, NSWindow) {
        let (host, window) = TestResources.hosted(SharedView(store: store).environment(\.colorScheme, .light), width: 520, height: 900)
        window.appearance = NSAppearance(named: .aqua)
        TestResources.settle()
        return (host, window)
    }

    /// How many sampled pixels of `host` pass `test`.
    private func count(_ host: NSView, _ test: @escaping (NSColor) -> Bool) throws -> Int {
        TestResources.pixels(try TestResources.raster(host), where: test)
    }

    func testEveryRowKindDrawsAndItsBindingsReachTally() throws {
        let store = try tally()
        let plain = try everyKind(scene: false)
        XCTAssertEqual(plain.controls.count, 29, "Every row is checked into the frame")
        XCTAssertTrue(plain.scenes.isEmpty, "A canvas with no scene rows has no scene")
        store.adopt(plain)
        let drawnAt = store.revision
        XCTAssertEqual(store.count, 29)
        XCTAssertEqual(store.kids(3), [4, 5, 6], "The line holds its presses and its gap")
        XCTAssertEqual(store.kids(99), [], "A row past the frame has no children")
        XCTAssertNil(store.control(-1))
        XCTAssertEqual(store.words(at: 99), "", "A row past the frame has no words")
        XCTAssertEqual(store.action(at: 99), -1, "A row past the frame delivers nothing")
        XCTAssertNil(store.scene(27), "The canvas reserves its place and draws nothing")

        let (host, window) = window(store)
        defer { window.close() }
        XCTAssertEqual(store.revision, drawnAt, "Drawing a frame delivers nothing a person did not do")
        let dark: (NSColor) -> Bool = { ($0.redComponent + $0.greenComponent + $0.blueComponent) / 3 < 0.5 }
        let every = try count(host, dark)
        XCTAssertGreaterThan(every, 400, "The rows' words, rules and controls are drawn")
        XCTAssertEqual(store.diagnostics.filter { $0 == "no icon for symbol no-such-symbol" }.count, 1, "An unknown icon is diagnosed once, however often it is drawn")

        store.send(Touch.control(store.action(at: 4), ""))
        TestResources.settle()
        XCTAssertEqual(store.count, 10, "Tally's next frame replaces the drawn one")
        XCTAssertEqual(store.words(at: 2), "1", "Add one reached Tally as its binding, once")
        XCTAssertNotEqual(try count(host, dark), every, "The window follows the new frame")

        let scened = try everyKind(scene: true)
        XCTAssertEqual(scened.scenes[27]?.access.count, 3, "An element that is only announced draws no control")
        XCTAssertEqual(scened.scenes[27]?.atlas, ["/nowhere/sprite.png"])
        store.adopt(scened)
        XCTAssertNotNil(store.scene(27))
        XCTAssertNil(store.scene(0), "A column has no scene")
        let sceneAt = store.revision
        let deadline = Date().addingTimeInterval(10)
        while store.revision == sceneAt, Date() < deadline { TestResources.settle(0.05) }
        TestResources.settle()
        XCTAssertEqual(store.revision, sceneAt + 1, "A drawn scene tells the application the size it was given, once")
        XCTAssertEqual(store.count, 10, "Tally answers the measurement with its own frame")
        XCTAssertEqual(store.words(at: 2), "1", "A measurement changes no count")
    }

    func testAsksAreAnsweredAnimatedOrDiagnosedAndARefusedFrameKeepsTheLastGoodOne() throws {
        let store = try tally()
        let wire = FrameWire()
        wire.row(SharedKind.column.rawValue)
        wire.row(SharedKind.label.rawValue, parent: 0, words: "Asking")
        wire.ask(0, Int64(sharedCapabilities.firstIndex(of: "animate")! + 1), "a1")
        wire.ask(1, 1)
        wire.ask(0, Int64(sharedCapabilities.firstIndex(of: "run")! + 1), "r1")
        wire.ask(0, sharedSliceWrite, "kept")
        wire.ask(1, 0, "slice words")
        wire.ask(0, sharedDiagnostic, "the application's own diagnostic")
        let slices = SliceStore()
        let asking = SharedStore(adapters: [], slices: slices)
        asking.start(arguments: [], dark: true)
        asking.adopt(try wire.read())
        XCTAssertEqual(slices.text("kept"), "slice words", "A slice write lands in the host's slices")
        XCTAssertTrue(asking.diagnostics.contains("the application's own diagnostic"), "The frame's diagnostics are shown")
        XCTAssertTrue(asking.diagnostics.contains("Unknown capability run (ticket r1)"), "A capability no adapter answers is diagnosed by ticket")
        XCTAssertTrue(asking.animating, "An animate ask turns the frame clock on")

        let (host, window) = window(asking)
        defer { window.close() }
        let dark: (NSColor) -> Bool = { ($0.redComponent + $0.greenComponent + $0.blueComponent) / 3 < 0.5 }
        let red: (NSColor) -> Bool = { $0.redComponent > 0.6 && $0.greenComponent < 0.4 && $0.blueComponent < 0.4 }
        XCTAssertGreaterThan(try count(host, red), 20, "The diagnostic strip shows its messages in red")

        store.send(Touch.control(99, ""))
        XCTAssertEqual(store.words(at: 2), "0", "A binding Tally does not have changes nothing")
        XCTAssertNil(store.failure, "An unknown binding does not end the session")
        store.appear(dark: true)
        XCTAssertEqual(store.count, 10, "A change of appearance redraws Tally")
        let refusing = SharedStore(adapters: [StoreAdapter(root: FileManager.default.temporaryDirectory.appendingPathComponent("refusing-\(UUID())"))])
        refusing.start(arguments: [], dark: false)
        let refused = FrameWire()
        refused.row(SharedKind.column.rawValue)
        refused.ask(0, Int64(sharedCapabilities.firstIndex(of: "store-read")! + 1), "s1")
        refused.ask(1, 0, "/etc/passwd")
        refused.ask(2, 64)
        refused.ask(3, 0, "never")
        refusing.adopt(try refused.read())
        let asked = refusing.revision
        let answering = Date().addingTimeInterval(5)
        while refusing.revision == asked, Date() < answering { TestResources.settle(0.05) }
        XCTAssertEqual(refusing.revision, asked + 1, "A refused ask still completes, and the application draws its answer")
        XCTAssertNil(refusing.failure, "A refused ask does not end the session")
        XCTAssertEqual(refusing.count, 10, "Tally's frame replaces the asking one")

        let unopened = SharedStore(adapters: [])
        let (blank, blankWindow) = self.window(unopened)
        defer { blankWindow.close() }
        XCTAssertEqual(try count(blank) { $0.alphaComponent > 0.5 && dark($0) }, 0, "A store that has drawn nothing shows nothing")

        let argued = SharedStore(adapters: [])
        argued.start(arguments: ["--first", "second word", ""], dark: false)
        XCTAssertNil(argued.failure, "Launch arguments reach the application in order before it opens")
        XCTAssertEqual(argued.count, 10, "It opens to its first frame")
        argued.start(arguments: [], dark: false)
        XCTAssertEqual(argued.revision, 2, "A started store does not start again")
        XCTAssertEqual(SharedFailure(call: "event", status: 3).description, "event returned 3", "A bridge failure names its call and status")

        store.diagnose("by hand")
        store.diagnoseOnce("once")
        store.diagnoseOnce("once")
        XCTAssertEqual(store.diagnostics.last, "by hand", "A diagnostic found while drawing waits for the pass to end")
        TestResources.settle()
        XCTAssertEqual(store.diagnostics.suffix(2), ["by hand", "once"], "A repeated diagnostic is added once")
    }

    func testTheStandardAdaptersCoverTheCapabilitiesThisHostAnswers() {
        let kinds = SharedStore.standardAdapters(store: StoreAdapter(root: FileManager.default.temporaryDirectory)).flatMap(\.kinds)
        for kind in ["run", "http", "store-read", "choose-file", "save-file", "reveal", "host-call", "list-directories", "read-texts", "fingerprint", "recognise", "measure-folders"] {
            XCTAssertTrue(kinds.contains(kind), "This host answers \(kind)")
        }
        XCTAssertFalse(kinds.contains("animate"), "The store itself answers animate")
    }
}
