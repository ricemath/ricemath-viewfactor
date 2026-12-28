import Foundation
import RiceMathViewfactor

let f = try parallelRectangles(1.0, 1.0, 1.0)
print(String(format: "parallel rectangles: %.6f", f))

do {
    _ = try parallelRectangles(-1.0, 1.0, 1.0)
} catch let error as ViewFactorError {
    print("kind: \(error.kind)")
    print("field: \(error.field)")
    print("reason: \(error.reason)")
}

let r = try parallelRectangles(
    Measured(1.0, stdDev: 0.01), Measured(1.0, stdDev: 0.01), Measured(1.0))
print(String(format: "uncertain: %.6f +- %.6f", r.value, r.stdDev))
print("note: \(r.note ?? "none")")
