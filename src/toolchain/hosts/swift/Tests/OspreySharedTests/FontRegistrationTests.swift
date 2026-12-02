import AppKit
import XCTest

@testable import OspreyShared

// An application's typefaces travel with it ([WORKBENCH-DESIGN-TYPE]): the faces in its resources'
// `fonts` folder register for this process alone, a face under the application's own name is drawn
// by the PostScript name its file registers, and only an application that bundles this host's faces
// sets every line's box exactly.

@MainActor
final class FontRegistrationTests: XCTestCase {
    private var resources: URL?

    override func tearDown() async throws {
        if let resources { try? FileManager.default.removeItem(at: resources) }
        FontRegistration.named = [:]
        FontRegistration.exactLines = true
        try await super.tearDown()
    }

    /// Resources whose `fonts` folder holds each system face under the name given.
    private func bundling(_ faces: [String: String]) throws -> URL {
        let root = FileManager.default.temporaryDirectory.appendingPathComponent("fonts-\(UUID().uuidString)")
        let fonts = root.appendingPathComponent("fonts")
        try FileManager.default.createDirectory(at: fonts, withIntermediateDirectories: true)
        for (name, system) in faces {
            try FileManager.default.copyItem(at: URL(fileURLWithPath: "/System/Library/Fonts/Supplemental/\(system)"), to: fonts.appendingPathComponent(name))
        }
        try "not a face".write(to: fonts.appendingPathComponent("notes.txt"), atomically: true, encoding: .utf8)
        resources = root
        return root
    }

    func testBundledFacesRegisterForTheProcessUnderTheApplicationsNames() throws {
        FontRegistration.exactLines = false
        FontRegistration.named = [:]
        FontRegistration.configureTextRendering(resources: nil)
        FontRegistration.registerBundled(resources: nil)
        XCTAssertFalse(FontRegistration.exactLines, "An application with no resources keeps the platform's line boxes")
        XCTAssertEqual(FontRegistration.named, [:])

        let plain = try bundling(["House.ttf": "Apple Chancery.ttf"])
        FontRegistration.configureTextRendering(resources: plain)
        XCTAssertFalse(FontRegistration.exactLines, "Faces of its own alone do not ask for exact lines")
        FontRegistration.registerBundled(resources: plain)
        XCTAssertEqual(FontRegistration.named, ["House": "Apple-Chancery"], "A face is drawn by the PostScript name its file registers")
        XCTAssertNotNil(NSFont(name: "Apple-Chancery", size: 12))
        try FileManager.default.removeItem(at: plain)

        let workbench = try bundling(["STIXTwoText.ttf": "Andale Mono.ttf", "Mono.otf": "Andale Mono.ttf", "Broken.ttf": "Andale Mono.ttf"])
        try Data("not a font".utf8).write(to: workbench.appendingPathComponent("fonts/Broken.ttf"))
        FontRegistration.named = [:]
        FontRegistration.configureTextRendering(resources: workbench)
        XCTAssertTrue(FontRegistration.exactLines, "An application that bundles this host's faces sets every line's box exactly")
        FontRegistration.registerBundled(resources: workbench)
        XCTAssertEqual(FontRegistration.named, ["Mono": "AndaleMono"], "This host's own faces and an unreadable file take no name; a text file is no face")
        FontRegistration.registerBundled(resources: FileManager.default.temporaryDirectory.appendingPathComponent("no-such-\(UUID().uuidString)"))
        XCTAssertEqual(FontRegistration.named, ["Mono": "AndaleMono"], "Resources with no fonts folder change nothing")
    }
}
