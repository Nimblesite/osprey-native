import AppKit
import SwiftUI
import XCTest

@testable import OspreyShared

// Every node kind a told tree can hold, in each of its variants, drawn in a real window in light
// and dark, with the bundled faces' exact lines and without ([UI-COMPONENTS]). A host that drew one
// of them as nothing, or crashed on one, fails here by name.

@MainActor
final class NodeGalleryTests: RenderingTestCase {
    private func node(_ kind: String, _ fields: [String: Tree] = [:]) -> Tree {
        .object(fields.merging(["kind": .string(kind)]) { _, kind in kind })
    }

    private func words(_ text: String) -> Tree { .string(text) }

    private static let theme = Fixtures.resolver([("text", "#202020"), ("secondary", "#606060"), ("accent", "#2060C0"), ("surface", "#F4F4F4"),
                                                  ("good", "#208040"), ("bad", "#C02020"), ("codeFill", "#EEEEEE"), ("sidebar", "#E8E8F0"),
                                                  ("selection", "#D0E0FF"), ("outline", "#909090")])

    /// Draws `tree` in a window of `width` by `height`, and returns how many of its pixels are not the background.
    @discardableResult
    private func drawn(_ tree: Tree, width: CGFloat = 520, height: CGFloat = 360, dark: Bool = false, placement: Placement = .page,
                       inherited: Inherited = Inherited(), sent: @escaping (Int, Tree) -> Void = { _, _ in }) throws -> Int {
        let view = NodeView(node: tree, drawing: Fixtures.drawing(send: sent))
            .environment(\.ospreyTheme, Self.theme)
            .environment(\.ospreyPlacement, placement)
            .environment(\.ospreyInherited, inherited)
            .environment(\.colorScheme, dark ? .dark : .light)
            .frame(width: width, height: height, alignment: .topLeading)
            .background(dark ? Color.black : Color.white)
        let (host, window) = TestResources.hosted(view, width: width, height: height)
        defer { window.close() }
        let bitmap = try TestResources.raster(host)
        guard let raw = bitmap.bitmapData else { return 0 }
        let strideBytes = bitmap.bytesPerRow
        let step = bitmap.samplesPerPixel
        let widthPx = bitmap.pixelsWide
        let heightPx = bitmap.pixelsHigh
        var inked = 0
        for y in stride(from: 0, to: heightPx, by: 2) {
            let row = y * strideBytes
            for x in stride(from: 0, to: widthPx, by: 2) {
                let at = row + x * step
                let sum = Int(raw[at]) + Int(raw[at + 1]) + Int(raw[at + 2])
                if dark ? sum > 15 : sum < 750 { inked += 1 }
            }
        }
        return inked
    }

    /// Draws `tree` in both appearances, with and without exact lines, and requires ink each time.
    private func everyWay(_ name: String, _ tree: Tree, placement: Placement = .page, inherited: Inherited = Inherited()) throws {
        for exact in [true, false] {
            FontRegistration.exactLines = exact
            defer { FontRegistration.exactLines = true }
            for dark in [false, true] {
                let inked = try drawn(tree, dark: dark, placement: placement, inherited: inherited)
                XCTAssertGreaterThan(inked, 0, "\(name) draws something, dark \(dark), exact lines \(exact)")
            }
        }
    }

