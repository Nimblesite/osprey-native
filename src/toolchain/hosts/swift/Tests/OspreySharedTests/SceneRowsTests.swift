import XCTest

@testable import OspreyShared

// A scene's rows are read back exactly as the application wrote them ([NATIVE-SHM-SCENE]): a strip
// with its points, a sprite by atlas index, glyphs and lettering with their words, weight and anchor;
// a row the contract does not name, a sprite before the atlas, an anchor past the right, a role
// nobody plays or a count past the rows refuses the whole frame by name.

@MainActor
final class SceneRowsTests: XCTestCase {
    /// A canvas with a scene whose shape rows `shapes` writes after its head.
    private func scene(_ shapes: (FrameWire) -> Void) throws -> SharedScene {
        let wire = canvas()
        shapes(wire)
        return try XCTUnwrap(try wire.read().scenes[1], "The canvas has its scene")
    }

    private func canvas() -> FrameWire {
        let wire = FrameWire()
        wire.row(SharedKind.column.rawValue)
        wire.row(SharedKind.canvas.rawValue, parent: 0, action: 1)
        wire.shape(SceneCode.scene, index: 1, (300, 200, 2, 0, 0))
        return wire
    }

    /// Why the frame `shapes` writes is refused.
    private func refusal(_ shapes: (FrameWire) -> Void) -> String? {
        let wire = canvas()
        shapes(wire)
        do {
            _ = try wire.read()
            return nil
        } catch let refused as SharedRefusal {
            return refused.why
        } catch {
            return "\(error)"
        }
    }

    func testEveryShapeKindIsReadBackAsWrittenAndABadRowRefusesTheFrame() throws {
        let read = try scene { wire in
            wire.shape(2, index: 3, (0, 0, 4.5, 0, 0), colour: 0x1122_33FF, depth: 2)
            wire.shape(SceneCode.point, (1, 2, 0, 0, 0))
            wire.shape(SceneCode.point, (3, 4, 0, 0, 0))
            wire.shape(SceneCode.point, (5, 6, 0, 0, 0))
            wire.shape(3, index: 1, (10, 20, 30, 40, 0.5), colour: 0xFFFF_FF80, depth: 3)
            wire.shape(4, (7, 8, 16, 0, 0), colour: 0x0000_00FF, depth: 4, words: "Score 12")
            for anchor in Int64(0)...2 {
                wire.shape(6, index: anchor, (50, 60, 18, 700, 0), colour: 0xAA00_00FF, depth: 5, words: "Anchor \(anchor)")
            }
        }
        XCTAssertEqual(read.width, 300)
        XCTAssertEqual(read.height, 200)
        XCTAssertEqual(read.zoom, 2)
        XCTAssertEqual(read.shapes.count, 6)
        guard case let .strip(points, colour, stroke, depth) = read.shapes[0] else { return XCTFail("A strip") }
        XCTAssertEqual(points.map(\.0), [1, 3, 5])
        XCTAssertEqual(points.map(\.1), [2, 4, 6])
        XCTAssertEqual([Double(colour), stroke, depth], [Double(0x1122_33FF), 4.5, 2])
        guard case let .sprite(atlas, x, y, w, h, angle, tint, spriteDepth) = read.shapes[1] else { return XCTFail("A sprite") }
        XCTAssertEqual(atlas, 1)
        XCTAssertEqual([x, y, w, h, angle, spriteDepth], [10, 20, 30, 40, 0.5, 3])
        XCTAssertEqual(tint, 0xFFFF_FF80)
        guard case let .glyphs(text, gx, gy, size, glyphColour, glyphDepth) = read.shapes[2] else { return XCTFail("Glyphs") }
        XCTAssertEqual(text, "Score 12")
        XCTAssertEqual([gx, gy, size, glyphDepth], [7, 8, 16, 4])
        XCTAssertEqual(glyphColour, 0x0000_00FF)
        for anchor in 0...2 {
            guard case let .lettering(words, lx, ly, letterSize, ink, letterDepth, placed, weight) = read.shapes[3 + anchor] else { return XCTFail("Lettering") }
            XCTAssertEqual(words, "Anchor \(anchor)")
            XCTAssertEqual([lx, ly, letterSize, letterDepth, weight], [50, 60, 18, 5, 700])
            XCTAssertEqual(ink, 0xAA00_00FF)
            XCTAssertEqual(placed, UInt8(anchor), "Lettering keeps its anchor")
        }

        let refusals: [(String, (FrameWire) -> Void)] = [
            ("a sprite index below zero", { $0.shape(3, index: -1) }),
            ("an unknown lettering anchor", { $0.shape(6, index: 3, words: "Past the right") }),
            ("an unknown lettering anchor", { $0.shape(6, index: -1, words: "Before the left") }),
            ("an unknown scene code 99", { $0.shape(99) }),
            ("a scene count that runs past its rows", { $0.shape(2, index: 4); $0.shape(SceneCode.point, (1, 1, 0, 0, 0)) }),
            ("a scene count that runs past its rows", { $0.shape(2, index: -1) }),
            ("scene row 2 should have code 7", { $0.shape(2, index: 1); $0.shape(0) }),
            ("an unknown accessible role", { $0.shape(SceneCode.element, index: 9, words: "Nobody"); $0.shape(SceneCode.point) }),
            ("scene row 2 should have code 7", { $0.shape(SceneCode.element, index: 0, words: "No range"); $0.shape(0) }),
        ]
        for (why, rows) in refusals {
            XCTAssertEqual(refusal(rows), why, "The frame is refused: \(why)")
        }
    }
}
