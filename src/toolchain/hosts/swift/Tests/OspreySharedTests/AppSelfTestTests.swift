import AppKit
import XCTest

@testable import OspreyShared

// An application's own self-test script, the one every desktop host plays ([UI-MACHINE-SELF-TEST]),
// played against the real SwiftUI window, hidden, by the application this suite is linked to:
// `swift-host` links Painting and runs the `Linked` class named for it.

@MainActor
class AppSelfTest: XCTestCase {
    /// Plays `<app>/self-test.json` and returns the folder its pictures went to.
    func play(_ app: String, shots expected: [String]) async throws {
        let shots = FileManager.default.temporaryDirectory.appendingPathComponent("\(app)-self-test-\(UUID().uuidString)")
        defer { try? FileManager.default.removeItem(at: shots) }
        let script = Repo.src.appendingPathComponent("osprey/examples/gpui/\(app)/self-test.json").path
        let options = try XCTUnwrap(SelfTestOptions.parse(["--self-test", script, shots.path, "--headless", "--patience", "30"]))
        let saved = FileManager.default.temporaryDirectory.appendingPathComponent("\(app)-store-\(UUID().uuidString)")
        let run = SelfTestRun(options: options, store: makeStore(arguments: [], adapters: Adapters.standard(store: StoreAdapter(root: saved))))
        let passed = await run.run()
        XCTAssertTrue(passed, "Every step of \(app)'s script holds")
        for shot in expected {
            let picture = try Data(contentsOf: shots.appendingPathComponent("\(shot).png"))
            let image = try XCTUnwrap(NSBitmapImageRep(data: picture), "\(shot) is a picture")
            XCTAssertEqual(image.pixelsWide > 0 && image.pixelsHigh > 0, true, "\(shot) has pixels")
        }
    }
}

final class LinkedPaintingTests: AppSelfTest {
    func testPaintingsScriptPlaysToTheEndInTheRealWindow() async throws {
        try await play("painting", shots: ["1-painting", "2-dashed-chosen"])
    }
}
