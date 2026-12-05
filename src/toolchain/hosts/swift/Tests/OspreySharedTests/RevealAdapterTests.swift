#if os(macOS)
import Foundation
import XCTest

@testable import OspreyShared

@MainActor
final class RevealAdapterTests: XCTestCase {
    private func ask(_ path: String?) -> Ask {
        let fields = path.map { [AskField(field: 1, number: 0, text: $0)] } ?? []
        return Ask(code: 17, ticket: "reveal:1", fields: fields)
    }

    func testRevealOpensExistingAbsolutePathAndRefusesInvalidOrMissingPaths() async throws {
        let root = FileManager.default.temporaryDirectory.appendingPathComponent("osprey-reveal-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: root, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: root) }
        let file = root.appendingPathComponent("note.txt")
        try "hello".write(to: file, atomically: true, encoding: .utf8)

        var revealed: [URL] = []
        let adapter = RevealAdapter { url in revealed.append(url) }
        let slices = SliceStore()
        XCTAssertEqual(adapter.kinds, ["reveal"])

        let ok = try await adapter.perform(ask(file.path), slices: slices)
        XCTAssertEqual(ok, .document(.object([:])))
        XCTAssertEqual(revealed, [file.standardizedFileURL])

        let dirOk = try await adapter.perform(ask(root.path), slices: slices)
        XCTAssertEqual(dirOk, .document(.object([:])))
        XCTAssertEqual(revealed.count, 2)

        for (input, expected) in [
            (nil as String?, CapabilityError.invalidArgument("reveal has no valid path")),
            ("", CapabilityError.invalidArgument("reveal has no valid path")),
            ("relative/note.txt", CapabilityError.invalidArgument("Reveal needs an absolute path")),
            (root.appendingPathComponent("missing.txt").path, CapabilityError.platform("No such file or folder: \(root.appendingPathComponent("missing.txt").standardizedFileURL.path)")),
        ] {
            do {
                _ = try await adapter.perform(ask(input), slices: slices)
                XCTFail("expected refusal for \(String(describing: input))")
            } catch let error as CapabilityError {
                XCTAssertEqual(error, expected)
            }
        }
        XCTAssertEqual(revealed.count, 2, "Refused paths never invoke the file viewer")
    }
}
#endif