    func testEveryLeafDrawsInBothAppearances() throws {
        let leaves: [(String, Tree)] = [
            ("eyebrow", node("text", ["text": words("Section"), "role": words("eyebrow"), "tone": words("secondary")])),
            ("serif paragraph", node("text", ["text": words("A paragraph long enough to wrap across more than one line of the page."), "role": words("body")])),
            ("rich text", node("rich-text", ["role": words("body"), "runs": .array([
                .object(["text": words("plain, ")]), .object(["text": words("strong, "), "emphasis": words("strong")]),
                .object(["text": words("code, "), "emphasis": words("code")]), .object(["text": words("italic, "), "italic": .bool(true)]),
                .object(["text": words("inked"), "ink": words("accent")]),
            ])])),
            ("label", node("label", ["label": words("Labelled"), "symbol": words("star")])),
            ("icon", node("icon", ["symbol": words("folder")])),
            ("badge", node("badge", ["label": words("Proved"), "tone": words("good"), "symbol": words("check")])),
            ("pair", node("pair", ["label": words("Lines"), "value": words("42")])),
            ("evidence", node("evidence", ["label": words("Checked by"), "value": words("the kernel")])),
            ("https link", node("link", ["label": words("Osprey"), "url": words("https://www.ospreylang.dev/")])),
            ("refused link", node("link", ["label": words("Plain"), "url": words("http://example.com/")])),
            ("progress", node("progress", ["label": words("Checking"), "detail": words("3 of 9")])),
            ("meter", node("meter", ["label": words("Coverage"), "value": .number(3), "total": .number(4), "tone": words("good")])),
            ("segments", node("segments", ["label": words("Steps"), "tones": .array([words("good"), words("bad"), words("primary"), words("nameless")])])),
            ("swatch", node("swatch", ["name": words("accent"), "light": words("#2060C0"), "dark": words("#80A0FF")])),
            ("empty", node("empty", ["title": words("Nothing yet"), "symbol": words("inbox"), "detail": words("Add one")])),
            ("divider", node("stack", ["children": .array([node("text", ["text": words("Above")]), node("divider"), node("spacer"), node("text", ["text": words("Below")])])])),
        ]
        for (name, leaf) in leaves { try everyWay(name, leaf) }
        var serif = Inherited()
        serif.family = "serif"
        serif.size = 19
        serif.lineHeight = 28
        try everyWay("serif paragraph at its authored size", leaves[1].1, inherited: serif)
        var mono = Inherited()
        mono.size = 15
        mono.tracking = 0.4
        try everyWay("rich text at an authored size", leaves[2].1, inherited: mono)
        let selectable = Fixtures.framed(["selectionGroup": .bool(true)], node("stack", ["children": .array([leaves[0].1, leaves[2].1])]))
        try everyWay("text a selection group draws", selectable)
    }

    func testEveryControlDrawsAndTheFieldsTakeEachForm() throws {
        let controls: [(String, Tree)] = [
            ("button", node("button", ["label": words("Run"), "symbol": words("play"), "enabled": .bool(true), "role": words("primary")])),
            ("disabled button", node("button", ["label": words("Stop"), "enabled": .bool(false)])),
            ("field", node("field", ["label": words("Name"), "prompt": words("Your name"), "value": words("Ada"), "event": .number(1)])),
            ("secure field", node("field", ["label": words("Secret"), "secure": .bool(true), "value": words("hidden"), "event": .number(2)])),
            ("multiline field", node("field", ["label": words("Notes"), "multiline": .bool(true), "commit": words("edit"), "value": words("one\ntwo"), "event": .number(3)])),
            ("toggle", node("toggle", ["label": words("Night colours"), "on": .bool(true), "event": .number(4)])),
            ("picker", Fixtures.picker([("a", "Alpha"), ("b", "Beta")], selected: "b", event: 5)),
            ("open disclosure", node("disclosure", ["title": words("Details"), "expanded": .bool(true), "event": .number(6), "children": .array([node("text", ["text": words("Inside")])])])),
            ("closed disclosure", node("disclosure", ["title": words("More"), "expanded": .bool(false), "event": .number(7)])),
        ]
        for (name, control) in controls { try everyWay(name, control) }
        var quiet = Inherited()
        quiet.quiet = true
        try everyWay("a quiet field", controls[2].1, inherited: quiet)
        var iconOnly = Inherited()
        iconOnly.iconOnly = true
        iconOnly.symbolSize = 16
        try everyWay("an icon-only button", controls[0].1, inherited: iconOnly)
        let alert = node("alert", ["title": words("Careful"), "message": words("This cannot be undone"), "visible": .bool(false), "event": .number(8)])
        try drawn(node("stack", ["children": .array([alert, node("text", ["text": words("Behind the alert")])])]))
    }

