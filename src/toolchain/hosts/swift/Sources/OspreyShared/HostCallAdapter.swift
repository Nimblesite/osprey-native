#if os(macOS)
import AppKit
import Foundation

// Implements [UI-EFFECTS]: the `apple` host-call namespace on macOS — `open-url` opens an HTTPS
// URL in the default browser and `clipboard` reads or writes the system pasteboard. Every unknown
// namespace, unknown operation or non-HTTPS URL is refused with a typed error.
public struct HostCallAdapter: CapabilityAdapter {
    public let kinds = ["host-call"]
    private let openURL: @MainActor @Sendable (URL) -> Bool
    private let readClipboard: @MainActor @Sendable () -> String
    private let writeClipboard: @MainActor @Sendable (String) -> Void

    /// The system browser and pasteboard, or injected doubles for tests.
    public init(
        openURL: @escaping @MainActor @Sendable (URL) -> Bool = { NSWorkspace.shared.open($0) },
        readClipboard: @escaping @MainActor @Sendable () -> String = { NSPasteboard.general.string(forType: .string) ?? "" },
        writeClipboard: @escaping @MainActor @Sendable (String) -> Void = { text in
            NSPasteboard.general.clearContents()
            NSPasteboard.general.setString(text, forType: .string)
        }
    ) {
        self.openURL = openURL
        self.readClipboard = readClipboard
        self.writeClipboard = writeClipboard
    }

    public func perform(_ ask: Ask, slices: SliceStore) async throws -> AskResult {
        let space = ask.text(1)
        guard space == "apple" else {
            throw CapabilityError.notAllowed("This host answers no \(space) host-calls")
        }
        let operation = ask.text(2)
        switch operation {
        case "open-url": return try await performOpenURL(ask)
        case "clipboard": return await performClipboard(ask)
        default: throw CapabilityError.notAllowed("This host answers no \(operation) host-call")
        }
    }

    private func performOpenURL(_ ask: Ask) async throws -> AskResult {
        guard let address = ask.pairs(3).first?.0, !address.isEmpty,
              let url = URL(string: address), let scheme = url.scheme?.lowercased() else {
            throw CapabilityError.invalidArgument("open-url has no valid url")
        }
        guard scheme == "https" else {
            throw CapabilityError.notAllowed("Only https URLs open")
        }
        let opened = await MainActor.run { openURL(url) }
        guard opened else {
            throw CapabilityError.platform("Could not open \(address)")
        }
        return .document(.object([:]))
    }

    private func performClipboard(_ ask: Ask) async -> AskResult {
        let words = ask.pairs(3).first?.0 ?? ""
        if words.isEmpty {
            let text = await MainActor.run { readClipboard() }
            return .document(.object(["text": .string(text)]))
        }
        await MainActor.run { writeClipboard(words) }
        return .document(.object([:]))
    }
}
#endif
