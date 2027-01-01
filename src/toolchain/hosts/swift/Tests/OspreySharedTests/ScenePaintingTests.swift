import AppKit
import SwiftUI
import XCTest

@testable import OspreyShared

// A canvas's checked scene painted as [NATIVE-SHM-SCENE] says: every shape at its place and colour,
// back to front by depth, every path step, outline and paint, sprites from the atlas or their
// placeholder, at a fitted, capped or fixed zoom.

@MainActor
final class ScenePaintingTests: RenderingTestCase {
    private func scene(_ shapes: [SceneShape], width: Double = 200, height: Double = 150, zoom: Double = 0, atlas: [String] = []) -> SharedScene {
        SharedScene(width: width, height: height, zoom: zoom, atlas: atlas, shapes: shapes, access: [])
    }

    /// The scene painted into a `width` by `height` canvas on white, off-window.
    /// Scene units are canvas points here: a fixed zoom of one.
    private func painted(_ scene: SharedScene, width: CGFloat = 400, height: CGFloat = 300) throws -> NSBitmapImageRep {
        let transform = SharedTransform(size: CGSize(width: width, height: height), scene: scene)
        let canvas = Canvas { context, _ in SharedScenePainter(scene: scene, transform: transform).draw(in: context) }
            .frame(width: width, height: height)
            .background(Color.white)
        return try TestResources.rendered(canvas)
    }

    /// The colour at (`x`, `y`) in canvas points, as red, green and blue bytes.
    private func colour(_ bitmap: NSBitmapImageRep, _ x: CGFloat, _ y: CGFloat) throws -> [Int] {
        let scale = CGFloat(bitmap.pixelsWide) / bitmap.size.width
        let pixel = try TestResources.pixel(bitmap, Int(x * scale), Int(y * scale))
        return [pixel.redComponent, pixel.greenComponent, pixel.blueComponent].map { Int(($0 * 255).rounded()) }
    }

    private func near(_ actual: [Int], _ expected: [Int], _ why: String, tolerance: Int = 60, line: UInt = #line) {
        XCTAssertTrue(zip(actual, expected).allSatisfy { abs($0 - $1) <= tolerance }, "\(why): \(actual) is not \(expected)", line: line)
    }

    func testTheTransformFitsCapsOrFixesTheZoomAndMapsThePointerBack() {
        let size = CGSize(width: 400, height: 300)
        let fit = SharedTransform(size: size, scene: scene([], zoom: 0))
        XCTAssertEqual(fit.scale, 2, "A zero zoom fits the scene whole")
        XCTAssertEqual(fit.viewed.width, 200)
        XCTAssertEqual(fit.viewed.height, 150)
        XCTAssertEqual(SharedTransform(size: size, scene: scene([], zoom: 1.5)).scale, 1.5, "A positive zoom under the fit is kept")
        XCTAssertEqual(SharedTransform(size: size, scene: scene([], zoom: 9)).scale, 2, "A positive zoom is capped at the fit")
        XCTAssertEqual(SharedTransform(size: size, scene: scene([], zoom: -3)).scale, 3, "A negative zoom fixes the scale")
        let pixels = SharedTransform(size: size, scene: scene([], width: 0, height: 0))
        XCTAssertEqual(pixels.scale, 1, "An unsized scene is in window pixels")
        XCTAssertEqual(pixels.viewed.width, 400)
        XCTAssertEqual(fit.point(10), 20)
        let back = fit.scene(CGPoint(x: 100, y: 60))
        XCTAssertEqual(back.x, 50)
        XCTAssertEqual(back.y, 30)
    }

    /// A fitted scene is drawn at the one scale the pointer reads it back with: every shape, path,
    /// move and stroke lands where a press on it reports, as the FerroUI host draws it.
    func testAFittedSceneDrawsWhereThePointerReadsIt() throws {
        let red: UInt32 = 0xFF00_00FF, black: UInt32 = 0x0000_00FF
        let square: [SceneStep] = [.move(0, 0), .line(10, 0), .line(10, 10), .line(0, 10), .close]
        let fitted = scene([
            .rect(x: 30, y: 30, w: 20, h: 20, angle: 0, colour: red, depth: 0),
            .disc(x: 150, y: 30, radius: 10, colour: black, depth: 0),
            .strip(points: [(10, 100), (60, 100)], colour: black, stroke: 4, depth: 0),
            .path(steps: square, outline: .fill, paint: .solid(.rgb(0, 0, 1, 1)), moved: (100, 100, 2), depth: 0),
        ])
        let transform = SharedTransform(size: CGSize(width: 400, height: 300), scene: fitted)
        XCTAssertEqual(transform.scale, 2)
        let bitmap = try painted(fitted)
        for (x, y, expected, what) in [(30.0, 30.0, [255, 0, 0], "the rect's centre"), (38, 38, [255, 0, 0], "inside the rect's corner"),
                                       (45, 45, [255, 255, 255], "past the rect"), (150, 30, [0, 0, 0], "the disc's centre"),
                                       (165, 30, [255, 255, 255], "past the disc"), (35, 101, [0, 0, 0], "on the strip"),
                                       (35, 104, [255, 255, 255], "beside the strip's width"), (110, 110, [0, 0, 255], "inside the moved, scaled path"),
                                       (125, 125, [255, 255, 255], "past the moved, scaled path")] {
            let window = CGPoint(x: transform.point(x), y: transform.point(y))
            let read = transform.scene(window)
            XCTAssertEqual(read.x, x, "The pointer reads \(what) back where it is")
            XCTAssertEqual(read.y, y)
            near(try colour(bitmap, window.x, window.y), expected, "At \(what), the press and the paint agree")
        }
    }

