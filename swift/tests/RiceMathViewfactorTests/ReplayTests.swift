import Foundation
import XCTest

@testable import RiceMathViewfactor

final class ReplayTests: XCTestCase {
    private func number(_ cell: String) -> Double {
        guard let value = Double(cell.lowercased()) else {
            XCTFail("not a number: \(cell)")
            return .nan
        }
        return value
    }

    /// Replay one data file; give the number of rows and the functions that were replayed.
    private func replay<T: BinaryFloatingPoint>(
        _ path: String, _ table: [String: @Sendable ([T]) throws -> T], _ eps: Double
    ) -> (rows: Int, seen: Set<String>) {
        var header: [String] = []
        var rows = 0
        var seen = Set<String>()
        for line in readText(path).split(separator: "\n", omittingEmptySubsequences: true) {
            if line.hasPrefix("#") { continue }
            let cells = line.split(separator: "\t", omittingEmptySubsequences: false).map(String.init)
            if header.isEmpty {
                header = cells
                continue
            }
            func cell(_ name: String) -> String { cells[header.firstIndex(of: name)!] }
            let function = cell("function")
            var values: [T] = []
            for i in 1...9 where cell("a\(i)") != "-" { values.append(T(number(cell("a\(i)")))) }
            guard let call = table[function] else {
                XCTFail("\(path): no Swift call for \(function)")
                continue
            }
            rows += 1
            seen.insert(function)
            let place = "\(path) \(function) \(values)"
            let error = cell("error")
            do {
                let y = Double(try call(values))
                if error != "-" {
                    XCTFail("\(place): expected \(error), got \(y)")
                    continue
                }
                let oracle = number(cell("o"))
                let bound = number(cell("k")) * eps * number(cell("scale"))
                XCTAssertTrue(
                    abs(y - oracle) <= bound && !y.isNaN,
                    "\(place): got \(y) oracle \(oracle) bound \(bound)")
                if cell("x") != "-" {
                    let x = number(cell("x"))
                    XCTAssertTrue(
                        abs(y - x) <= bound + abs(x - oracle), "\(place): second route disagrees")
                }
            } catch let thrown as ViewFactorError {
                if error == "NoValue" {
                    XCTAssertEqual(thrown.kind, .noValue, place)
                } else if error.hasPrefix("InvalidInput:") {
                    XCTAssertEqual(thrown.kind, .invalidInput, place)
                    XCTAssertEqual(
                        thrown.field, String(error.dropFirst("InvalidInput:".count)), place)
                } else {
                    XCTFail("\(place): unexpected \(thrown)")
                }
            } catch {
                XCTFail("\(place): unexpected \(error)")
            }
        }
        return (rows, seen)
    }

    private func report(_ label: String, _ table: [String], _ seen: Set<String>) {
        let names = table.sorted().filter { !seen.contains($0) }
        print("no replay data (\(label)): the replay files have no row for: \(names.joined(separator: ", "))")
    }

    func testReplayDouble() {
        let result = replay("tests/fixtures/values.tsv", replayDouble, Double.ulpOfOne)
        XCTAssertGreaterThan(result.rows, 1000)
        report("double", Array(replayDouble.keys), result.seen)
    }

    func testReplayFloat() {
        let result = replay("tests/fixtures/values_f32.tsv", replayFloat, Double(Float.ulpOfOne))
        XCTAssertGreaterThan(result.rows, 1000)
        report("float", Array(replayFloat.keys), result.seen)
    }
}