    func testRowsAreASourceListInTheSidebarAFlatListOnAPageAndCardsWhereAFrameAuthorsThem() throws {
        let row = { (key: String, group: String, symbol: String) -> Tree in
            .object(["key": .string(key), "group": .string(group), "symbol": .string(symbol), "child": self.node("text", ["text": .string("Row \(key)")])])
        }
        let rows = node("rows", ["selected": words("b"), "event": .number(9), "rows": .array([
            row("a", "", "folder"), row("b", "Recent", ""), row("c", "Recent", "star"), row("d", "Older", "clock"),
        ])])
        try everyWay("rows in the sidebar", rows, placement: .sidebar)
        try everyWay("rows on a page", rows)
        var cards = Inherited()
        cards.flatRows = true
        try everyWay("rows a frame authors as cards", rows, inherited: cards)
    }

    func testEveryLayoutDrawsItsPanes() throws {
        let text = { (words: String) in self.node("text", ["text": .string(words)]) }
        let layouts: [(String, Tree)] = [
            ("split of two", node("split", ["children": .array([text("Sidebar"), text("Content"), text("More content")])])),
            ("split of one", node("split", ["children": .array([text("Alone")])])),
            ("screen", node("screen", ["title": words("Library"), "subtitle": words("Every theorem"), "toolbar": .array([node("button", ["label": words("Add"), "enabled": .bool(true)])]),
                                       "children": .array([text("Body")])])),
            ("tabs", node("tabs", ["selected": words("two"), "event": .number(10), "tabs": .array([
                .object(["key": words("one"), "label": words("One"), "symbol": words("star"), "child": text("First tab")]),
                .object(["key": words("two"), "label": words("Two"), "symbol": words("clock"), "child": text("Second tab")]),
            ])])),
            ("leading aside", node("aside", ["width": .number(160), "least": .number(120), "most": .number(240), "event": .number(11), "aside": text("Aside"), "pane": text("Pane")])),
            ("trailing aside", node("aside", ["side": words("trailing"), "width": .number(160), "least": .number(120), "most": .number(240), "event": .number(12), "aside": text("Aside"), "pane": text("Pane")])),
            ("section", node("section", ["title": words("Settings"), "footer": words("Saved on change"), "children": .array([text("A setting")])])),
            ("layer", node("layer", ["children": .array([text("Under"), text("Over")])])),
            ("themed", node("themed", ["theme": Fixtures.theme([("text", "#103050")]), "body": text("Themed")])),
        ]
        for (name, layout) in layouts { try everyWay(name, layout) }
        try drawn(node("split", ["children": .array([])]))
    }

    func testFramesOutlineEachEdgeAndEditorsMarkTheirLines() throws {
        let text = { (words: String) in self.node("text", ["text": .string(words)]) }
        for edge in ["top", "bottom", "left", "right", "all", ""] {
            let framed = node("framed", ["style": .object(["line": words("outline"), "lineEdge": words(edge), "fill": words("surface"), "radius": .number(6),
                                                           "top": .number(8), "left": .number(8), "bottom": .number(8), "right": .number(8)]),
                                         "body": text("Outlined \(edge)")])
            try everyWay("a frame outlined on \(edge.isEmpty ? "every" : edge) edge", framed)
        }
        try everyWay("themed by its surroundings", node("themed", ["body": text("Inherits the theme")]))
        try everyWay("context menu", node("context-menu", ["body": text("Right-click me"),
                                                           "items": .array([node("button", ["label": words("Rename"), "enabled": .bool(true), "event": .number(3)])])]))
        let marks: Tree = .array([
            .object(["line": .number(1), "badge": words("Proved"), "tone": words("good"), "note": words("Checked"), "underlined": .bool(true)]),
            .object(["line": .number(2), "badge": words("Refuted"), "tone": words("danger"), "note": words("Counterexample"), "underlined": .bool(true)]),
            .object(["line": .number(3), "badge": words("Unknown"), "tone": words("caution"), "note": words("Timed out"), "underlined": .bool(true)]),
            .object(["line": .number(9), "badge": words("Past the end"), "tone": words("caution"), "note": words("Not underlined past the text"), "underlined": .bool(true)]),
        ])
        let source = words("theorem one : 1 = 1\ntheorem two : 2 = 3\ntheorem three : x = x")
        try everyWay("an editor with its label and marks", node("editor", ["label": words("Proof"), "value": source, "cursor": .number(4), "event": .number(5), "marks": marks]))
        try everyWay("an inline editor step", node("editor", ["inline": .bool(true), "value": words("step"), "event": .number(6)]))
    }
}
