import Foundation
import XCTest

/// The folder of the repository: four steps above this file.
let repositoryRoot: URL = URL(fileURLWithPath: #filePath)
    .deletingLastPathComponent().deletingLastPathComponent()
    .deletingLastPathComponent().deletingLastPathComponent()

/// Read a text file of the repository; a missing file is a failure of the test.
func readText(_ path: String, file: StaticString = #filePath, line: UInt = #line) -> String {
    let url = repositoryRoot.appendingPathComponent(path)
    guard let text = try? String(contentsOf: url, encoding: .utf8) else {
        XCTFail("cannot read \(url.path)", file: file, line: line)
        return ""
    }
    return text
}

/// The names of the C functions in the headers of the C library.
func headerFunctionNames() -> [String] {
    let folder = repositoryRoot.appendingPathComponent("capi/include")
    let files = (try? FileManager.default.contentsOfDirectory(atPath: folder.path)) ?? []
    var names = Set<String>()
    for file in files where file.hasPrefix("ricemath_viewfactor") && file.hasSuffix(".h") {
        let text = readText("capi/include/\(file)")
        let pattern = try! NSRegularExpression(pattern: #"\b(rm_viewfactor_[a-z0-9_]+)\("#)
        let range = NSRange(text.startIndex..., in: text)
        for match in pattern.matches(in: text, range: range) {
            names.insert(String(text[Range(match.range(at: 1), in: text)!]))
        }
    }
    return names.sorted()
}
