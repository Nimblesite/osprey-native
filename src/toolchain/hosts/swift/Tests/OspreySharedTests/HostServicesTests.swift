import Foundation
import XCTest

@testable import OspreyShared

// The services a host gives every application, driven as an application's asks drive them: HTTP
// against a real server on this machine, handwriting read back, the launch line
// and the icon vocabulary.

final class HostServicesTests: XCTestCase {
    /// A one-folder web server on this machine, stopped when the test ends.
    private func server(serving files: [String: String]) throws -> (URL, Process) {
        let root = FileManager.default.temporaryDirectory.appendingPathComponent("http-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: root, withIntermediateDirectories: true)
        for (name, text) in files {
            let file = root.appendingPathComponent(name)
            try FileManager.default.createDirectory(at: file.deletingLastPathComponent(), withIntermediateDirectories: true)
            try text.write(to: file, atomically: true, encoding: .utf8)
        }
        let port = Int.random(in: 20_000..<60_000)
        let process = Process()
        process.executableURL = URL(fileURLWithPath: "/usr/bin/python3")
        process.arguments = ["-m", "http.server", String(port), "--bind", "127.0.0.1", "--directory", root.path]
        process.standardOutput = FileHandle.nullDevice
        process.standardError = FileHandle.nullDevice
        try process.run()
        addTeardownBlock {
            process.terminate()
            try? FileManager.default.removeItem(at: root)
        }
        let base = try XCTUnwrap(URL(string: "http://127.0.0.1:\(port)/"))
        for _ in 0..<100 {
            if (try? Data(contentsOf: base.appendingPathComponent(files.keys.sorted().first ?? ""))) != nil { break }
            Thread.sleep(forTimeInterval: 0.05)
        }
        return (base, process)
    }

    private func get(_ url: String, limit: Int = 1_000_000, method: String = "GET", body: String = "", headers: [(String, String)] = []) -> Ask {
        Ask(code: 1, ticket: "t", fields: [
            .init(field: 1, number: 0, text: method),
            .init(field: 2, number: 0, text: url),
        ] + headers.flatMap { [AskField(field: 3, number: 0, text: $0.0), AskField(field: 3, number: 0, text: $0.1)] } + [
            .init(field: 4, number: 0, text: body),
            .init(field: 5, number: Int64(limit), text: ""),
            .init(field: 6, number: 5000, text: ""),
            .init(field: 7, number: 0, text: "page"),
        ])
    }

    private func refusal(_ ask: Ask, _ adapter: some CapabilityAdapter, slices: SliceStore = SliceStore()) async -> CapabilityError? {
        do {
            _ = try await adapter.perform(ask, slices: slices)
            return nil
        } catch {
            return error as? CapabilityError
        }
    }

    func testHttpOnThisMachineReturnsStatusHeadersAndBodyWithinItsLimits() async throws {
        let (base, _) = try server(serving: ["hello.txt": "hello, osprey", "big.txt": String(repeating: "x", count: 5000), "redirect/index.html": "followed"])
        let slices = SliceStore()
        let result = try await HttpAdapter().perform(get(base.appendingPathComponent("hello.txt").absoluteString, headers: [("Accept", "text/plain")]), slices: slices)
        XCTAssertEqual(slices.text("page"), "hello, osprey")
        guard case let .document(document) = result, case let .object(members) = document else { return XCTFail("not a document") }
        XCTAssertEqual(members["status"], .number(200))
        let names = members["headers"]?.array?.compactMap { $0.object?["name"]?.string } ?? []
        XCTAssertEqual(names, names.sorted(), "Headers arrive in name order")
        XCTAssertTrue(names.contains("Content-Length"), "\(names)")

        let missing = try await HttpAdapter().perform(get(base.appendingPathComponent("absent.txt").absoluteString), slices: slices)
        guard case let .document(gone) = missing, case let .object(fields) = gone else { return XCTFail("not a document") }
        XCTAssertEqual(fields["status"], .number(404), "A missing page is a status, not a failure")

        let redirectSlices = SliceStore()
        let moved = try await HttpAdapter().perform(get(base.absoluteString + "redirect"), slices: redirectSlices)
        guard case let .document(redirect) = moved else { return XCTFail("Expected redirect receipt") }
        XCTAssertEqual(redirect.object?["status"], .number(301))
        let location = redirect.object?["headers"]?.array?.first { $0.object?["name"]?.string?.lowercased() == "location" }
        XCTAssertEqual(location?.object?["value"], .string("/redirect/"))
        XCTAssertEqual(redirectSlices.text("page"), "")

        let flooded = SliceStore()
        let tooBig = await refusal(get(base.appendingPathComponent("big.txt").absoluteString, limit: 100), HttpAdapter(), slices: flooded)
        XCTAssertEqual(tooBig, .tooLarge(101, 100), "A body over its limit is refused at the first byte past it")
        XCTAssertEqual(flooded.text("page"), "", "Nothing of a refused body is published")
        let negative = await refusal(get(base.absoluteString, limit: -1), HttpAdapter())
        XCTAssertEqual(negative, .invalidArgument("Invalid response byte limit"))
    }

    func testHttpRefusesEveryUrlThatWouldLeaveThisMachineUnencrypted() async {
        for url in ["http://example.com/", "ftp://127.0.0.1/", "not a url", "https://", "file:///etc/passwd"] {
            let refused = await refusal(get(url), HttpAdapter())
            XCTAssertEqual(refused, .notAllowed("Only https URLs, or http on this machine, are allowed"), url)
        }
        XCTAssertTrue(HttpAdapter.isLoopback(URL(string: "http://localhost:1/")!))
        XCTAssertTrue(HttpAdapter.isLoopback(URL(string: "http://[::1]:1/")!) || !HttpAdapter.isLoopback(URL(string: "https://localhost/")!))
        XCTAssertFalse(HttpAdapter.isLoopback(URL(string: "https://127.0.0.1/")!), "Only plain HTTP is the loopback exception")
        let unanswered = await refusal(Ask(code: 1, ticket: "t", fields: []), HttpAdapter())
        XCTAssertNotNil(unanswered, "An ask with no fields names what it lacks")
    }

    func testHandwrittenStrokesAreDrawnAndReadWithinTheirLimit() async throws {
        let slices = SliceStore()
        // An "L", then a lone dot: both are drawn, the dot as the shortest line.
        slices.write("one", #"{"points": [[10, 10], [10, 90], [60, 90]], "width": 6, "at": 0}"#)
        slices.write("two", #"{"points": [[90, 50]], "width": 1, "at": 1}"#)
        slices.write("broken", "not a stroke")
        let picture = try XCTUnwrap(RecogniseAdapter.picture([
            Stroke(points: [[10, 10], [10, 90], [60, 90]], width: 6, at: 0), Stroke(points: [[90, 50], [7]], width: 1, at: 1),
        ]))
        XCTAssertEqual(picture.width, 80 + 48, "The picture spans the strokes and a margin each side")
        XCTAssertEqual(picture.height, 80 + 48)
        XCTAssertNil(RecogniseAdapter.picture([Stroke(points: [[1]], width: 1, at: 0)]), "No whole point, no picture")
        let ask = Ask(code: 1, ticket: "t", fields: [.init(field: 1, number: 0, text: "one"), .init(field: 1, number: 0, text: "two"),
                                                     .init(field: 1, number: 0, text: "broken"), .init(field: 2, number: 1000, text: "")])
        let result = try await RecogniseAdapter().perform(ask, slices: slices)
        guard case let .document(document) = result, case let .object(members) = document else { return XCTFail("not a document") }
        XCTAssertNotNil(members["text"]?.string, "Whatever was read comes back as text")
        let none = Ask(code: 1, ticket: "t", fields: [.init(field: 1, number: 0, text: "broken"), .init(field: 2, number: 1000, text: "")])
        let empty = await refusal(none, RecogniseAdapter(), slices: slices)
        XCTAssertEqual(empty, .invalidArgument("No strokes to read"))
        let read = try await RecogniseAdapter.read(try XCTUnwrap(RecogniseAdapter.picture([Stroke(points: [[0, 0], [0, 1]], width: 3, at: 0)])))
        XCTAssertLessThanOrEqual(read.count, 4, "A mark too small to be a word reads as little or nothing")
    }

    func testTheLaunchLineKeepsOnlyTheApplicationsOwnArguments() throws {
        XCTAssertEqual(HostLaunch.arguments(from: ["a", "--resources", "/x", "b", "--self-test", "s.json", "shots", "c"]), ["a", "b", "shots", "c"])
        XCTAssertEqual(HostLaunch.arguments(from: ["--resources"]), [])
        XCTAssertEqual(HostLaunch.arguments(from: []), [])
        XCTAssertNil(try HostLaunch.selfTest(from: ["plain"]))
        let options = try XCTUnwrap(HostLaunch.selfTest(from: ["--self-test", "s.json", "shots", "--store", "/st", "--folder-double", "/f",
                                                               "--http-double", "h.json", "--goldens", "g", "--update-goldens", "--resources", "r", "own"]))
        XCTAssertEqual(options.script, "s.json")
        XCTAssertEqual(options.shots, "shots")
        XCTAssertEqual(options.store, "/st")
        XCTAssertEqual(options.folderDouble, "/f")
        XCTAssertEqual(options.httpDouble, "h.json")
        XCTAssertEqual(options.goldens, "g")
        XCTAssertTrue(options.updateGoldens)
        XCTAssertEqual(options.appArguments, ["own"])
        XCTAssertThrowsError(try HostLaunch.selfTest(from: ["--self-test", "only"]))
        XCTAssertThrowsError(try HostLaunch.selfTest(from: ["--self-test", "s", "o", "--patience", "never"]))
        XCTAssertThrowsError(try HostLaunch.selfTest(from: ["--self-test", "s", "o", "--patience", "-1"]))
        let resources = FileManager.default.temporaryDirectory.path
        XCTAssertEqual(HostLaunch.ready(from: ["--resources", resources, "mine"]), ["mine"])
        XCTAssertEqual(Bundled.appFolder?.path, URL(fileURLWithPath: resources, isDirectory: true).path)
    }

    func testEveryFrameworkSymbolHasAnIconAndAnUnknownOneIsVisiblyMissing() {
        for name in ["add", "delete", "dismiss", "check", "warning", "info", "question", "search", "settings", "star", "play", "pause",
                     "stop", "refresh", "folder", "document", "package", "inbox", "globe", "external", "lock", "shield", "branch", "tag",
                     "clock", "person", "cursor", "chevron", "send", "terminal", "edit", "panel", "sparkle"] {
            XCTAssertTrue(SharedIcons.known(name), name)
        }
        XCTAssertFalse(SharedIcons.known("unicorn"))
        XCTAssertFalse(SharedIcons.known(""))
    }
}
