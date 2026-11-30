import XCTest

@testable import OspreyShared

// Tally, linked into this suite by `view.sh --prepare`, opened and played through the shared frame
// with no window: the headless check both view hosts run ([NATIVE-SHM-VIEW]).

@MainActor
final class SelfCheckTests: XCTestCase {
    func testTallyOpensAndPlaysItsWholeJourneyThroughTheCheckedFrame() {
        XCTAssertEqual(SelfCheck.opened(), 0, "Tally's first frame draws controls and reports nothing wrong")
        XCTAssertEqual(SelfCheck.run(), 0, "Tally's journey holds every fact the C reference host checks")
        XCTAssertEqual(SelfCheck.run(), 0, "A second journey in the same process starts from a fresh frame")
    }
}