    func testEveryShapeDrawsAtItsPlaceAndColourBackToFrontByDepth() throws {
        let red: UInt32 = 0xFF00_00FF, blue: UInt32 = 0x0000_FFFF, green: UInt32 = 0x00A0_00FF, black: UInt32 = 0x0000_00FF
        let shapes: [SceneShape] = [
            .rect(x: 30, y: 30, w: 40, h: 40, angle: 0, colour: blue, depth: 2),
            .rect(x: 30, y: 30, w: 40, h: 40, angle: 0, colour: red, depth: 1),
            .disc(x: 100, y: 30, radius: 15, colour: green, depth: 0),
            .strip(points: [(10, 100), (90, 100)], colour: black, stroke: 6, depth: 0),
            .strip(points: [(10, 120)], colour: black, stroke: 6, depth: 0),
            .rect(x: 160, y: 30, w: 30, h: 10, angle: .pi / 2, colour: red, depth: 0),
            .glyphs(text: "Glyphs", x: 110, y: 90, size: 12, colour: black, depth: 0),
            .lettering(text: "Left", x: 120, y: 110, size: 10, colour: black, depth: 0, anchor: 0, weight: 400),
            .lettering(text: "Centre", x: 150, y: 125, size: 10, colour: black, depth: 0, anchor: 1, weight: 700),
            .lettering(text: "Right", x: 195, y: 135, size: 10, colour: black, depth: 0, anchor: 2, weight: 300),
        ]
        let bitmap = try painted(scene(shapes, zoom: -1))
        near(try colour(bitmap, 30, 30), [0, 0, 255], "The deeper rect draws over the shallower one at the same place")
        near(try colour(bitmap, 100, 30), [0, 160, 0], "The disc is drawn at its centre")
        near(try colour(bitmap, 4, 100), [255, 255, 255], "Left of the strip is empty")
        near(try colour(bitmap, 50, 100), [0, 0, 0], "The strip is stroked between its points")
        near(try colour(bitmap, 50, 120), [255, 255, 255], "A strip of one point draws nothing")
        near(try colour(bitmap, 160, 20), [255, 0, 0], "The turned rect stands upright")
        near(try colour(bitmap, 148, 30), [255, 255, 255], "The turned rect is no longer wide")
        let ink = TestResources.pixels(bitmap) { ($0.redComponent + $0.greenComponent + $0.blueComponent) / 3 < 0.5 }
        XCTAssertGreaterThan(ink, 60, "Glyphs and lettering add their ink")
    }

