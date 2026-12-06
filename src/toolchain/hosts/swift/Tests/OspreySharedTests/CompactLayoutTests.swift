#if os(macOS)
import AppKit
import SwiftUI
import XCTest

@testable import OspreyShared

// Implements [NATIVE-HOSTS-MOBILE]: verifies compact phone layout collapsing for SplitView and AsideView.
@MainActor
final class CompactLayoutTests: RenderingTestCase {
    func testCompactLayoutHelpersClampIndicesAndResolvePaneTitles() {
        XCTAssertTrue(CompactLayout.isCompact(override: true, horizontalCompact: false))
        XCTAssertFalse(CompactLayout.isCompact(override: false, horizontalCompact: true))
        XCTAssertTrue(CompactLayout.isCompact(override: nil, horizontalCompact: true))
        XCTAssertFalse(CompactLayout.isCompact(override: nil, horizontalCompact: false))

        XCTAssertEqual(CompactLayout.clampedIndex(-2, count: 3), 0)
        XCTAssertEqual(CompactLayout.clampedIndex(1, count: 3), 1)
        XCTAssertEqual(CompactLayout.clampedIndex(9, count: 3), 2)
        XCTAssertEqual(CompactLayout.clampedIndex(1, count: 0), 0)

        let titled = Tree.object(["kind": .string("screen"), "title": .string("Drives")])
        let plain = Tree.object(["kind": .string("text"), "text": .string("Hello")])
        XCTAssertEqual(CompactLayout.paneTitle(for: titled, index: 0), "Drives")
        XCTAssertEqual(CompactLayout.paneTitle(for: plain, index: 0), "Sidebar")
        XCTAssertEqual(CompactLayout.paneTitle(for: plain, index: 1), "Detail")
        XCTAssertEqual(CompactLayout.paneTitle(for: plain, index: 2), "Pane 3")
    }

    func testCompactSplitAndAsideRenderWithoutOverflowAtPhoneWidth() {
        let drawing = Drawing(region: "root", revision: 1, send: { _, _ in }, point: { _, _ in }, act: { _, _ in })
        let split = Tree.object([
            "kind": .string("split"),
            "children": .array([
                Tree.object(["kind": .string("screen"), "title": .string("Volumes"), "children": .array([])]),
                Tree.object(["kind": .string("screen"), "title": .string("Files"), "children": .array([])]),
                Tree.object(["kind": .string("screen"), "title": .string("Inspector"), "children": .array([])]),
            ]),
        ])
        let aside = Tree.object([
            "kind": .string("aside"),
            "side": .string("trailing"),
            "width": .number(220),
            "least": .number(160),
            "most": .number(320),
            "event": .number(0),
            "aside": Tree.object(["kind": .string("text"), "text": .string("Inspector")]),
            "pane": Tree.object(["kind": .string("text"), "text": .string("Main Pane")]),
        ])

        let splitZero = Tree.object(["kind": .string("split"), "children": .array([])])
        let splitOne = Tree.object([
            "kind": .string("split"),
            "children": .array([Tree.object(["kind": .string("text"), "text": .string("Solo")])]),
        ])
        let asideLeading = Tree.object([
            "kind": .string("aside"),
            "side": .string("leading"),
            "width": .number(180),
            "least": .number(120),
            "most": .number(280),
            "event": .number(1),
            "aside": Tree.object(["kind": .string("text"), "text": .string("Nav")]),
            "pane": Tree.object(["kind": .string("text"), "text": .string("Body")]),
        ])

        for scheme in [ColorScheme.light, ColorScheme.dark] {
            for view in [
                AnyView(SplitView(node: splitZero, drawing: drawing).environment(\.ospreyCompactWidth, true)),
                AnyView(SplitView(node: splitOne, drawing: drawing).environment(\.ospreyCompactWidth, true)),
                AnyView(SplitView(node: split, drawing: drawing).environment(\.ospreyCompactWidth, true)),
                AnyView(AsideView(node: aside, drawing: drawing).environment(\.ospreyCompactWidth, true)),
                AnyView(AsideView(node: asideLeading, drawing: drawing).environment(\.ospreyCompactWidth, true)),
            ] {
                let hosting = NSHostingView(rootView: view.environment(\.colorScheme, scheme).frame(width: 375, height: 667))
                hosting.frame = NSRect(x: 0, y: 0, width: 375, height: 667)
                hosting.layoutSubtreeIfNeeded()
                XCTAssertLessThanOrEqual(hosting.fittingSize.width, 375, "compact phone layout fits 375pt width (\(scheme))")
            }
        }
    }
}
#endif
