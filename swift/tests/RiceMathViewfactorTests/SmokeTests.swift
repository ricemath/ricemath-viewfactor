import XCTest
@testable import RiceMathViewfactor

final class SmokeTests: XCTestCase {
    func testVersion() {
        XCTAssertFalse(version().isEmpty)
    }
}
