import Foundation
import XCTest

final class CoverageTests: XCTestCase {
    /// The text of all source files of the library.
    private func librarySource() -> String {
        let path = "swift/Sources/RiceMathViewfactor"
        let folder = repositoryRoot.appendingPathComponent(path)
        let files = (try? FileManager.default.contentsOfDirectory(atPath: folder.path)) ?? []
        XCTAssertFalse(files.isEmpty, "no source file in \(path)")
        return files.filter { $0.hasSuffix(".swift") }.map { readText("\(path)/\($0)") }.joined()
    }

    private func exceptions() -> [String: String] {
        var map: [String: String] = [:]
        for line in readText("swift/not-in-this-package.tsv").split(separator: "\n") {
            let cells = line.split(separator: "\t", maxSplits: 1).map(String.init)
            XCTAssertEqual(cells.count, 2, "bad line in not-in-this-package.tsv: \(line)")
            if cells.count == 2 { map[cells[0]] = cells[1] }
        }
        return map
    }

    func testEveryHeaderFunctionHasACallOrAReason() {
        let names = headerFunctionNames()
        XCTAssertFalse(names.isEmpty, "found no function in the C headers")
        let source = librarySource()
        let reasons = exceptions()
        for name in names {
            let called = source.contains("\(name)(")
            let reason = reasons[name]
            XCTAssertTrue(
                called || reason != nil,
                "\(name) has no Swift call and no line in not-in-this-package.tsv")
            XCTAssertFalse(
                called && reason != nil,
                "\(name) has a Swift call and a line in not-in-this-package.tsv")
            if let reason { XCTAssertFalse(reason.isEmpty, "\(name) has an empty reason") }
        }
    }

    func testExceptionListNamesOnlyHeaderFunctions() {
        let names = Set(headerFunctionNames())
        for name in exceptions().keys {
            XCTAssertTrue(
                names.contains(name), "\(name) is in not-in-this-package.tsv but not in the headers")
        }
    }

    func testPageTableNamesEveryWrappedFunction() {
        let page = readText("swift/README.md")
        let source = librarySource()
        let pattern = try! NSRegularExpression(pattern: #"public func (\w+)\("#)
        let range = NSRange(source.startIndex..., in: source)
        var count = 0
        for match in pattern.matches(in: source, range: range) {
            let name = String(source[Range(match.range(at: 1), in: source)!])
            count += 1
            XCTAssertTrue(page.contains("`\(name)`"), "the page has no line for \(name)")
        }
        XCTAssertGreaterThan(count, 0)
    }
}
