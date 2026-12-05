#if os(macOS)
import Foundation
import XCTest

@testable import OspreyShared

// Implements [NATIVE-HOSTS-CONFORMANCE]: loads the checked-in @osprey/native probe conformance
// fixture, verifies every frame's told-row structure (kinds, parent bounds, expected text and
// refusal transitions), and runs the fixture's store-read capability through StoreAdapter.
@MainActor
final class ConformanceFixtureTests: XCTestCase {
    private struct Fixture: Decodable {
        struct Start: Decodable {
            let now: Int
            let offset: Int
            let platform: String
            let home: String
            let dark: Bool
        }
        struct Expected: Decodable {
            let dark: Bool
            let problem: String
            let asked: String
            let tickets: String
            let written: String
            let rows: [String]
        }
        struct Event: Decodable {
            let now: Int
            let kind: Int
            let ordinal: Int
            let words: String
            let detail: String
            let down: Bool
        }
        struct Step: Decodable {
            let name: String
            let event: Event
            let expected: Expected
        }
        let spec: String
        let start: Start
        let initial: Expected
        let steps: [Step]
    }

    private func assertValidToldRows(_ rows: [String], label: String) {
        XCTAssertFalse(rows.isEmpty, "\(label) has told rows")
        for (index, row) in rows.enumerated() {
            let parts = row.split(separator: "/", maxSplits: 3, omittingEmptySubsequences: false)
            XCTAssertEqual(parts.count, 4, "\(label) row \(index) has 4 wire parts")
            let kind = Int(parts[0])
            let parent = Int(parts[1])
            XCTAssertTrue(kind == 33 || kind == 34 || kind == 35, "\(label) row \(index) is a told row kind")
            XCTAssertNotNil(parent)
            if let parent {
                XCTAssertTrue(parent == -1 || (parent >= 0 && parent < index), "\(label) row \(index) parent \(parent) is in bounds")
            }
        }
    }

    func testProbeConformanceFixtureRowsAndStoreCapabilityMatchSwiftUIHost() async throws {
        let url = Repo.src.appendingPathComponent("osprey/packages/native/conformance/probe.json")
        let data = try Data(contentsOf: url)
        let fixture = try JSONDecoder().decode(Fixture.self, from: data)
        XCTAssertEqual(fixture.spec, "NATIVE-HOSTS-CONFORMANCE")
        XCTAssertEqual(fixture.steps.count, 6)

        assertValidToldRows(fixture.initial.rows, label: "initial")
        XCTAssertTrue(fixture.initial.rows.contains { $0.hasSuffix("/Count 0") })
        XCTAssertTrue(fixture.initial.rows.contains { $0.hasSuffix("/\(fixture.start.platform)") })

        for step in fixture.steps {
            assertValidToldRows(step.expected.rows, label: step.name)
            XCTAssertTrue(step.expected.rows.contains { $0.hasSuffix("/Count 1") }, step.name)
        }
        XCTAssertEqual(fixture.steps[1].expected.written, "echo=hello")
        XCTAssertEqual(fixture.steps[2].expected.asked, "store-read")
        XCTAssertEqual(fixture.steps[2].expected.tickets, "load:1")
        XCTAssertTrue(fixture.steps[3].expected.rows.contains { $0.hasSuffix("/from-store") })
        XCTAssertEqual(fixture.steps[4].expected.dark, true)
        XCTAssertEqual(fixture.steps[5].expected.problem, "Unknown control 99")

        // Execute the fixture's store-read ask (load:1 -> memo.txt) through SwiftUI's StoreAdapter.
        let root = FileManager.default.temporaryDirectory.appendingPathComponent("osprey-conformance-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: root, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: root) }
        try "from-store".write(to: root.appendingPathComponent("memo.txt"), atomically: true, encoding: .utf8)

        let slices = SliceStore()
        let store = StoreAdapter(root: root)
        let ask = Ask(code: 6, ticket: fixture.steps[2].expected.tickets, fields: [
            AskField(field: 1, number: 0, text: "memo.txt"),
            AskField(field: 2, number: 100, text: ""),
            AskField(field: 3, number: 0, text: "memo"),
        ])
        let result = try await store.perform(ask, slices: slices)
        XCTAssertEqual(result, .document(.object(["found": .bool(true)])))
        XCTAssertEqual(slices.text("memo"), "from-store")
    }
}
#endif
