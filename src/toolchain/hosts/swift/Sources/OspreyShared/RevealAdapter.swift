#if os(macOS)
import AppKit
import Foundation

// Implements [UI-EFFECTS]: reveals one absolute path in Finder on macOS. A relative path or a path
// that does not exist is refused with a typed error before asking the system file viewer.
public struct RevealAdapter: CapabilityAdapter {
    public let kinds = ["reveal"]
    private let opener: @MainActor @Sendable (URL) -> Void

    /// Finder's file viewer, or `opener` standing in for it in tests.
    public init(opener: @escaping @MainActor @Sendable (URL) -> Void = { NSWorkspace.shared.activateFileViewerSelecting([$0]) }) {
        self.opener = opener
    }

    public func perform(_ ask: Ask, slices: SliceStore) async throws -> AskResult {
        let raw = try required(ask, text: 1, "path")
        guard !raw.isEmpty else {
            throw CapabilityError.invalidArgument("reveal has no valid path")
        }
        guard raw.hasPrefix("/") else {
            throw CapabilityError.invalidArgument("Reveal needs an absolute path")
        }
        let url = URL(fileURLWithPath: raw).standardizedFileURL
        guard FileManager.default.fileExists(atPath: url.path) else {
            throw CapabilityError.platform("No such file or folder: \(url.path)")
        }
        await MainActor.run { opener(url) }
        return .document(.object([:]))
    }
}
#endif
