#if os(macOS)
import Foundation
import XCTest

@testable import OspreyShared

@MainActor
final class HostCallAdapterTests: XCTestCase {
    private func ask(_ space: String, _ operation: String, _ pairs: [(String, String)] = []) -> Ask {
        var fields: [AskField] = [
            AskField(field: 1, number: 0, text: space),
            AskField(field: 2, number: 0, text: operation),
        ]
        for (name, value) in pairs {
            fields.append(AskField(field: 3, number: 0, text: name))
            fields.append(AskField(field: 3, number: 0, text: value))
        }
        return Ask(code: 11, ticket: "host-call:1", fields: fields)
    }

    func testHostCallOpensHttpsUrlsReadsAndWritesClipboardAndRefusesInvalidCalls() async throws {
        var opened: [URL] = []
        var board = "initial"
        let adapter = HostCallAdapter(
            openURL: { url in opened.append(url); return !url.absoluteString.contains("fail") },
            readClipboard: { board },
            writeClipboard: { text in board = text }
        )
        let slices = SliceStore()
        XCTAssertEqual(adapter.kinds, ["host-call"])

        let urlOk = try await adapter.perform(ask("apple", "open-url", [("https://ospreylang.dev/docs/", "")]), slices: slices)
        XCTAssertEqual(urlOk, .document(.object([:])))
        XCTAssertEqual(opened.map(\.absoluteString), ["https://ospreylang.dev/docs/"])

        let readInitial = try await adapter.perform(ask("apple", "clipboard"), slices: slices)
        XCTAssertEqual(readInitial, .document(.object(["text": .string("initial")])))

        let writeOk = try await adapter.perform(ask("apple", "clipboard", [("copied text", "")]), slices: slices)
        XCTAssertEqual(writeOk, .document(.object([:])))
        let readAfter = try await adapter.perform(ask("apple", "clipboard", [("", "")]), slices: slices)
        XCTAssertEqual(readAfter, .document(.object(["text": .string("copied text")])))

        for (req, expected) in [
            (ask("android", "open-url", [("https://example.com", "")]), CapabilityError.notAllowed("This host answers no android host-calls")),
            (ask("apple", "reboot"), CapabilityError.notAllowed("This host answers no reboot host-call")),
            (ask("apple", "open-url"), CapabilityError.invalidArgument("open-url has no valid url")),
            (ask("apple", "open-url", [("", "")]), CapabilityError.invalidArgument("open-url has no valid url")),
            (ask("apple", "open-url", [("http://example.com", "")]), CapabilityError.notAllowed("Only https URLs open")),
            (ask("apple", "open-url", [("file:///etc/passwd", "")]), CapabilityError.notAllowed("Only https URLs open")),
            (ask("apple", "open-url", [("https://example.com/fail", "")]), CapabilityError.platform("Could not open https://example.com/fail")),
        ] {
            do {
                _ = try await adapter.perform(req, slices: slices)
                XCTFail("expected refusal for \(req)")
            } catch let error as CapabilityError {
                XCTAssertEqual(error, expected)
            }
        }
    }
}
#endif
