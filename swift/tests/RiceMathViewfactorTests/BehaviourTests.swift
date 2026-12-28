import Foundation
import XCTest

@testable import RiceMathViewfactor

final class BehaviourTests: XCTestCase {
    func testVersionIsNotEmpty() {
        XCTAssertFalse(version().isEmpty)
    }

    func testInvalidInputGivesKindFieldAndPosition() {
        XCTAssertThrowsError(try parallelRectangles(-1.0, 1.0, 1.0)) { error in
            let e = error as? ViewFactorError
            XCTAssertEqual(e?.kind, .invalidInput)
            XCTAssertEqual(e?.field, "a")
            XCTAssertEqual(e?.position, 0)
            XCTAssertFalse(e?.reason.isEmpty ?? true)
        }
    }

    func testNaNInputIsRejected() {
        XCTAssertThrowsError(try reciprocity(Double.nan, 1.0, 1.0)) { error in
            XCTAssertEqual((error as? ViewFactorError)?.kind, .invalidInput)
        }
    }

    func testNoValueKind() {
        XCTAssertThrowsError(try reciprocity(1.0, 4.0, 1.0)) { error in
            XCTAssertEqual((error as? ViewFactorError)?.kind, .noValue)
        }
    }

    func testFloatMatchesDoubleClosely() throws {
        let d = try parallelRectangles(1.0, 1.0, 1.0)
        let f = try parallelRectangles(Float(1), Float(1), Float(1))
        XCTAssertEqual(Double(f), d, accuracy: 1e-6)
    }

    func testRectangleCall() throws {
        let r1 = Rect(x0: 0, x1: 1, y0: 0, y1: 1)
        let r2 = Rect(x0: 0, x1: 1, y0: 0, y1: 1)
        let offset = try parallelRectanglesOffset(r1, r2, 1.0)
        XCTAssertEqual(offset, try parallelRectangles(1.0, 1.0, 1.0), accuracy: 1e-12)
    }

    func testArrayCallAndEmptyArray() throws {
        XCTAssertEqual(try summationRemainder([0.25, 0.25]), 0.5, accuracy: 1e-15)
        XCTAssertEqual(try summationRemainder([Double]()), 1.0, accuracy: 1e-15)
        XCTAssertThrowsError(try summationRemainder([0.75, 0.75])) { error in
            XCTAssertNotNil(error as? ViewFactorError)
        }
    }

    func testTriangleNeedsThreeNumbers() {
        XCTAssertThrowsError(try sphereToTriangle([0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0])) {
            error in
            let e = error as? ViewFactorError
            XCTAssertEqual(e?.kind, .invalidInput)
            XCTAssertEqual(e?.field, "p0")
        }
    }

    func testGrayEnclosureTwoSurfaces() throws {
        let q = try grayEnclosureHeatFlows(2, [0.0, 1, 1, 0], [1.0, 1], [1.0, 1], [10.0, 0])
        XCTAssertEqual(q.count, 2)
        XCTAssertEqual(q[0] + q[1], 0, accuracy: 1e-9)
        XCTAssertThrowsError(try grayEnclosureHeatFlows(0, [Double](), [Double](), [Double](), [Double]())) { error in
            XCTAssertEqual((error as? ViewFactorError)?.field, "n")
        }
    }

    func testMeasuredValueAgreesWithPlainAndHasStdDev() throws {
        let plain = try parallelRectangles(1.0, 1.0, 1.0)
        let r = try parallelRectangles(
            Measured(1.0, stdDev: 0.01), Measured(1.0, stdDev: 0.01), Measured(1.0))
        XCTAssertEqual(r.value, plain)
        XCTAssertGreaterThan(r.stdDev, 0)
        XCTAssertNil(r.note)
    }

    func testMeasuredRejectsNegativeStdDev() {
        XCTAssertThrowsError(
            try parallelRectangles(Measured(1.0, stdDev: -1), Measured(1.0), Measured(1.0))
        ) { error in
            XCTAssertEqual((error as? ViewFactorError)?.field, "std_dev")
        }
    }

    func testPropagateGivesGradientAndChecksLengths() throws {
        let r = try parallelRectanglesPropagate([1.0, 1.0, 1.0], [0.01, 0.01, 0.0])
        XCTAssertEqual(r.gradient.count, 3)
        XCTAssertEqual(r.value, try parallelRectangles(1.0, 1.0, 1.0))
        let c = try parallelRectanglesPropagate(
            [1.0, 1.0, 1.0], [0.01, 0.01, 0.0], corr: [1, 0, 0, 0, 1, 0, 0, 0, 1])
        XCTAssertEqual(c.stdDev, r.stdDev, accuracy: 1e-15)
        XCTAssertThrowsError(try parallelRectanglesPropagate([1.0, 1.0, 1.0], [0.01])) { error in
            XCTAssertEqual((error as? ViewFactorError)?.field, "stdDev")
        }
    }

    func testNoteTextIsNotEmpty() {
        XCTAssertFalse(noteText(1).isEmpty)
    }

    func testErrorCodeLayout() {
        let e = ViewFactorError(kind: .noValue, position: 2, field: "x", reason: "r")
        XCTAssertEqual(e.code, 2 + 256 * 3)
        XCTAssertNil(ErrorKind(rawValue: 9))
    }
}

final class ThreadTests: XCTestCase {
    private final class Box: @unchecked Sendable {
        private let lock = NSLock()
        private var items: [Double] = []
        func add(_ value: Double) {
            lock.lock()
            items.append(value)
            lock.unlock()
        }
        var all: [Double] {
            lock.lock()
            defer { lock.unlock() }
            return items
        }
    }

    func testFourThreadsGiveTheSerialResult() throws {
        let expected = try parallelRectangles(2.0, 3.0, 1.0)
        let box = Box()
        let group = DispatchGroup()
        for _ in 0..<4 {
            group.enter()
            Thread.detachNewThread {
                for _ in 0..<2000 {
                    if let v = try? parallelRectangles(2.0, 3.0, 1.0) { box.add(v) }
                }
                group.leave()
            }
        }
        group.wait()
        XCTAssertEqual(box.all.count, 8000)
        XCTAssertTrue(box.all.allSatisfy { $0 == expected })
    }
}
