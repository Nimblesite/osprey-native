import XCTest

@testable import OspreyShared

// The application cancels what it asked for ([UI-EFFECTS]): a cancel names the ticket, answers at
// once, and the cancelled ask's late answer is discarded rather than written into the core; a kind
// no adapter answers is refused by name, and an ask that was never sent cancels nothing.

/// An adapter whose answer comes after its ask was cancelled, and which hears that nobody took it.
private final class LateAdapter: CapabilityAdapter, @unchecked Sendable {
    let kinds = ["http"]
    private let lock = NSLock()
    private var heard: [String] = []

    var discards: [String] {
        lock.lock()
        defer { lock.unlock() }
        return heard
    }

    func perform(_ ask: Ask, slices: SliceStore) async throws -> AskResult {
        // The cancellation ends the wait early; the answer still comes, as a slow server's would.
        try? await Task.sleep(for: .seconds(5))
        slices.write("late", "should never land")
        return .bare("late answer to \(ask.ticket)")
    }

    func discarded(_ ask: Ask, _ value: AskResult) {
        lock.lock()
        defer { lock.unlock() }
        heard.append("\(ask.ticket): \(value)")
    }
}

/// An adapter that keeps the protocol's own answer to a discarded result.
private struct QuietAdapter: CapabilityAdapter {
    let kinds = ["reveal"]

    func perform(_ ask: Ask, slices: SliceStore) async throws -> AskResult {
        try? await Task.sleep(for: .seconds(5))
        return .bare("unheard")
    }
}

@MainActor
final class CapabilityRunnerTests: XCTestCase {
    private func ask(_ kind: String, _ ticket: String, _ words: String = "") -> Ask {
        Ask(code: Int64((sharedCapabilities.firstIndex(of: kind) ?? -2) + 1), ticket: ticket, fields: [AskField(field: 1, number: 0, text: words)])
    }

    func testACancelAnswersAtOnceAndTheCancelledAnswerIsDiscarded() async {
        let late = LateAdapter()
        let slices = SliceStore()
        let runner = CapabilityRunner(adapters: [late, QuietAdapter()], slices: slices)
        XCTAssertEqual(runner.kinds, ["http", "reveal"])
        XCTAssertTrue(runner.knows("cancel"), "Every host answers a cancel")
        XCTAssertFalse(runner.knows("run"))

        var answers: [String: Result<AskResult, CapabilityError>] = [:]
        let slow = expectation(description: "the slow ask answers")
        let quiet = expectation(description: "the quiet ask answers")
        runner.run(ask("http", "slow")) { answers["slow"] = $0; slow.fulfill() }
        runner.run(ask("reveal", "quiet")) { answers["quiet"] = $0; quiet.fulfill() }
        runner.run(ask("cancel", "c1", "slow")) { answers["c1"] = $0 }
        runner.run(ask("cancel", "c2", "quiet")) { answers["c2"] = $0 }
        runner.run(ask("cancel", "c3", "never-sent")) { answers["c3"] = $0 }
        runner.run(ask("run", "nobody")) { answers["nobody"] = $0 }
        for ticket in ["c1", "c2", "c3"] {
            XCTAssertEqual(answers[ticket], .success(.document(.object([:]))), "\(ticket) answers at once")
        }
        XCTAssertEqual(answers["nobody"], .failure(.unknownKind("run")), "A kind no adapter answers is refused by name")
        await fulfillment(of: [slow, quiet], timeout: 3)
        XCTAssertEqual(answers["slow"], .failure(.cancelled), "The cancelled ask is answered as cancelled")
        XCTAssertEqual(answers["quiet"], .failure(.cancelled))
        XCTAssertEqual(late.discards, ["slow: \(AskResult.bare("late answer to slow"))"], "Its late answer is handed back, unheard")
        XCTAssertEqual(slices.text("late"), "", "A cancelled ask writes nothing into the core")
    }
}
