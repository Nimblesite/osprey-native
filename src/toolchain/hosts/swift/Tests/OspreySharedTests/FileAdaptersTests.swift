import Foundation
import XCTest

@testable import OspreyShared

// [UI-EFFECTS] File capabilities return bounded, mechanical facts and never turn failure into absence.
final class FileAdaptersTests: RenderingTestCase {
    private var root: URL!

    override func setUpWithError() throws {
        root = FileManager.default.temporaryDirectory.appendingPathComponent("osprey-files-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: root, withIntermediateDirectories: true)
        Bundled.appFolder = root
    }

    override func tearDownWithError() throws {
        Bundled.appFolder = nil
        for name in ["locked", "locked.txt"] {
            try? FileManager.default.setAttributes([.posixPermissions: 0o755], ofItemAtPath: root.appendingPathComponent(name).path)
        }
        try? FileManager.default.removeItem(at: root)
    }

    private func field(_ number: Int64, _ text: String = "", whole: Int64 = 0) -> AskField {
        AskField(field: number, number: whole, text: text)
    }

    @discardableResult
    private func write(_ text: String, _ name: String) throws -> URL {
        let url = root.appendingPathComponent(name)
        try FileManager.default.createDirectory(at: url.deletingLastPathComponent(), withIntermediateDirectories: true)
        try text.write(to: url, atomically: true, encoding: .utf8)
        return url
    }

    private func list(_ paths: [String], limit: Int = 20, slice: String? = "out") -> Ask {
        var fields = paths.map { field(1, $0) }
        fields.append(field(2, whole: Int64(limit)))
        if let slice { fields.append(field(3, slice)) }
        return Ask(code: 2, ticket: "t", fields: fields)
    }

    private func plists(_ paths: [String], keys: [String] = [], suffixes: [String] = [], limit: Int = 4096) -> Ask {
        var fields = paths.map { field(1, $0) } + keys.map { field(2, $0) } + suffixes.map { field(3, $0) }
        fields += [field(4, whole: Int64(limit)), field(5, "out")]
        return Ask(code: 3, ticket: "t", fields: fields)
    }

    private func texts(_ paths: [String], limit: Int = 4096) -> Ask {
        Ask(code: 4, ticket: "t", fields: paths.map { field(1, $0) }
            + [field(2, whole: Int64(limit)), field(3, "out")])
    }

    private func fingerprint(_ path: String, limit: Int = 4096) -> Ask {
        Ask(code: 5, ticket: "t", fields: [field(1, path), field(2, whole: Int64(limit))])
    }

    private func refusal(_ adapter: any CapabilityAdapter, _ ask: Ask, _ expected: CapabilityError) async {
        let slices = SliceStore()
        slices.write("out", "unchanged")
        do {
            let value = try await adapter.perform(ask, slices: slices)
            XCTFail("accepted \(ask): \(value)")
        } catch {
            XCTAssertEqual(error as? CapabilityError, expected)
        }
        XCTAssertEqual(slices.text("out"), "unchanged")
    }

    func testListingsDescribeEveryEntryFlagAndPreservePathOrder() async throws {
        let plain = try write("plain", "one/plain.txt")
        try FileManager.default.createDirectory(at: root.appendingPathComponent("two/folder"), withIntermediateDirectories: true)
        _ = try write("hidden", "three/.hidden")
        try FileManager.default.createDirectory(at: root.appendingPathComponent("four"), withIntermediateDirectories: true)
        try FileManager.default.createSymbolicLink(at: root.appendingPathComponent("four/link"), withDestinationURL: plain)
        let paths = (1...4).map { root.appendingPathComponent(["one", "two", "three", "four"][$0 - 1]).path }
        let names = ["plain.txt", "folder", ".hidden", "link"]
        let resolved = try XCTUnwrap(realpath(root.path, nil))
        let entryRoot = URL(fileURLWithPath: String(cString: resolved))
        free(resolved)
        let listings = paths.indices.map { at -> ResultDocument in
            let url = entryRoot.appendingPathComponent(["one", "two", "three", "four"][at]).appendingPathComponent(names[at])
            return ["path": .init(paths[at]), "error": "", "missing": false, "truncated": false, "entries": .array([
                ["name": .init(names[at]), "path": .init(url.path), "directory": .bool(at == 1),
                 "link": .bool(at == 3), "hidden": .bool(at == 2)],
            ])]
        }
        let slices = SliceStore()
        let result = try await ListDirectoriesAdapter().perform(list(paths), slices: slices)
        XCTAssertEqual(result, .document([:]))
        XCTAssertEqual(slices.text("out"), ResultDocument.object(["paths": .array(listings)]).text)
        XCTAssertEqual(slices.keys(), ["out"])
    }

    func testListingsBoundEntriesAndDistinguishMissingAndUnreadableFolders() async throws {
        _ = try write("x", "full/child")
        try FileManager.default.createDirectory(at: root.appendingPathComponent("empty"), withIntermediateDirectories: true)
        let locked = root.appendingPathComponent("locked")
        try FileManager.default.createDirectory(at: locked, withIntermediateDirectories: true)
        try FileManager.default.setAttributes([.posixPermissions: 0o000], ofItemAtPath: locked.path)
        let missing = root.appendingPathComponent("missing").path
        let slices = SliceStore()
        _ = try await ListDirectoriesAdapter().perform(list([root.appendingPathComponent("full").path,
            root.appendingPathComponent("empty").path, missing, locked.path], limit: 0), slices: slices)
        let expected: ResultDocument = ["paths": .array([
            ["path": .init(root.appendingPathComponent("full").path), "error": "", "missing": false, "truncated": true, "entries": []],
            ["path": .init(root.appendingPathComponent("empty").path), "error": "", "missing": false, "truncated": false, "entries": []],
            ["path": .init(missing), "error": "", "missing": true, "truncated": false, "entries": []],
            ["path": .init(locked.path), "error": "The file “locked” couldn’t be opened because you don’t have permission to view it.",
             "missing": false, "truncated": false, "entries": []],
        ])]
        XCTAssertEqual(slices.text("out"), expected.text)
        await refusal(ListDirectoriesAdapter(), list([root.path], limit: -1), .invalidArgument("Invalid directory entry limit"))
        XCTAssertEqual(slices.text("out"), expected.text)
    }

    func testPropertyListsSelectConvertAndSortEverySupportedValue() async throws {
        let values: [String: Any] = [
            "Text": "hello", "Integer": 7, "Floating": 2.5, "Yes": true, "No": false,
            "When": Date(timeIntervalSince1970: 0), "Blob": Data([0, 1, 2, 255]),
            "Nested": ["word": "inside", "count": 3], "Array": ["a", 9, false],
            "TwoSuffix": 2, "OneSuffix": 1, "Ignored": "no",
        ]
        let data = try PropertyListSerialization.data(fromPropertyList: values, format: .binary, options: 0)
        let url = root.appendingPathComponent("values.plist")
        try data.write(to: url)
        let keys = ["Text", "Integer", "Floating", "Yes", "No", "When", "Blob", "Nested", "Array"]
        let slices = SliceStore()
        let result = try await ReadPropertyListsAdapter().perform(plists([url.path], keys: keys, suffixes: ["Suffix"]), slices: slices)
        let selected: ResultDocument = [
            "Text": "hello", "Integer": 7, "Floating": 2.5, "Yes": true, "No": false,
            "When": "1970-01-01T00:00:00Z", "Blob": "AAEC/w==",
            "Nested": ["word": "inside", "count": 3], "Array": ["a", 9, false],
        ]
        let expected: ResultDocument = ["files": .array([["path": .init(url.path), "error": "", "values": selected,
            "suffixed": .array([.string("OneSuffix"), .string("TwoSuffix")])]])]
        XCTAssertEqual(result, .document([:]))
        XCTAssertEqual(slices.text("out"), expected.text)
        XCTAssertNil(PropertyLists.document(NSObject()))
        XCTAssertEqual(PropertyLists.document(["unsupported": NSObject()]), .object([:]))
        XCTAssertEqual(PropertyLists.document([NSObject()]), .array([]))
    }

    func testPropertyListsReportMalformedMissingNonDictionaryAndUnreadableFilesExactly() async throws {
        let array = root.appendingPathComponent("array.plist")
        try PropertyListSerialization.data(fromPropertyList: ["one"], format: .xml, options: 0).write(to: array)
        let malformed = try write("not a plist", "bad.plist")
        let unreadable = try write("secret", "locked.txt")
        try FileManager.default.setAttributes([.posixPermissions: 0o000], ofItemAtPath: unreadable.path)
        let missing = root.appendingPathComponent("missing.plist")
        let paths: [URL] = [missing, root, array, malformed, unreadable]
        let errors = ["No such file or directory", "\(root.path) is not a regular file", "Not a dictionary property list",
                      "The data couldn’t be read because it isn’t in the correct format.", "Permission denied"]
        let slices = SliceStore()
        _ = try await ReadPropertyListsAdapter().perform(plists(paths.map(\.path)), slices: slices)
        let files = paths.indices.map { at -> ResultDocument in
            ["path": .init(paths[at].path), "error": .init(errors[at]), "values": [:], "suffixed": []]
        }
        XCTAssertEqual(slices.text("out"), ResultDocument.object(["files": .array(files)]).text)
        for limit in [-1, Int.max] {
            let limited = SliceStore()
            _ = try await ReadPropertyListsAdapter().perform(plists([array.path], limit: limit), slices: limited)
            let expected: ResultDocument = ["files": .array([["path": .init(array.path), "error": "Invalid file byte limit",
                "values": [:], "suffixed": []]])]
            XCTAssertEqual(limited.text("out"), expected.text)
        }
        let small = SliceStore()
        _ = try await ReadPropertyListsAdapter().perform(plists([array.path], limit: 0), slices: small)
        let size = try XCTUnwrap(FileManager.default.attributesOfItem(atPath: array.path)[.size] as? Int)
        XCTAssertEqual(small.text("out"), ResultDocument.object(["files": .array([["path": .init(array.path),
            "error": .init("\(size) bytes exceeds the 0 byte limit"), "values": [:], "suffixed": []]])]).text)
    }

    func testTextReadsAcceptAbsoluteRelativeAndEmptyFilesWithinTheirLimits() async throws {
        let absolute = try write("Hello, 世界\n", "absolute.txt")
        _ = try write("from resources", "nested/relative.txt")
        let empty = try write("", "empty.txt")
        let slices = SliceStore()
        let result = try await ReadTextsAdapter().perform(texts([absolute.path, "nested/relative.txt", empty.path], limit: 14), slices: slices)
        let expected: ResultDocument = ["files": .array([
            ["path": .init(absolute.path), "error": "", "text": "Hello, 世界\n"],
            ["path": "nested/relative.txt", "error": "", "text": "from resources"],
            ["path": .init(empty.path), "error": "", "text": ""],
        ])]
        XCTAssertEqual(result, .document([:]))
        XCTAssertEqual(slices.text("out"), expected.text)
        let zero = SliceStore()
        _ = try await ReadTextsAdapter().perform(texts([empty.path], limit: 0), slices: zero)
        let emptyExpected: ResultDocument = ["files": .array([["path": .init(empty.path), "error": "", "text": ""]])]
        XCTAssertEqual(zero.text("out"), emptyExpected.text)
    }

    func testTextReadsReportEveryFileFailureAndInvalidLimitExactly() async throws {
        let invalid = root.appendingPathComponent("invalid.txt")
        try Data([0xff, 0xfe]).write(to: invalid)
        let unreadable = try write("secret", "locked.txt")
        try FileManager.default.setAttributes([.posixPermissions: 0o000], ofItemAtPath: unreadable.path)
        let large = try write("12345", "large.txt")
        let missing = root.appendingPathComponent("missing.txt")
        let paths: [URL] = [missing, root, invalid, unreadable, large]
        let errors = ["No such file or directory", "\(root.path) is not a regular file", "Not UTF-8 text", "Permission denied",
                      "5 bytes exceeds the 4 byte limit"]
        let slices = SliceStore()
        _ = try await ReadTextsAdapter().perform(texts(paths.map(\.path), limit: 4), slices: slices)
        let files = paths.indices.map { at -> ResultDocument in
            ["path": .init(paths[at].path), "error": .init(errors[at]), "text": ""]
        }
        XCTAssertEqual(slices.text("out"), ResultDocument.object(["files": .array(files)]).text)
        let relativeFailures = [
            ("missing-resource.txt", "No such file or directory"),
            ("../outside.txt", "../outside.txt is not inside the application's resources"),
            ("", " is not inside the application's resources"),
        ]
        for (path, error) in relativeFailures {
            let store = SliceStore()
            _ = try await ReadTextsAdapter().perform(texts([path]), slices: store)
            let expected: ResultDocument = ["files": .array([["path": .init(path), "error": .init(error), "text": ""]])]
            XCTAssertEqual(store.text("out"), expected.text)
        }
        for limit in [-1, Int.max] {
            let store = SliceStore()
            _ = try await ReadTextsAdapter().perform(texts([large.path], limit: limit), slices: store)
            XCTAssertEqual(store.text("out"), ResultDocument.object(["files": .array([["path": .init(large.path),
                "error": "Invalid file byte limit", "text": ""]])]).text)
        }
    }

    func testFingerprintReturnsExactDigestSizeAndOpenedFileIdentity() async throws {
        let url = try write("abc", "fingerprint.txt")
        var identity = stat()
        XCTAssertEqual(stat(url.path, &identity), 0)
        let result = try await FingerprintAdapter().perform(fingerprint(url.path), slices: SliceStore())
        let expected: ResultDocument = [
            "path": .init(url.path),
            "sha256": "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
            "bytes": 3, "device": .number(Double(identity.st_dev)), "inode": .number(Double(identity.st_ino)),
        ]
        XCTAssertEqual(result, .document(expected))
        let empty = try write("", "empty.bin")
        let emptyResult = try await FingerprintAdapter().perform(fingerprint(empty.path, limit: 0), slices: SliceStore())
        guard case let .document(document) = emptyResult else { return XCTFail("fingerprint was not a document") }
        XCTAssertEqual(document.object?["sha256"], "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855")
        XCTAssertEqual(document.object?["bytes"], 0)
    }

    func testFingerprintRefusesMissingUnreadableNonRegularLinkedAndOverLimitFiles() async throws {
        let adapter = FingerprintAdapter()
        let missing = root.appendingPathComponent("missing.bin").path
        await refusal(adapter, fingerprint(missing), .platform("No such file or directory"))
        let unreadable = try write("abc", "locked.txt")
        try FileManager.default.setAttributes([.posixPermissions: 0o000], ofItemAtPath: unreadable.path)
        await refusal(adapter, fingerprint(unreadable.path), .platform("Permission denied"))
        await refusal(adapter, fingerprint(root.path), .notAllowed("\(root.path) is not a regular file"))
        let link = root.appendingPathComponent("link.bin")
        try FileManager.default.createSymbolicLink(at: link, withDestinationURL: unreadable)
        await refusal(adapter, fingerprint(link.path), .platform("Too many levels of symbolic links"))
        let large = try write("abc", "large.bin")
        await refusal(adapter, fingerprint(large.path, limit: 2), .tooLarge(3, 2))
        for limit in [-1, Int.max] {
            await refusal(adapter, fingerprint(large.path, limit: limit), .invalidArgument("Invalid file byte limit"))
        }
    }

    func testEveryAdapterRefusesEachMissingRequiredFieldWithoutWriting() async throws {
        let cases: [(any CapabilityAdapter, Ask, CapabilityError)] = [
            (ListDirectoriesAdapter(), Ask(code: 2, ticket: "t", fields: []), .invalidArgument("list-directories has no valid entry limit")),
            (ListDirectoriesAdapter(), Ask(code: 2, ticket: "t", fields: [field(2, whole: 1)]), .invalidArgument("list-directories has no valid paths")),
            (ListDirectoriesAdapter(), Ask(code: 2, ticket: "t", fields: [field(1, root.path), field(2, whole: 1)]),
             .invalidArgument("list-directories has no valid slice")),
            (ReadPropertyListsAdapter(), Ask(code: 3, ticket: "t", fields: []), .invalidArgument("read-plists has no valid byte limit")),
            (ReadPropertyListsAdapter(), Ask(code: 3, ticket: "t", fields: [field(4, whole: 1)]), .invalidArgument("read-plists has no valid paths")),
            (ReadPropertyListsAdapter(), Ask(code: 3, ticket: "t", fields: [field(1, root.path), field(4, whole: 1)]),
             .invalidArgument("read-plists has no valid slice")),
            (ReadTextsAdapter(), Ask(code: 4, ticket: "t", fields: []), .invalidArgument("read-texts has no valid byte limit")),
            (ReadTextsAdapter(), Ask(code: 4, ticket: "t", fields: [field(2, whole: 1)]), .invalidArgument("read-texts has no valid paths")),
            (ReadTextsAdapter(), Ask(code: 4, ticket: "t", fields: [field(1, root.path), field(2, whole: 1)]),
             .invalidArgument("read-texts has no valid slice")),
            (FingerprintAdapter(), Ask(code: 5, ticket: "t", fields: []), .invalidArgument("fingerprint has no valid path")),
            (FingerprintAdapter(), Ask(code: 5, ticket: "t", fields: [field(1, root.path)]), .invalidArgument("fingerprint has no valid byte limit")),
        ]
        for (adapter, ask, expected) in cases { await refusal(adapter, ask, expected) }
    }

    @MainActor
    func testAdaptersDeclareOnlyTheirKindsAndRunnerRefusesAnUnknownKind() {
        let adapters: [any CapabilityAdapter] = [ListDirectoriesAdapter(), ReadPropertyListsAdapter(), ReadTextsAdapter(), FingerprintAdapter()]
        XCTAssertEqual(adapters.map(\.kinds), [["list-directories"], ["read-plists"], ["read-texts"], ["fingerprint"]])
        for adapter in adapters { XCTAssertFalse(adapter.kinds.contains("not-a-file-capability")) }
        let runner = CapabilityRunner(adapters: adapters, slices: SliceStore())
        XCTAssertEqual(runner.kinds, ["fingerprint", "list-directories", "read-plists", "read-texts"])
        XCTAssertFalse(runner.knows("not-a-file-capability"))
        let answered = expectation(description: "unknown kind refused")
        runner.run(Ask(code: 26, ticket: "unknown", fields: [])) { result in
            XCTAssertEqual(result, .failure(.unknownKind("")))
            answered.fulfill()
        }
        wait(for: [answered], timeout: 1)
    }
}
