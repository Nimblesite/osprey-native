import AppKit
import Foundation
import XCTest
@testable import OspreyShared

// A selection group's own rules, without an application: members order as the person
// reads them, a drag paints the span between its endpoints either way it runs, and the
// joined words carry one newline within a line and a blank line between blocks further
// apart ([UI-COMPONENTS-FRAMED]).
@MainActor
final class SelectionGroupTests: RenderingTestCase {
    private var window: NSWindow?

    override func setUp() async throws {
        window = NSWindow(contentRect: NSRect(x: -2000, y: -2000, width: 400, height: 600), styleMask: [.titled], backing: .buffered, defer: false)
    }

    override func tearDown() async throws {
        window?.orderOut(nil)
        window = nil
    }

    private func member(_ words: String, at origin: NSPoint, in group: SelectionGroup) -> SelectableTextView {
        let view = SelectableTextView(attributed: NSAttributedString(string: words, attributes: [.font: NSFont.systemFont(ofSize: 13)]))
        view.setFrameSize(NSSize(width: 300, height: 20))
        view.setFrameOrigin(origin)
        window?.contentView?.addSubview(view)
        group.register(view)
        view.group = group
        return view
    }

    func testMembersOrderTopToBottomThenLeftToRight() {
        let group = SelectionGroup()
        _ = member("lower", at: NSPoint(x: 0, y: 100), in: group)
        _ = member("left", at: NSPoint(x: 0, y: 400), in: group)
        let right = member("right", at: NSPoint(x: 120, y: 400), in: group)
        XCTAssertEqual(group.ordered.map(\.string), ["left", "right", "lower"])
        // A member that left the window is no longer part of the reading order.
        right.removeFromSuperview()
        XCTAssertEqual(group.ordered.map(\.string), ["left", "lower"])
    }

    func testADragPaintsTheSpanBetweenItsEndpointsEitherWayItRuns() {
        let group = SelectionGroup()
        let top = member("one two three", at: NSPoint(x: 0, y: 500), in: group)
        let bottom = member("four five six", at: NSPoint(x: 0, y: 480), in: group)
        group.begin(top, index: 4)
        group.drag(to: bottom, index: 5)
        XCTAssertEqual(group.selectedText, "two three\nfour ")
        // The same span, dragged upwards from the lower member.
        group.begin(bottom, index: 5)
        group.drag(to: top, index: 4)
        XCTAssertEqual(group.selectedText, "two three\nfour ")
        // A press at the lower member's end drags to a middle of the upper one.
        group.begin(bottom, index: 9)
        group.drag(to: top, index: 8)
        XCTAssertEqual(group.selectedText, "three\nfour five")
        group.selectAll()
        XCTAssertEqual(group.selectedText, "one two three\nfour five six")
    }

    func testBlocksFurtherApartThanALineJoinWithABlankLine() {
        let group = SelectionGroup()
        _ = member("one two three", at: NSPoint(x: 0, y: 500), in: group)
        _ = member("four five six", at: NSPoint(x: 0, y: 440), in: group)
        group.selectAll()
        XCTAssertEqual(group.selectedText, "one two three\n\nfour five six")
    }

    func testCopyLandsOnTheNamedPasteboardAndAPressWithoutADragClears() {
        let group = SelectionGroup()
        _ = member("one two three", at: NSPoint(x: 0, y: 500), in: group)
        _ = member("four five six", at: NSPoint(x: 0, y: 480), in: group)
        let board = NSPasteboard(name: NSPasteboard.Name("SelectionGroupTests"))
        board.clearContents()
        SelectionGroup.pasteboard = board
        defer { SelectionGroup.pasteboard = nil }
        group.selectAll()
        group.copySelection()
        XCTAssertEqual(board.string(forType: .string), "one two three\nfour five six")
        // A press without a drag leaves nothing selected, so a copy takes nothing new.
        group.begin(group.ordered[0], index: 2)
        XCTAssertEqual(group.selectedText, "")
        group.copySelection()
        XCTAssertEqual(board.string(forType: .string), "one two three\nfour five six")
    }

    func testTheNearestMemberBelowThePointerBoundsTheDrag() {
        let group = SelectionGroup()
        let top = member("one two three", at: NSPoint(x: 0, y: 500), in: group)
        let bottom = member("four five six", at: NSPoint(x: 0, y: 470), in: group)
        group.begin(top, index: 4)
        // A point between the two blocks, nearest the lower member, entered from above it.
        let target = group.target(at: NSPoint(x: 10, y: 493))
        XCTAssertEqual(target?.view === bottom, true)
        XCTAssertEqual(target?.index, 0)
        group.drag(to: target!.view, index: target!.index)
        XCTAssertEqual(group.selectedText, "two three")
    }

