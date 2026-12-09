import AppKit
import AVKit
import SwiftUI
import XCTest

@testable import OspreyShared

// The leaves that draw what the application names rather than words ([UI-COMPONENTS-MEDIA],
// [UI-COMPONENTS-BOARD]), the panels a chooser opens ([NATIVE-SHM-ASK]) and the frame clock an
// `animate` ask turns on ([UI-SCENE]): each drawn or answered as an application's frames drive them.

@MainActor
final class MediaBoardPanelsTests: RenderingTestCase {
    private var folder: URL!

    override func setUp() async throws {
        try await super.setUp()
        folder = FileManager.default.temporaryDirectory.appendingPathComponent("media-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: folder.appendingPathComponent("media"), withIntermediateDirectories: true)
        Bundled.appFolder = folder
    }

    override func tearDown() async throws {
        Bundled.appFolder = nil
        try? FileManager.default.removeItem(at: folder)
        try await super.tearDown()
    }

    private func node(_ kind: String, _ fields: [String: Tree]) -> Tree {
        .object(fields.merging(["kind": .string(kind)]) { _, kind in kind })
    }

    /// A solid `width` by `height` picture at `path` inside the application folder.
    private func picture(_ path: String, width: Int = 64, height: Int = 48) throws {
        let image = try XCTUnwrap(NSBitmapImageRep(bitmapDataPlanes: nil, pixelsWide: width, pixelsHigh: height, bitsPerSample: 8, samplesPerPixel: 4,
                                                   hasAlpha: true, isPlanar: false, colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0))
        for y in 0..<height { for x in 0..<width { image.setColor(NSColor(deviceRed: 0.8, green: 0.2, blue: 0.1, alpha: 1), atX: x, y: y) } }
        try XCTUnwrap(image.representation(using: .png, properties: [:])).write(to: folder.appendingPathComponent(path))
    }

    /// How many sampled pixels of `view` drawn at `width` by `height` are far from white; drawn off-window,
    /// where a clipped picture keeps its pixels.
    private func ink(_ view: some View, width: CGFloat = 480, height: CGFloat = 320) throws -> Int {
        let framed = view.environment(\.colorScheme, .light).frame(width: width, height: height, alignment: .topLeading).background(Color.white)
        let bitmap = try TestResources.rendered(framed)
        var inked = 0
        for y in stride(from: 0, to: bitmap.pixelsHigh, by: 2) {
            for x in stride(from: 0, to: bitmap.pixelsWide, by: 2) {
                guard let colour = bitmap.colorAt(x: x, y: y)?.usingColorSpace(.sRGB) else { continue }
                if (colour.redComponent + colour.greenComponent + colour.blueComponent) / 3 < 0.9 { inked += 1 }
            }
        }
        return inked
    }

    func testPicturesAndFilmsResolveInsideTheirFolderAndSayWhenMissing() throws {
        try picture("media/still.png")
        XCTAssertNotNil(Bundled.url("media/still.png"), "A picture in the application folder resolves")
        for escaping in ["", "/etc/passwd", "../outside.png", "media/../../outside.png"] {
            XCTAssertNil(Bundled.url(escaping), "\(escaping) is refused: empty, absolute or escaping")
        }
        XCTAssertNil(Bundled.image("media/absent.png"), "A picture that is not there has no image")

        let still = node("image", ["source": .string("media/still.png"), "alt": .string("A red still"), "width": .number(200), "height": .number(150)])
        let drawn = try ink(NodeView(node: still, drawing: Fixtures.drawing()))
        XCTAssertGreaterThan(drawn, 500, "The picture is drawn at its authored size")
        let missing = node("image", ["source": .string("media/absent.png"), "alt": .string("Gone"), "width": .number(200), "height": .number(150)])
        let note = try ink(NodeView(node: missing, drawing: Fixtures.drawing()))
        XCTAssertGreaterThan(note, 0, "A missing picture draws its note")
        XCTAssertLessThan(note, drawn, "The note is smaller than the picture")

        let film = node("video", ["source": .string("media/film.mp4"), "captions": .string("media/film.vtt"), "alt": .string("A film"),
                                  "width": .number(200), "height": .number(150), "seconds": .number(83)])
        XCTAssertGreaterThan(try ink(NodeView(node: film, drawing: Fixtures.drawing())), 0, "A film shows its poster and play control")
    }

    func testAFilmThePlayerCannotDecodeIsReportedAndItsCaptionsFollowTheClock() throws {
        let file = folder.appendingPathComponent("media/broken.mp4")
        try Data("not a film at all".utf8).write(to: file)
        let player = AVPlayer(url: file)
        var reported: [String] = []
        let cues = try FilmCaptions.parse("WEBVTT\n\n00:00.000 --> 00:10.000\nOpening words")
        XCTAssertEqual(FilmCaptions.text(cues, at: 0), "Opening words")
        let (_, window) = TestResources.hosted(FilmPlayer(player: player, cues: cues) { reported.append($0) }, width: 480, height: 270)
        defer { window.close() }
        let deadline = Date().addingTimeInterval(10)
        while reported.isEmpty, Date() < deadline { TestResources.settle(0.1) }
        XCTAssertEqual(reported.count, 1, "A film that cannot be decoded is reported once, when the player gives up")
        XCTAssertFalse(reported.first?.isEmpty ?? true, "The report says why")
        XCTAssertEqual(player.currentItem?.status, .failed)
    }

    func testCaptionsParseEveryWellFormedTrackAndRefuseEveryBrokenOne() throws {
        let cues = try FilmCaptions.parse("\u{FEFF}WEBVTT - film\r\n\r\nNOTE a note\r\n\r\n1\r\n00:01.000 --> 00:02.500 align:center\r\nFish &amp; chips\r\n\r\n01:00:00.000 --> 01:00:01.000\r\n&lt;hi&gt;&nbsp;")
        XCTAssertEqual(cues, [FilmCue(start: 1, end: 2.5, text: "Fish & chips"), FilmCue(start: 3600, end: 3601, text: "<hi>\u{00A0}")])
        XCTAssertEqual(FilmCaptions.text(cues, at: 1.5), "Fish & chips", "The cue that spans the moment shows")
        XCTAssertEqual(FilmCaptions.text(cues, at: 2.5), "", "A cue ends before its end time")
        XCTAssertEqual(try FilmCaptions.parse("WEBVTT\t\n\n00:00.000 --> 00:01.000\nTab header").count, 1)

        let broken: [(String, String)] = [
            ("NOT VTT\n\n00:00.000 --> 00:01.000\nx", "Missing WEBVTT header"),
            ("WEBVTT\n\nNOTE only", "The caption track has no cues"),
            ("WEBVTT\n\nno timing here", "Invalid caption timing"),
            ("WEBVTT\n\na\nb\n00:00.000 --> 00:01.000\nlate timing", "Invalid caption timing"),
            ("WEBVTT\n\n00:00.000 --> \nx", "Invalid caption timing"),
            ("WEBVTT\n\nmm:00.000 --> 00:01.000\nx", "Invalid caption timestamp"),
            ("WEBVTT\n\n1:2:3:4 --> 00:01.000\nx", "Invalid caption timestamp"),
            ("WEBVTT\n\n00:61.000 --> 00:62.000\nx", "Invalid caption timestamp"),
            ("WEBVTT\n\n-1:00:00.000 --> 00:01.000\nx", "Invalid caption timestamp"),
            ("WEBVTT\n\n00:02.000 --> 00:01.000\nbackwards", "Invalid or unsupported caption cue"),
            ("WEBVTT\n\n00:00.000 --> 00:01.000\n<b>bold</b>", "Invalid or unsupported caption cue"),
            ("WEBVTT\n\n00:00.000 --> 00:01.000", "Invalid or unsupported caption cue"),
            ("WEBVTT\n\n" + String(repeating: "x", count: 65536), "Captions exceed 64 KiB"),
        ]
        for (source, why) in broken {
            XCTAssertThrowsError(try FilmCaptions.parse(source), why) { error in
                XCTAssertEqual(error.localizedDescription, why, "\(source.prefix(40)) is refused as \(why)")
            }
        }
        XCTAssertThrowsError(try FilmCaptions.load("../escape.vtt")) { XCTAssertEqual($0.localizedDescription, "Invalid caption path") }
        try "WEBVTT\n\n00:00.000 --> 00:01.000\nOn disk".write(to: folder.appendingPathComponent("media/film.vtt"), atomically: true, encoding: .utf8)
        XCTAssertEqual(try FilmCaptions.load("media/film.vtt").map(\.text), ["On disk"])
    }

    func testTheBoardDrawsItsStrokesOverItsBackdropAtItsCamera() throws {
        let slices = SliceStore.shared
        let store = RegionStore(shared: SharedStore(adapters: [], slices: slices))
        slices.write("board", #"{"size": {"width": 400, "height": 300}, "view": {"x": 10, "y": -5, "scale": 150}}"#)
        slices.write("board:0", #"{"points": [[20, 20], [200, 150], [380, 280]], "width": 8, "at": 1}"#)
        slices.write("board:1", #"{"points": [[100, 40]], "width": 12, "at": 2}"#)
        slices.write("board:2", "not a stroke")
        try picture("media/backdrop.png", width: 40, height: 30)
        let theme = Fixtures.resolver([("chalk", "#102030"), ("accent", "#2060C0"), ("board", "#F0E0C0")])

        func board(_ fields: [String: Tree], fade: Bool = false, dark: Bool = false) throws -> Int {
            var inherited = Inherited()
            inherited.fadeBackdrop = fade
            let view = NodeView(node: node("board", fields.merging(["slice": .string("board"), "event": .number(1), "panEvent": .number(2)]) { $1 }),
                                drawing: Fixtures.drawing())
                .environmentObject(store)
                .environment(\.ospreyTheme, theme)
                .environment(\.ospreyInherited, inherited)
                .environment(\.colorScheme, dark ? .dark : .light)
            return try ink(view)
        }

        let bare = try board(["count": .number(0)])
        let stroked = try board(["count": .number(3)])
        XCTAssertGreaterThan(stroked, 0, "The board's strokes are drawn")
        let backed = try board(["count": .number(3), "backdrop": .string("media/backdrop.png")])
        XCTAssertGreaterThan(backed, 0, "A backdrop board draws")
        XCTAssertGreaterThan(backed, stroked / 2, "The backdrop's picture fills the board where its colour was")
        XCTAssertGreaterThan(try board(["count": .number(3), "backdrop": .string("media/backdrop.png")], fade: true), 0, "A faded backdrop still draws")
        XCTAssertGreaterThan(try board(["count": .number(2), "lasso": .bool(true), "panning": .bool(true)], dark: true), 0, "A dark board draws")
        XCTAssertGreaterThanOrEqual(stroked, bare, "Strokes only add ink")
        slices.write("board", "no frame")
        XCTAssertGreaterThan(try board(["count": .number(1)]), 0, "A board with no frame metadata takes the default size")
    }

    func testChoosersAnswerWithThePathAndKeepOrWriteTheSliceTheyName() async throws {
        let slices = SliceStore()
        let chosen = folder.appendingPathComponent("chosen.txt")
        try "chosen words".write(to: chosen, atomically: true, encoding: .utf8)
        let saved = folder.appendingPathComponent("saved.txt")
        func adapter(_ path: String) -> DocumentAdapter { DocumentAdapter(panel: { _ in path }) }
        func ask(_ code: Int64, _ fields: [AskField]) -> Ask { Ask(code: code, ticket: "t", fields: fields) }
        func refuses(_ path: String, _ request: Ask) async -> Bool {
            do {
                _ = try await adapter(path).perform(request, slices: slices)
                return false
            } catch { return true }
        }

        XCTAssertEqual(DocumentAdapter().kinds, ["choose-file", "choose-folder", "save-file"])
        let open = ask(13, [.init(field: 1, number: 0, text: "txt"), .init(field: 2, number: 64, text: ""), .init(field: 3, number: 0, text: "picked")])
        let picked = try await adapter(chosen.path).perform(open, slices: slices)
        XCTAssertEqual(picked, .bare(chosen.path))
        XCTAssertEqual(slices.text("picked"), "chosen words", "The chosen file's words are kept in its slice")
        let cancelled = try await adapter("").perform(open, slices: slices)
        XCTAssertEqual(cancelled, .bare(""), "A cancelled panel completes empty")

        let small = ask(13, [.init(field: 2, number: 4, text: ""), .init(field: 3, number: 0, text: "picked")])
        let zero = ask(13, [.init(field: 2, number: 0, text: ""), .init(field: 3, number: 0, text: "picked")])
        let place = try await adapter(folder.path).perform(ask(14, []), slices: slices)
        XCTAssertEqual(place, .bare(folder.path), "A folder chooser answers its path")

        slices.write("export", "exported words")
        let save = ask(15, [.init(field: 1, number: 0, text: "saved.txt"), .init(field: 2, number: 0, text: "export")])
        let written = try await adapter(saved.path).perform(save, slices: slices)
        XCTAssertEqual(written, .bare(saved.path))
        XCTAssertEqual(try String(contentsOf: saved, encoding: .utf8), "exported words", "The slice is written where the person chose")
        let absent = ask(15, [.init(field: 2, number: 0, text: "never-written")])
        let refusals = [
            (chosen.path, small, "A file past its limit is refused"),
            (chosen.path, zero, "A zero limit is refused"),
            (chosen.path, ask(13, []), "A chooser with no limit is refused"),
            (saved.path, absent, "Saving a slice that was never written is refused"),
            (saved.path, ask(15, []), "Saving with no slice is refused"),
        ]
        for (path, request, why) in refusals {
            let refused = await refuses(path, request)
            XCTAssertTrue(refused, why)
        }

        let file = try XCTUnwrap(DocumentAdapter.panel(ask(13, [.init(field: 1, number: 0, text: "txt"), .init(field: 1, number: 0, text: "md")])) as? NSOpenPanel, "A file chooser opens")
        XCTAssertEqual([file.canChooseFiles, file.canChooseDirectories, file.allowsMultipleSelection], [true, false, false], "One file, never a folder")
        XCTAssertEqual(file.allowedContentTypes.map(\.preferredFilenameExtension), ["txt", "md"], "Of the asked types, by extension")
        let shelf = try XCTUnwrap(DocumentAdapter.panel(ask(14, [.init(field: 1, number: 0, text: "txt")])) as? NSOpenPanel, "A folder chooser opens")
        XCTAssertEqual([shelf.canChooseFiles, shelf.canChooseDirectories, shelf.allowsMultipleSelection], [false, true, false], "One folder, never a file")
        XCTAssertTrue(shelf.allowedContentTypes.isEmpty, "A folder has no file types")
        let saving = DocumentAdapter.panel(save)
        XCTAssertFalse(saving is NSOpenPanel, "Saving opens a save panel")
        XCTAssertEqual(saving.nameFieldStringValue, "saved.txt", "It offers the name the ask gives")
        XCTAssertEqual(DocumentAdapter.panel(ask(15, [])).nameFieldStringValue, "", "An unnamed save offers no name")
    }

    func testTheFrameClockTicksOnlyWhileItRuns() throws {
        var refresh: SharedClock.Tick?
        var starts = 0
        var stops = 0
        let clock = SharedClock { tick in
            starts += 1
            refresh = tick
            return { stops += 1 }
        }
        var ticks: [Double] = []
        clock.onTick = { ticks.append($0) }
        clock.setRunning(true)
        clock.setRunning(true)
        let deliver = try XCTUnwrap(refresh)
        for timestamp in [1.0, 1.03125, 2.0] { deliver(timestamp) }
        XCTAssertEqual(ticks, [1.0 / 60, 0.03125, 0.1])
        XCTAssertEqual(starts, 1)
        clock.setRunning(false)
        clock.setRunning(false)
        deliver(3)
        XCTAssertEqual(stops, 1)
        XCTAssertEqual(ticks.count, 3, "A stopped clock is silent")
        clock.setRunning(true)
        try XCTUnwrap(refresh)(4)
        XCTAssertEqual(ticks, [1.0 / 60, 0.03125, 0.1, 1.0 / 60])
        XCTAssertEqual(starts, 2)
        clock.setRunning(false)
        XCTAssertEqual(stops, 2)
        do {
            let transient = SharedClock { _ in { stops += 1 } }
            transient.setRunning(true)
        }
        XCTAssertEqual(stops, 3, "Releasing the clock invalidates its active display link")
    }

    func testShimmeringAndSharedPictureRender() throws {
        XCTAssertGreaterThan(try ink(Shimmering(text: "Thinking..."), width: 200, height: 60), 0, "Shimmering draws its text")
        for source in ["", "https://example.test/a.png", "/tmp/local-picture.png"] {
            _ = try ink(SharedPicture(source: source), width: 40, height: 40)
        }
    }
}
