import SwiftUI
import XCTest

@testable import OspreyShared

// What a hand does on a drawing surface is said to the application as typed events ([UI-COMPONENTS-BOARD],
// [NATIVE-SHM-SCENE]): a drag on the board sends each point in board units and then the finished stroke, a
// Shift-held lasso the strokes it encloses, a camera drag only its final offsets; a scene names the keys its
// contract admits and an accessible element presses where a hand would.

@MainActor
final class PointerInputTests: XCTestCase {
    private func board(_ fields: [String: Tree] = [:]) -> Tree {
        .object(fields.merging(["kind": .string("board"), "event": .number(7), "panEvent": .number(9)]) { $1 })
    }

    private func stroke(_ points: [[Int]]) -> Stroke { Stroke(points: points, width: 3, at: 0) }

    func testABoardDragSaysEachPointThenItsStrokeALassoItsEnclosedStrokesAndACameraItsOffsets() {
        let at = Date(timeIntervalSince1970: 1_700_000_000.25)
        var pen = BoardPen()
        let offset = CGPoint(x: 20, y: 10)
        let points = [CGPoint(x: 20, y: 10), CGPoint(x: 41, y: 31), CGPoint(x: 120, y: 90)]
        let said = points.flatMap { pen.moved(to: $0, by: .zero, on: board(), offset: offset, scale: 2, shift: true) }
        XCTAssertEqual(said, [Touch(kind: TouchKind.point, x: 0, y: 0), Touch(kind: TouchKind.point, x: 11, y: 11),
                              Touch(kind: TouchKind.point, x: 50, y: 40)], "Each point arrives in board units, rounded; Shift without a lasso still draws")
        XCTAssertEqual(pen.live, [CGPoint(x: 0, y: 0), CGPoint(x: 10.5, y: 10.5), CGPoint(x: 50, y: 40)])
        XCTAssertFalse(pen.selecting)
        XCTAssertEqual(pen.ended(on: board(), strokes: [], camera: nil, scale: 2, at: at),
                       [Touch(kind: TouchKind.stroke, ordinal: 7, x: 3, y: 1_700_000_000_250)], "The finish carries the stroke's width and the clock")
        XCTAssertTrue(pen.live.isEmpty, "A finished stroke leaves nothing in progress")
        XCTAssertEqual(pen.ended(on: board(), strokes: [], camera: nil, scale: 2, at: at), [], "Letting go of nothing says nothing")

        let strokes = [stroke([[5, 5], [6, 6]]), stroke([[90, 90]]), stroke([[15, 2], [40, 40]]), stroke([])]
        let lasso = board(["lasso": .bool(true)])
        let loop = [CGPoint(x: 0, y: 0), CGPoint(x: 20, y: 0), CGPoint(x: 20, y: 20), CGPoint(x: 0, y: 20)]
        XCTAssertEqual(loop.flatMap { pen.moved(to: $0, by: .zero, on: lasso, offset: .zero, scale: 1, shift: true) }, [],
                       "A lasso's points are not strokes")
        XCTAssertTrue(pen.selecting)
        XCTAssertEqual(pen.ended(on: lasso, strokes: strokes, camera: nil, scale: 1, at: at),
                       [Touch(kind: TouchKind.enclose, ordinal: 0), Touch(kind: TouchKind.enclose, ordinal: 2)], "Each stroke with a point inside is enclosed")
        XCTAssertFalse(pen.selecting, "The lasso closes when it is let go")
        XCTAssertEqual(pen.moved(to: CGPoint(x: 3, y: 4), by: .zero, on: lasso, offset: .zero, scale: 1, shift: false),
                       [Touch(kind: TouchKind.point, x: 3, y: 4)], "Without Shift a lasso board draws")
        XCTAssertEqual(pen.moved(to: CGPoint(x: 9, y: 9), by: .zero, on: lasso, offset: .zero, scale: 1, shift: true),
                       [Touch(kind: TouchKind.point, x: 9, y: 9)], "Shift pressed mid-stroke does not turn it into a lasso")
        XCTAssertEqual(pen.ended(on: lasso, strokes: strokes, camera: nil, scale: 1, at: at).map(\.kind), [TouchKind.stroke])

        let camera = board(["panning": .bool(true)])
        for translation in [CGSize(width: 10, height: 4), CGSize(width: 41, height: -19)] {
            XCTAssertEqual(pen.moved(to: CGPoint(x: 300, y: 300), by: translation, on: camera, offset: .zero, scale: 2, shift: false), [],
                           "A camera drag says nothing until it ends")
        }
        XCTAssertEqual(pen.translation, CGSize(width: 41, height: -19), "The drawn board follows the camera drag")
        XCTAssertTrue(pen.live.isEmpty, "A camera drag draws no stroke")
        XCTAssertEqual(pen.ended(on: camera, strokes: strokes, camera: BoardFrame.Camera(x: 100, y: -50, scale: 200), scale: 2, at: at),
                       [Touch.control(9, "121,-60")], "Its final absolute offsets, in board units")
        XCTAssertEqual(pen.translation, .zero)
        _ = pen.moved(to: .zero, by: CGSize(width: -7, height: 7), on: camera, offset: .zero, scale: 1, shift: false)
        XCTAssertEqual(pen.ended(on: camera, strokes: [], camera: nil, scale: 1, at: at), [Touch.control(9, "-7,7")], "An untold camera starts at the origin")
    }

    func testASceneNamesOnlyItsContractsKeysAndAnElementPressesWhereAHandWould() {
        let named = ["\u{F700}": "up", "\u{F701}": "down", "\u{F702}": "left", "\u{F703}": "right", " ": "space", "\r": "enter",
                     "\u{1B}": "escape", "\t": "tab", "\u{7F}": "backspace", "a": "a", "z": "z", "0": "0", "9": "9", "q": "q"]
        for (typed, name) in named { XCTAssertEqual(SharedCanvas.keyName(typed), name, "\(typed.debugDescription) is \(name)") }
        for refused in ["", "A", "Z", "é", "ab", "!", "\u{F704}", "/", "`", "{", ":"] {
            XCTAssertNil(SharedCanvas.keyName(refused), "\(refused.debugDescription) is outside the contract")
        }

        let button = SceneAccess(role: .button, label: "Go", x: 10, y: 20, w: 40, h: 10, value: 0, min: 0, max: 0, selected: false)
        XCTAssertEqual(button.presses(3, value: nil), [Touch.pointer(3, x: 30, y: 25, down: true, shift: false),
                                                       Touch.pointer(3, x: 30, y: 25, down: false, shift: false)], "A button presses at its centre")
        let slider = SceneAccess(role: .slider, label: "Speed", x: 0, y: 0, w: 100, h: 8, value: 5, min: 0, max: 10, selected: false)
        for (value, x) in [(5.0, 50.0), (0, 0), (10, 100), (2.5, 25), (-4, 0), (99, 100)] {
            XCTAssertEqual(slider.presses(1, value: value).map(\.x), [x, x], "\(value) presses at \(x) along the slider")
        }
        XCTAssertEqual(slider.presses(1, value: 3).map(\.down), [true, false], "A press, then its release")
        let flat = SceneAccess(role: .slider, label: "Flat", x: 0, y: 0, w: 10, h: 2, value: 1, min: 1, max: 1, selected: false)
        XCTAssertEqual(flat.presses(2, value: 1).first?.x, 0, "A slider with no range presses at its start, not by dividing by nothing")
    }
}