    /// A press of `clicks` on the middle of `words` in `view`, as the window delivers it.
    private func press(_ view: SelectableTextView, on words: String, clicks: Int) {
        let rect = view.glyphRect((view.string as NSString).range(of: words))
        let at = view.convert(NSPoint(x: rect.midX, y: rect.midY), to: nil)
        guard let event = NSEvent.mouseEvent(with: .leftMouseDown, location: at, modifierFlags: [], timestamp: 0, windowNumber: window?.windowNumber ?? 0,
                                             context: nil, eventNumber: 0, clickCount: clicks, pressure: 1) else { return XCTFail("No press") }
        view.mouseDown(with: event)
    }

    func testADoubleClickTakesAWordATripleClickALineAndNewWordsKeepThePaintWithinThem() throws {
        let group = SelectionGroup()
        let top = member("snake_case words, 42 times", at: NSPoint(x: 0, y: 500), in: group)
        let bottom = member("four five six", at: NSPoint(x: 0, y: 480), in: group)
        press(top, on: "words", clicks: 2)
        XCTAssertEqual(group.selectedText, "words", "A double click keeps to one word")
        press(top, on: "snake", clicks: 2)
        XCTAssertEqual(group.selectedText, "snake_case", "An underscore joins a word")
        press(bottom, on: "five", clicks: 3)
        XCTAssertEqual(group.selectedText, "four five six", "A triple click takes the whole line")
        press(bottom, on: "five", clicks: 1)
        XCTAssertEqual(group.selectedText, "", "A single press clears what a click selected")

        let words = "one two\nthree, four_five 6" as NSString
        for (index, word) in [(0, "one"), (2, "one"), (3, "one"), (4, "two"), (8, "three"), (13, "three"), (14, ""), (15, "four_five"), (25, "6"), (26, "6")] {
            XCTAssertEqual(words.substring(with: words.wordRange(at: index)), word, "The word at \(index)")
        }
        for (index, line) in [(-3, "one two\n"), (0, "one two\n"), (7, "one two\n"), (8, "three, four_five 6"), (99, "three, four_five 6")] {
            XCTAssertEqual(words.substring(with: words.lineRange(at: index)), line, "The line at \(index)")
        }

        group.selectAll()
        bottom.setAttributed(NSAttributedString(string: "four"))
        XCTAssertEqual(group.painted[ObjectIdentifier(bottom)], NSRange(location: 0, length: 4), "Shorter words clamp the painted span")
        XCTAssertEqual(group.selectedText, "snake_case words, 42 times\nfour")
        group.begin(bottom, index: 2)
        group.drag(to: bottom, index: 4)
        bottom.setAttributed(NSAttributedString(string: "fo"))
        XCTAssertNil(group.painted[ObjectIdentifier(bottom)], "Words that no longer reach the span leave nothing painted")
        top.setAttributed(NSAttributedString(string: "unpainted"))
        XCTAssertEqual(group.selectedText, "", "A member with no paint stays unpainted")

        let wheel = try XCTUnwrap(CGEvent(scrollWheelEvent2Source: nil, units: .pixel, wheelCount: 1, wheel1: -40, wheel2: 0, wheel3: 0).flatMap(NSEvent.init(cgEvent:)))
        let menu = try XCTUnwrap(top.menu(for: wheel))
        XCTAssertEqual(menu.items.map(\.title), ["Copy"], "The context menu offers one item")
        XCTAssertEqual(menu.items.first?.action, #selector(NSText.copy(_:)))
        top.scrollWheel(with: wheel)
        let scroll = WheelCountingScroll(frame: NSRect(x: 0, y: 0, width: 300, height: 30))
        let document = NSView(frame: NSRect(x: 0, y: 0, width: 300, height: 400))
        scroll.documentView = document
        bottom.removeFromSuperview()
        document.addSubview(bottom)
        window?.contentView?.addSubview(scroll)
        XCTAssertEqual(scroll.wheels, 0, "A leaf outside a scroll view keeps its wheel")
        bottom.scrollWheel(with: wheel)
        XCTAssertEqual(scroll.wheels, 1, "The wheel goes to the frame's scroll view, not one leaf")
    }
}

/// A scroll view that counts the wheel events it is handed.
private final class WheelCountingScroll: NSScrollView {
    private(set) var wheels = 0

    override func scrollWheel(with event: NSEvent) {
        wheels += 1
        super.scrollWheel(with: event)
    }
}