    func testPathsReplayEveryStepThenTheirOwnMoveAndPaint() throws {
        let rgb = SceneTint.rgb(1, 0, 0, 1)
        let square: [SceneStep] = [.move(10, 10), .line(60, 10), .line(60, 60), .line(10, 60), .close]
        let curves: [SceneStep] = [.move(100, 10), .curve(to: (140, 10), control: (120, 0)), .cubic(to: (180, 50), first: (160, 10), second: (180, 30)),
                                   .arc(radii: (20, 20), rotation: 0, large: false, sweep: true, to: (140, 90)),
                                   .arc(radii: (30, 15), rotation: 30, large: true, sweep: false, to: (110, 70)),
                                   .arc(radii: (0, 0), rotation: 0, large: false, sweep: false, to: (100, 60)), .close]
        let shapes: [SceneShape] = [
            .path(steps: square, outline: .fill, paint: .solid(rgb), moved: nil, depth: 0),
            .path(steps: square, outline: .fill, paint: .solid(.hsl(1.0 / 3, 1, 0.5, 1)), moved: (0, 80, 1), depth: 0),
            .path(steps: square, outline: .fill, paint: .solid(.hsl(2.0 / 3 + 1, 1, 0.5, 1)), moved: (120, 100, 0.5), depth: 0),
            .path(steps: curves, outline: .stroke(width: 3, bevel: true, dashes: [4, 2]), paint: .solid(.rgb(0, 0, 0, 1)), moved: nil, depth: 0),
            .path(steps: [.polygon([(150, 100), (195, 100), (195, 145)], closed: true)], outline: .stroke(width: 2, bevel: false, dashes: []),
                  paint: .linear(angle: 45, from: (.rgb(1, 1, 0, 1), 0), to: (.hsl(0.5, 1, 0.5, 1), 1), oklab: true), moved: nil, depth: 0),
            .path(steps: [.polygon([(70, 120), (90, 120), (90, 140)], closed: false)], outline: .fill,
                  paint: .linear(angle: 0, from: (.rgb(0, 0, 1, 1), 0), to: (.rgb(0, 0, 1, 1), 1), oklab: false), moved: nil, depth: 0),
        ]
        let bitmap = try painted(scene(shapes, zoom: -1))
        near(try colour(bitmap, 35, 35), [255, 0, 0], "The square is filled red")
        near(try colour(bitmap, 35, 115), [0, 255, 0], "The moved square is filled green from its HSL")
        near(try colour(bitmap, 135, 115), [0, 0, 255], "The halved square, moved, is blue from an HSL past one turn")
        near(try colour(bitmap, 158, 128), [255, 255, 255], "The halved square ends at half its size")
        near(try colour(bitmap, 86, 125), [0, 0, 255], "The open polygon is still filled with its gradient")
        let dark = TestResources.pixels(bitmap) { $0.redComponent < 0.3 && $0.greenComponent < 0.3 && $0.blueComponent < 0.3 }
        XCTAssertGreaterThan(dark, 30, "The curves, cubic and arcs are stroked")
        for hue in stride(from: 0.0, through: 1.0, by: 1.0 / 6) {
            XCTAssertNotNil(SharedTints.colour(.hsl(hue, 0.5, 0.5, 1)), "Every sextant of the hue circle has a colour")
        }
    }

    func testSpritesDrawFromTheAtlasOrTheirPlaceholder() throws {
        let sprite = FileManager.default.temporaryDirectory.appendingPathComponent("sprite-\(UUID().uuidString).png")
        defer { try? FileManager.default.removeItem(at: sprite) }
        let image = try XCTUnwrap(NSBitmapImageRep(bitmapDataPlanes: nil, pixelsWide: 8, pixelsHigh: 8, bitsPerSample: 8, samplesPerPixel: 4, hasAlpha: true,
                                                   isPlanar: false, colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0))
        for y in 0..<8 { for x in 0..<8 { image.setColor(NSColor(deviceRed: 0, green: 0, blue: 0, alpha: 1), atX: x, y: y) } }
        try XCTUnwrap(image.representation(using: .png, properties: [:])).write(to: sprite)

        let white: UInt32 = 0xFFFF_FFFF
        let shapes: [SceneShape] = [
            .sprite(atlas: 0, x: 25, y: 25, w: 30, h: 30, angle: 0.2, tint: white, depth: 0),
            .sprite(atlas: 1, x: 75, y: 25, w: 30, h: 30, angle: 0, tint: white, depth: 0),
            .sprite(atlas: 2, x: 125, y: 25, w: 30, h: 30, angle: 0, tint: white, depth: 0),
            .sprite(atlas: 3, x: 175, y: 25, w: 30, h: 30, angle: 0, tint: white, depth: 0),
            .sprite(atlas: 4, x: 25, y: 100, w: 30, h: 30, angle: 0, tint: 0x8000_80FF, depth: 0),
        ]
        let bitmap = try painted(scene(shapes, zoom: -1, atlas: [sprite.path, "/nowhere/missing.png"]))
        near(try colour(bitmap, 25, 25), [0, 0, 0], "The atlas's sprite is drawn")
        near(try colour(bitmap, 75, 25), [255, 165, 0], "A sprite the atlas cannot load shows its index's placeholder", tolerance: 20)
        near(try colour(bitmap, 125, 25), [84, 171, 84], "A sprite past the atlas shows its index's placeholder", tolerance: 20)
        near(try colour(bitmap, 175, 25), [135, 207, 235], "Placeholders cycle by index", tolerance: 20)
        near(try colour(bitmap, 25, 100), [128, 0, 128], "A tinted placeholder takes its tint", tolerance: 40)
        XCTAssertNotNil(SharedSprites.shared.image(sprite.path), "A decoded sprite is held")
        XCTAssertNil(SharedSprites.shared.image("/nowhere/missing.png"), "A missing sprite stays missing")
    }
}
