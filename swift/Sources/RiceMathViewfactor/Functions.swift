// DO NOT EDIT: written by tools/gen_swift.py from the C headers.
// Change the generator, then run it again.

import CRiceMathViewfactor

/// Calls the C function `annulus_to_coaxial_annulus`.
public func annulusToCoaxialAnnulus(_ r1Inner: Double, _ r1Outer: Double, _ r2Inner: Double, _ r2Outer: Double, _ h: Double) throws -> Double {
    var out: Double = 0
    try checked { detailP in
        rm_viewfactor_annulus_to_coaxial_annulus(r1Inner, r1Outer, r2Inner, r2Outer, h, &out, detailP)
    }
    return out
}

/// Calls the C function `annulus_to_coaxial_annulus_f32`.
public func annulusToCoaxialAnnulus(_ r1Inner: Float, _ r1Outer: Float, _ r2Inner: Float, _ r2Outer: Float, _ h: Float) throws -> Float {
    var out: Float = 0
    try checked { detailP in
        rm_viewfactor_annulus_to_coaxial_annulus_f32(r1Inner, r1Outer, r2Inner, r2Outer, h, &out, detailP)
    }
    return out
}

/// Calls the C function `annulus_to_coaxial_annulus_f32_u`.
public func annulusToCoaxialAnnulus(_ r1Inner: MeasuredF32, _ r1Outer: MeasuredF32, _ r2Inner: MeasuredF32, _ r2Outer: MeasuredF32, _ h: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    try checked { detailP in
        rm_viewfactor_annulus_to_coaxial_annulus_f32_u(r1Inner.c, r1Outer.c, r2Inner.c, r2Outer.c, h.c, &out, detailP)
    }
    return MeasuredResultF32(out)
}

/// Calls the C function `annulus_to_coaxial_annulus_propagate`.
public func annulusToCoaxialAnnulusPropagate(_ value: [Double], _ stdDev: [Double], corr: [Double]? = nil) throws -> PropagatedResult {
    try requireLength(stdDev.count, value.count, "stdDev", 1)
    if let corr { try requireLength(corr.count, value.count * value.count, "corr", 2) }
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: value.count)
    try checked { detailP in
        value.withUnsafeBufferPointer { valueP in
            stdDev.withUnsafeBufferPointer { stdDevP in
                gradient.withUnsafeMutableBufferPointer { gradientP in
                    withOptionalBuffer(corr) { corrP in
                        rm_viewfactor_annulus_to_coaxial_annulus_propagate(valueP.baseAddress, stdDevP.baseAddress, corrP, &outValue, &outStdDev, &outNote, gradientP.baseAddress, detailP)
                    }
                }
            }
        }
    }
    return PropagatedResult(value: outValue, stdDev: outStdDev, note: outNote, gradient: gradient)
}

/// Calls the C function `annulus_to_coaxial_annulus_propagate_f32`.
public func annulusToCoaxialAnnulusPropagate(_ value: [Float], _ stdDev: [Float], corr: [Float]? = nil) throws -> PropagatedResultF32 {
    try requireLength(stdDev.count, value.count, "stdDev", 1)
    if let corr { try requireLength(corr.count, value.count * value.count, "corr", 2) }
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: value.count)
    try checked { detailP in
        value.withUnsafeBufferPointer { valueP in
            stdDev.withUnsafeBufferPointer { stdDevP in
                gradient.withUnsafeMutableBufferPointer { gradientP in
                    withOptionalBuffer(corr) { corrP in
                        rm_viewfactor_annulus_to_coaxial_annulus_propagate_f32(valueP.baseAddress, stdDevP.baseAddress, corrP, &outValue, &outStdDev, &outNote, gradientP.baseAddress, detailP)
                    }
                }
            }
        }
    }
    return PropagatedResultF32(value: outValue, stdDev: outStdDev, note: outNote, gradient: gradient)
}

/// Calls the C function `annulus_to_coaxial_annulus_u`.
public func annulusToCoaxialAnnulus(_ r1Inner: Measured, _ r1Outer: Measured, _ r2Inner: Measured, _ r2Outer: Measured, _ h: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    try checked { detailP in
        rm_viewfactor_annulus_to_coaxial_annulus_u(r1Inner.c, r1Outer.c, r2Inner.c, r2Outer.c, h.c, &out, detailP)
    }
    return MeasuredResult(out)
}

/// Calls the C function `annulus_to_coaxial_disk`.
public func annulusToCoaxialDisk(_ rInner: Double, _ rOuter: Double, _ r2: Double, _ h: Double) throws -> Double {
    var out: Double = 0
    try checked { detailP in
        rm_viewfactor_annulus_to_coaxial_disk(rInner, rOuter, r2, h, &out, detailP)
    }
    return out
}

/// Calls the C function `annulus_to_coaxial_disk_f32`.
public func annulusToCoaxialDisk(_ rInner: Float, _ rOuter: Float, _ r2: Float, _ h: Float) throws -> Float {
    var out: Float = 0
    try checked { detailP in
        rm_viewfactor_annulus_to_coaxial_disk_f32(rInner, rOuter, r2, h, &out, detailP)
    }
    return out
}

/// Calls the C function `annulus_to_coaxial_disk_f32_u`.
public func annulusToCoaxialDisk(_ rInner: MeasuredF32, _ rOuter: MeasuredF32, _ r2: MeasuredF32, _ h: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    try checked { detailP in
        rm_viewfactor_annulus_to_coaxial_disk_f32_u(rInner.c, rOuter.c, r2.c, h.c, &out, detailP)
    }
    return MeasuredResultF32(out)
}

/// Calls the C function `annulus_to_coaxial_disk_propagate`.
public func annulusToCoaxialDiskPropagate(_ value: [Double], _ stdDev: [Double], corr: [Double]? = nil) throws -> PropagatedResult {
    try requireLength(stdDev.count, value.count, "stdDev", 1)
    if let corr { try requireLength(corr.count, value.count * value.count, "corr", 2) }
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: value.count)
    try checked { detailP in
        value.withUnsafeBufferPointer { valueP in
            stdDev.withUnsafeBufferPointer { stdDevP in
                gradient.withUnsafeMutableBufferPointer { gradientP in
                    withOptionalBuffer(corr) { corrP in
                        rm_viewfactor_annulus_to_coaxial_disk_propagate(valueP.baseAddress, stdDevP.baseAddress, corrP, &outValue, &outStdDev, &outNote, gradientP.baseAddress, detailP)
                    }
                }
            }
        }
    }
    return PropagatedResult(value: outValue, stdDev: outStdDev, note: outNote, gradient: gradient)
}

/// Calls the C function `annulus_to_coaxial_disk_propagate_f32`.
public func annulusToCoaxialDiskPropagate(_ value: [Float], _ stdDev: [Float], corr: [Float]? = nil) throws -> PropagatedResultF32 {
    try requireLength(stdDev.count, value.count, "stdDev", 1)
    if let corr { try requireLength(corr.count, value.count * value.count, "corr", 2) }
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: value.count)
    try checked { detailP in
        value.withUnsafeBufferPointer { valueP in
            stdDev.withUnsafeBufferPointer { stdDevP in
                gradient.withUnsafeMutableBufferPointer { gradientP in
                    withOptionalBuffer(corr) { corrP in
                        rm_viewfactor_annulus_to_coaxial_disk_propagate_f32(valueP.baseAddress, stdDevP.baseAddress, corrP, &outValue, &outStdDev, &outNote, gradientP.baseAddress, detailP)
                    }
                }
            }
        }
    }
    return PropagatedResultF32(value: outValue, stdDev: outStdDev, note: outNote, gradient: gradient)
}

/// Calls the C function `annulus_to_coaxial_disk_u`.
public func annulusToCoaxialDisk(_ rInner: Measured, _ rOuter: Measured, _ r2: Measured, _ h: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    try checked { detailP in
        rm_viewfactor_annulus_to_coaxial_disk_u(rInner.c, rOuter.c, r2.c, h.c, &out, detailP)
    }
    return MeasuredResult(out)
}

/// Calls the C function `coaxial_cylinders_inner_to_outer`.
public func coaxialCylindersInnerToOuter(_ rInner: Double, _ rOuter: Double, _ l: Double) throws -> Double {
    var out: Double = 0
    try checked { detailP in
        rm_viewfactor_coaxial_cylinders_inner_to_outer(rInner, rOuter, l, &out, detailP)
    }
    return out
}

/// Calls the C function `coaxial_cylinders_inner_to_outer_f32`.
public func coaxialCylindersInnerToOuter(_ rInner: Float, _ rOuter: Float, _ l: Float) throws -> Float {
    var out: Float = 0
    try checked { detailP in
        rm_viewfactor_coaxial_cylinders_inner_to_outer_f32(rInner, rOuter, l, &out, detailP)
    }
    return out
}

/// Calls the C function `coaxial_cylinders_inner_to_outer_f32_u`.
public func coaxialCylindersInnerToOuter(_ rInner: MeasuredF32, _ rOuter: MeasuredF32, _ l: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    try checked { detailP in
        rm_viewfactor_coaxial_cylinders_inner_to_outer_f32_u(rInner.c, rOuter.c, l.c, &out, detailP)
    }
    return MeasuredResultF32(out)
}

/// Calls the C function `coaxial_cylinders_inner_to_outer_propagate`.
public func coaxialCylindersInnerToOuterPropagate(_ value: [Double], _ stdDev: [Double], corr: [Double]? = nil) throws -> PropagatedResult {
    try requireLength(stdDev.count, value.count, "stdDev", 1)
    if let corr { try requireLength(corr.count, value.count * value.count, "corr", 2) }
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: value.count)
    try checked { detailP in
        value.withUnsafeBufferPointer { valueP in
            stdDev.withUnsafeBufferPointer { stdDevP in
                gradient.withUnsafeMutableBufferPointer { gradientP in
                    withOptionalBuffer(corr) { corrP in
                        rm_viewfactor_coaxial_cylinders_inner_to_outer_propagate(valueP.baseAddress, stdDevP.baseAddress, corrP, &outValue, &outStdDev, &outNote, gradientP.baseAddress, detailP)
                    }
                }
            }
        }
    }
    return PropagatedResult(value: outValue, stdDev: outStdDev, note: outNote, gradient: gradient)
}

/// Calls the C function `coaxial_cylinders_inner_to_outer_propagate_f32`.
public func coaxialCylindersInnerToOuterPropagate(_ value: [Float], _ stdDev: [Float], corr: [Float]? = nil) throws -> PropagatedResultF32 {
    try requireLength(stdDev.count, value.count, "stdDev", 1)
    if let corr { try requireLength(corr.count, value.count * value.count, "corr", 2) }
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: value.count)
    try checked { detailP in
        value.withUnsafeBufferPointer { valueP in
            stdDev.withUnsafeBufferPointer { stdDevP in
                gradient.withUnsafeMutableBufferPointer { gradientP in
                    withOptionalBuffer(corr) { corrP in
                        rm_viewfactor_coaxial_cylinders_inner_to_outer_propagate_f32(valueP.baseAddress, stdDevP.baseAddress, corrP, &outValue, &outStdDev, &outNote, gradientP.baseAddress, detailP)
                    }
                }
            }
        }
    }
    return PropagatedResultF32(value: outValue, stdDev: outStdDev, note: outNote, gradient: gradient)
}

/// Calls the C function `coaxial_cylinders_inner_to_outer_u`.
public func coaxialCylindersInnerToOuter(_ rInner: Measured, _ rOuter: Measured, _ l: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    try checked { detailP in
        rm_viewfactor_coaxial_cylinders_inner_to_outer_u(rInner.c, rOuter.c, l.c, &out, detailP)
    }
    return MeasuredResult(out)
}

/// Calls the C function `coaxial_cylinders_outer_to_end`.
public func coaxialCylindersOuterToEnd(_ rInner: Double, _ rOuter: Double, _ l: Double) throws -> Double {
    var out: Double = 0
    try checked { detailP in
        rm_viewfactor_coaxial_cylinders_outer_to_end(rInner, rOuter, l, &out, detailP)
    }
    return out
}

/// Calls the C function `coaxial_cylinders_outer_to_end_f32`.
public func coaxialCylindersOuterToEnd(_ rInner: Float, _ rOuter: Float, _ l: Float) throws -> Float {
    var out: Float = 0
    try checked { detailP in
        rm_viewfactor_coaxial_cylinders_outer_to_end_f32(rInner, rOuter, l, &out, detailP)
    }
    return out
}

/// Calls the C function `coaxial_cylinders_outer_to_end_f32_u`.
public func coaxialCylindersOuterToEnd(_ rInner: MeasuredF32, _ rOuter: MeasuredF32, _ l: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    try checked { detailP in
        rm_viewfactor_coaxial_cylinders_outer_to_end_f32_u(rInner.c, rOuter.c, l.c, &out, detailP)
    }
    return MeasuredResultF32(out)
}

/// Calls the C function `coaxial_cylinders_outer_to_end_propagate`.
public func coaxialCylindersOuterToEndPropagate(_ value: [Double], _ stdDev: [Double], corr: [Double]? = nil) throws -> PropagatedResult {
    try requireLength(stdDev.count, value.count, "stdDev", 1)
    if let corr { try requireLength(corr.count, value.count * value.count, "corr", 2) }
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: value.count)
    try checked { detailP in
        value.withUnsafeBufferPointer { valueP in
            stdDev.withUnsafeBufferPointer { stdDevP in
                gradient.withUnsafeMutableBufferPointer { gradientP in
                    withOptionalBuffer(corr) { corrP in
                        rm_viewfactor_coaxial_cylinders_outer_to_end_propagate(valueP.baseAddress, stdDevP.baseAddress, corrP, &outValue, &outStdDev, &outNote, gradientP.baseAddress, detailP)
                    }
                }
            }
        }
    }
    return PropagatedResult(value: outValue, stdDev: outStdDev, note: outNote, gradient: gradient)
}

/// Calls the C function `coaxial_cylinders_outer_to_end_propagate_f32`.
public func coaxialCylindersOuterToEndPropagate(_ value: [Float], _ stdDev: [Float], corr: [Float]? = nil) throws -> PropagatedResultF32 {
    try requireLength(stdDev.count, value.count, "stdDev", 1)
    if let corr { try requireLength(corr.count, value.count * value.count, "corr", 2) }
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: value.count)
    try checked { detailP in
        value.withUnsafeBufferPointer { valueP in
            stdDev.withUnsafeBufferPointer { stdDevP in
                gradient.withUnsafeMutableBufferPointer { gradientP in
                    withOptionalBuffer(corr) { corrP in
                        rm_viewfactor_coaxial_cylinders_outer_to_end_propagate_f32(valueP.baseAddress, stdDevP.baseAddress, corrP, &outValue, &outStdDev, &outNote, gradientP.baseAddress, detailP)
                    }
                }
            }
        }
    }
    return PropagatedResultF32(value: outValue, stdDev: outStdDev, note: outNote, gradient: gradient)
}

/// Calls the C function `coaxial_cylinders_outer_to_end_u`.
public func coaxialCylindersOuterToEnd(_ rInner: Measured, _ rOuter: Measured, _ l: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    try checked { detailP in
        rm_viewfactor_coaxial_cylinders_outer_to_end_u(rInner.c, rOuter.c, l.c, &out, detailP)
    }
    return MeasuredResult(out)
}

/// Calls the C function `coaxial_cylinders_outer_to_inner`.
public func coaxialCylindersOuterToInner(_ rInner: Double, _ rOuter: Double, _ l: Double) throws -> Double {
    var out: Double = 0
    try checked { detailP in
        rm_viewfactor_coaxial_cylinders_outer_to_inner(rInner, rOuter, l, &out, detailP)
    }
    return out
}

/// Calls the C function `coaxial_cylinders_outer_to_inner_f32`.
public func coaxialCylindersOuterToInner(_ rInner: Float, _ rOuter: Float, _ l: Float) throws -> Float {
    var out: Float = 0
    try checked { detailP in
        rm_viewfactor_coaxial_cylinders_outer_to_inner_f32(rInner, rOuter, l, &out, detailP)
    }
    return out
}

/// Calls the C function `coaxial_cylinders_outer_to_inner_f32_u`.
public func coaxialCylindersOuterToInner(_ rInner: MeasuredF32, _ rOuter: MeasuredF32, _ l: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    try checked { detailP in
        rm_viewfactor_coaxial_cylinders_outer_to_inner_f32_u(rInner.c, rOuter.c, l.c, &out, detailP)
    }
    return MeasuredResultF32(out)
}

/// Calls the C function `coaxial_cylinders_outer_to_inner_propagate`.
public func coaxialCylindersOuterToInnerPropagate(_ value: [Double], _ stdDev: [Double], corr: [Double]? = nil) throws -> PropagatedResult {
    try requireLength(stdDev.count, value.count, "stdDev", 1)
    if let corr { try requireLength(corr.count, value.count * value.count, "corr", 2) }
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: value.count)
    try checked { detailP in
        value.withUnsafeBufferPointer { valueP in
            stdDev.withUnsafeBufferPointer { stdDevP in
                gradient.withUnsafeMutableBufferPointer { gradientP in
                    withOptionalBuffer(corr) { corrP in
                        rm_viewfactor_coaxial_cylinders_outer_to_inner_propagate(valueP.baseAddress, stdDevP.baseAddress, corrP, &outValue, &outStdDev, &outNote, gradientP.baseAddress, detailP)
                    }
                }
            }
        }
    }
    return PropagatedResult(value: outValue, stdDev: outStdDev, note: outNote, gradient: gradient)
}

/// Calls the C function `coaxial_cylinders_outer_to_inner_propagate_f32`.
public func coaxialCylindersOuterToInnerPropagate(_ value: [Float], _ stdDev: [Float], corr: [Float]? = nil) throws -> PropagatedResultF32 {
    try requireLength(stdDev.count, value.count, "stdDev", 1)
    if let corr { try requireLength(corr.count, value.count * value.count, "corr", 2) }
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: value.count)
    try checked { detailP in
        value.withUnsafeBufferPointer { valueP in
            stdDev.withUnsafeBufferPointer { stdDevP in
                gradient.withUnsafeMutableBufferPointer { gradientP in
                    withOptionalBuffer(corr) { corrP in
                        rm_viewfactor_coaxial_cylinders_outer_to_inner_propagate_f32(valueP.baseAddress, stdDevP.baseAddress, corrP, &outValue, &outStdDev, &outNote, gradientP.baseAddress, detailP)
                    }
                }
            }
        }
    }
    return PropagatedResultF32(value: outValue, stdDev: outStdDev, note: outNote, gradient: gradient)
}

/// Calls the C function `coaxial_cylinders_outer_to_inner_u`.
public func coaxialCylindersOuterToInner(_ rInner: Measured, _ rOuter: Measured, _ l: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    try checked { detailP in
        rm_viewfactor_coaxial_cylinders_outer_to_inner_u(rInner.c, rOuter.c, l.c, &out, detailP)
    }
    return MeasuredResult(out)
}

/// Calls the C function `coaxial_cylinders_outer_to_self`.
public func coaxialCylindersOuterToSelf(_ rInner: Double, _ rOuter: Double, _ l: Double) throws -> Double {
    var out: Double = 0
    try checked { detailP in
        rm_viewfactor_coaxial_cylinders_outer_to_self(rInner, rOuter, l, &out, detailP)
    }
    return out
}

/// Calls the C function `coaxial_cylinders_outer_to_self_f32`.
public func coaxialCylindersOuterToSelf(_ rInner: Float, _ rOuter: Float, _ l: Float) throws -> Float {
    var out: Float = 0
    try checked { detailP in
        rm_viewfactor_coaxial_cylinders_outer_to_self_f32(rInner, rOuter, l, &out, detailP)
    }
    return out
}

/// Calls the C function `coaxial_cylinders_outer_to_self_f32_u`.
public func coaxialCylindersOuterToSelf(_ rInner: MeasuredF32, _ rOuter: MeasuredF32, _ l: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    try checked { detailP in
        rm_viewfactor_coaxial_cylinders_outer_to_self_f32_u(rInner.c, rOuter.c, l.c, &out, detailP)
    }
    return MeasuredResultF32(out)
}

/// Calls the C function `coaxial_cylinders_outer_to_self_propagate`.
public func coaxialCylindersOuterToSelfPropagate(_ value: [Double], _ stdDev: [Double], corr: [Double]? = nil) throws -> PropagatedResult {
    try requireLength(stdDev.count, value.count, "stdDev", 1)
    if let corr { try requireLength(corr.count, value.count * value.count, "corr", 2) }
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: value.count)
    try checked { detailP in
        value.withUnsafeBufferPointer { valueP in
            stdDev.withUnsafeBufferPointer { stdDevP in
                gradient.withUnsafeMutableBufferPointer { gradientP in
                    withOptionalBuffer(corr) { corrP in
                        rm_viewfactor_coaxial_cylinders_outer_to_self_propagate(valueP.baseAddress, stdDevP.baseAddress, corrP, &outValue, &outStdDev, &outNote, gradientP.baseAddress, detailP)
                    }
                }
            }
        }
    }
    return PropagatedResult(value: outValue, stdDev: outStdDev, note: outNote, gradient: gradient)
}

/// Calls the C function `coaxial_cylinders_outer_to_self_propagate_f32`.
public func coaxialCylindersOuterToSelfPropagate(_ value: [Float], _ stdDev: [Float], corr: [Float]? = nil) throws -> PropagatedResultF32 {
    try requireLength(stdDev.count, value.count, "stdDev", 1)
    if let corr { try requireLength(corr.count, value.count * value.count, "corr", 2) }
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: value.count)
    try checked { detailP in
        value.withUnsafeBufferPointer { valueP in
            stdDev.withUnsafeBufferPointer { stdDevP in
                gradient.withUnsafeMutableBufferPointer { gradientP in
                    withOptionalBuffer(corr) { corrP in
                        rm_viewfactor_coaxial_cylinders_outer_to_self_propagate_f32(valueP.baseAddress, stdDevP.baseAddress, corrP, &outValue, &outStdDev, &outNote, gradientP.baseAddress, detailP)
                    }
                }
            }
        }
    }
    return PropagatedResultF32(value: outValue, stdDev: outStdDev, note: outNote, gradient: gradient)
}

/// Calls the C function `coaxial_cylinders_outer_to_self_u`.
public func coaxialCylindersOuterToSelf(_ rInner: Measured, _ rOuter: Measured, _ l: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    try checked { detailP in
        rm_viewfactor_coaxial_cylinders_outer_to_self_u(rInner.c, rOuter.c, l.c, &out, detailP)
    }
    return MeasuredResult(out)
}

/// Calls the C function `coaxial_disks`.
public func coaxialDisks(_ r1: Double, _ r2: Double, _ h: Double) throws -> Double {
    var out: Double = 0
    try checked { detailP in
        rm_viewfactor_coaxial_disks(r1, r2, h, &out, detailP)
    }
    return out
}

/// Calls the C function `coaxial_disks_f32`.
public func coaxialDisks(_ r1: Float, _ r2: Float, _ h: Float) throws -> Float {
    var out: Float = 0
    try checked { detailP in
        rm_viewfactor_coaxial_disks_f32(r1, r2, h, &out, detailP)
    }
    return out
}

/// Calls the C function `coaxial_disks_f32_u`.
public func coaxialDisks(_ r1: MeasuredF32, _ r2: MeasuredF32, _ h: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    try checked { detailP in
        rm_viewfactor_coaxial_disks_f32_u(r1.c, r2.c, h.c, &out, detailP)
    }
    return MeasuredResultF32(out)
}

/// Calls the C function `coaxial_disks_propagate`.
public func coaxialDisksPropagate(_ value: [Double], _ stdDev: [Double], corr: [Double]? = nil) throws -> PropagatedResult {
    try requireLength(stdDev.count, value.count, "stdDev", 1)
    if let corr { try requireLength(corr.count, value.count * value.count, "corr", 2) }
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: value.count)
    try checked { detailP in
        value.withUnsafeBufferPointer { valueP in
            stdDev.withUnsafeBufferPointer { stdDevP in
                gradient.withUnsafeMutableBufferPointer { gradientP in
                    withOptionalBuffer(corr) { corrP in
                        rm_viewfactor_coaxial_disks_propagate(valueP.baseAddress, stdDevP.baseAddress, corrP, &outValue, &outStdDev, &outNote, gradientP.baseAddress, detailP)
                    }
                }
            }
        }
    }
    return PropagatedResult(value: outValue, stdDev: outStdDev, note: outNote, gradient: gradient)
}

/// Calls the C function `coaxial_disks_propagate_f32`.
public func coaxialDisksPropagate(_ value: [Float], _ stdDev: [Float], corr: [Float]? = nil) throws -> PropagatedResultF32 {
    try requireLength(stdDev.count, value.count, "stdDev", 1)
    if let corr { try requireLength(corr.count, value.count * value.count, "corr", 2) }
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: value.count)
    try checked { detailP in
        value.withUnsafeBufferPointer { valueP in
            stdDev.withUnsafeBufferPointer { stdDevP in
                gradient.withUnsafeMutableBufferPointer { gradientP in
                    withOptionalBuffer(corr) { corrP in
                        rm_viewfactor_coaxial_disks_propagate_f32(valueP.baseAddress, stdDevP.baseAddress, corrP, &outValue, &outStdDev, &outNote, gradientP.baseAddress, detailP)
                    }
                }
            }
        }
    }
    return PropagatedResultF32(value: outValue, stdDev: outStdDev, note: outNote, gradient: gradient)
}

/// Calls the C function `coaxial_disks_u`.
public func coaxialDisks(_ r1: Measured, _ r2: Measured, _ h: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    try checked { detailP in
        rm_viewfactor_coaxial_disks_u(r1.c, r2.c, h.c, &out, detailP)
    }
    return MeasuredResult(out)
}

/// Calls the C function `concentric_cylinders`.
public func concentricCylinders(_ rInner: Double, _ rOuter: Double) throws -> Double {
    var out: Double = 0
    try checked { detailP in
        rm_viewfactor_concentric_cylinders(rInner, rOuter, &out, detailP)
    }
    return out
}

/// Calls the C function `concentric_cylinders_f32`.
public func concentricCylinders(_ rInner: Float, _ rOuter: Float) throws -> Float {
    var out: Float = 0
    try checked { detailP in
        rm_viewfactor_concentric_cylinders_f32(rInner, rOuter, &out, detailP)
    }
    return out
}

/// Calls the C function `concentric_cylinders_f32_u`.
public func concentricCylinders(_ rInner: MeasuredF32, _ rOuter: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    try checked { detailP in
        rm_viewfactor_concentric_cylinders_f32_u(rInner.c, rOuter.c, &out, detailP)
    }
    return MeasuredResultF32(out)
}

/// Calls the C function `concentric_cylinders_propagate`.
public func concentricCylindersPropagate(_ value: [Double], _ stdDev: [Double], corr: [Double]? = nil) throws -> PropagatedResult {
    try requireLength(stdDev.count, value.count, "stdDev", 1)
    if let corr { try requireLength(corr.count, value.count * value.count, "corr", 2) }
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: value.count)
    try checked { detailP in
        value.withUnsafeBufferPointer { valueP in
            stdDev.withUnsafeBufferPointer { stdDevP in
                gradient.withUnsafeMutableBufferPointer { gradientP in
                    withOptionalBuffer(corr) { corrP in
                        rm_viewfactor_concentric_cylinders_propagate(valueP.baseAddress, stdDevP.baseAddress, corrP, &outValue, &outStdDev, &outNote, gradientP.baseAddress, detailP)
                    }
                }
            }
        }
    }
    return PropagatedResult(value: outValue, stdDev: outStdDev, note: outNote, gradient: gradient)
}

/// Calls the C function `concentric_cylinders_propagate_f32`.
public func concentricCylindersPropagate(_ value: [Float], _ stdDev: [Float], corr: [Float]? = nil) throws -> PropagatedResultF32 {
    try requireLength(stdDev.count, value.count, "stdDev", 1)
    if let corr { try requireLength(corr.count, value.count * value.count, "corr", 2) }
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: value.count)
    try checked { detailP in
        value.withUnsafeBufferPointer { valueP in
            stdDev.withUnsafeBufferPointer { stdDevP in
                gradient.withUnsafeMutableBufferPointer { gradientP in
                    withOptionalBuffer(corr) { corrP in
                        rm_viewfactor_concentric_cylinders_propagate_f32(valueP.baseAddress, stdDevP.baseAddress, corrP, &outValue, &outStdDev, &outNote, gradientP.baseAddress, detailP)
                    }
                }
            }
        }
    }
    return PropagatedResultF32(value: outValue, stdDev: outStdDev, note: outNote, gradient: gradient)
}

/// Calls the C function `concentric_cylinders_u`.
public func concentricCylinders(_ rInner: Measured, _ rOuter: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    try checked { detailP in
        rm_viewfactor_concentric_cylinders_u(rInner.c, rOuter.c, &out, detailP)
    }
    return MeasuredResult(out)
}

/// Calls the C function `concentric_spheres`.
public func concentricSpheres(_ rInner: Double, _ rOuter: Double) throws -> Double {
    var out: Double = 0
    try checked { detailP in
        rm_viewfactor_concentric_spheres(rInner, rOuter, &out, detailP)
    }
    return out
}

/// Calls the C function `concentric_spheres_f32`.
public func concentricSpheres(_ rInner: Float, _ rOuter: Float) throws -> Float {
    var out: Float = 0
    try checked { detailP in
        rm_viewfactor_concentric_spheres_f32(rInner, rOuter, &out, detailP)
    }
    return out
}

/// Calls the C function `concentric_spheres_f32_u`.
public func concentricSpheres(_ rInner: MeasuredF32, _ rOuter: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    try checked { detailP in
        rm_viewfactor_concentric_spheres_f32_u(rInner.c, rOuter.c, &out, detailP)
    }
    return MeasuredResultF32(out)
}

/// Calls the C function `concentric_spheres_propagate`.
public func concentricSpheresPropagate(_ value: [Double], _ stdDev: [Double], corr: [Double]? = nil) throws -> PropagatedResult {
    try requireLength(stdDev.count, value.count, "stdDev", 1)
    if let corr { try requireLength(corr.count, value.count * value.count, "corr", 2) }
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: value.count)
    try checked { detailP in
        value.withUnsafeBufferPointer { valueP in
            stdDev.withUnsafeBufferPointer { stdDevP in
                gradient.withUnsafeMutableBufferPointer { gradientP in
                    withOptionalBuffer(corr) { corrP in
                        rm_viewfactor_concentric_spheres_propagate(valueP.baseAddress, stdDevP.baseAddress, corrP, &outValue, &outStdDev, &outNote, gradientP.baseAddress, detailP)
                    }
                }
            }
        }
    }
    return PropagatedResult(value: outValue, stdDev: outStdDev, note: outNote, gradient: gradient)
}

/// Calls the C function `concentric_spheres_propagate_f32`.
public func concentricSpheresPropagate(_ value: [Float], _ stdDev: [Float], corr: [Float]? = nil) throws -> PropagatedResultF32 {
    try requireLength(stdDev.count, value.count, "stdDev", 1)
    if let corr { try requireLength(corr.count, value.count * value.count, "corr", 2) }
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: value.count)
    try checked { detailP in
        value.withUnsafeBufferPointer { valueP in
            stdDev.withUnsafeBufferPointer { stdDevP in
                gradient.withUnsafeMutableBufferPointer { gradientP in
                    withOptionalBuffer(corr) { corrP in
                        rm_viewfactor_concentric_spheres_propagate_f32(valueP.baseAddress, stdDevP.baseAddress, corrP, &outValue, &outStdDev, &outNote, gradientP.baseAddress, detailP)
                    }
                }
            }
        }
    }
    return PropagatedResultF32(value: outValue, stdDev: outStdDev, note: outNote, gradient: gradient)
}

/// Calls the C function `concentric_spheres_u`.
public func concentricSpheres(_ rInner: Measured, _ rOuter: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    try checked { detailP in
        rm_viewfactor_concentric_spheres_u(rInner.c, rOuter.c, &out, detailP)
    }
    return MeasuredResult(out)
}

/// Calls the C function `cone_lateral_to_base`.
public func coneLateralToBase(_ halfAngle: Double) throws -> Double {
    var out: Double = 0
    try checked { detailP in
        rm_viewfactor_cone_lateral_to_base(halfAngle, &out, detailP)
    }
    return out
}

/// Calls the C function `cone_lateral_to_base_f32`.
public func coneLateralToBase(_ halfAngle: Float) throws -> Float {
    var out: Float = 0
    try checked { detailP in
        rm_viewfactor_cone_lateral_to_base_f32(halfAngle, &out, detailP)
    }
    return out
}

/// Calls the C function `cone_lateral_to_base_f32_u`.
public func coneLateralToBase(_ halfAngle: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    try checked { detailP in
        rm_viewfactor_cone_lateral_to_base_f32_u(halfAngle.c, &out, detailP)
    }
    return MeasuredResultF32(out)
}

/// Calls the C function `cone_lateral_to_base_propagate`.
public func coneLateralToBasePropagate(_ value: [Double], _ stdDev: [Double], corr: [Double]? = nil) throws -> PropagatedResult {
    try requireLength(stdDev.count, value.count, "stdDev", 1)
    if let corr { try requireLength(corr.count, value.count * value.count, "corr", 2) }
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: value.count)
    try checked { detailP in
        value.withUnsafeBufferPointer { valueP in
            stdDev.withUnsafeBufferPointer { stdDevP in
                gradient.withUnsafeMutableBufferPointer { gradientP in
                    withOptionalBuffer(corr) { corrP in
                        rm_viewfactor_cone_lateral_to_base_propagate(valueP.baseAddress, stdDevP.baseAddress, corrP, &outValue, &outStdDev, &outNote, gradientP.baseAddress, detailP)
                    }
                }
            }
        }
    }
    return PropagatedResult(value: outValue, stdDev: outStdDev, note: outNote, gradient: gradient)
}

/// Calls the C function `cone_lateral_to_base_propagate_f32`.
public func coneLateralToBasePropagate(_ value: [Float], _ stdDev: [Float], corr: [Float]? = nil) throws -> PropagatedResultF32 {
    try requireLength(stdDev.count, value.count, "stdDev", 1)
    if let corr { try requireLength(corr.count, value.count * value.count, "corr", 2) }
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: value.count)
    try checked { detailP in
        value.withUnsafeBufferPointer { valueP in
            stdDev.withUnsafeBufferPointer { stdDevP in
                gradient.withUnsafeMutableBufferPointer { gradientP in
                    withOptionalBuffer(corr) { corrP in
                        rm_viewfactor_cone_lateral_to_base_propagate_f32(valueP.baseAddress, stdDevP.baseAddress, corrP, &outValue, &outStdDev, &outNote, gradientP.baseAddress, detailP)
                    }
                }
            }
        }
    }
    return PropagatedResultF32(value: outValue, stdDev: outStdDev, note: outNote, gradient: gradient)
}

/// Calls the C function `cone_lateral_to_base_u`.
public func coneLateralToBase(_ halfAngle: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    try checked { detailP in
        rm_viewfactor_cone_lateral_to_base_u(halfAngle.c, &out, detailP)
    }
    return MeasuredResult(out)
}

/// Calls the C function `cone_lateral_to_lateral`.
public func coneLateralToLateral(_ halfAngle: Double) throws -> Double {
    var out: Double = 0
    try checked { detailP in
        rm_viewfactor_cone_lateral_to_lateral(halfAngle, &out, detailP)
    }
    return out
}

/// Calls the C function `cone_lateral_to_lateral_f32`.
public func coneLateralToLateral(_ halfAngle: Float) throws -> Float {
    var out: Float = 0
    try checked { detailP in
        rm_viewfactor_cone_lateral_to_lateral_f32(halfAngle, &out, detailP)
    }
    return out
}

/// Calls the C function `cone_lateral_to_lateral_f32_u`.
public func coneLateralToLateral(_ halfAngle: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    try checked { detailP in
        rm_viewfactor_cone_lateral_to_lateral_f32_u(halfAngle.c, &out, detailP)
    }
    return MeasuredResultF32(out)
}

/// Calls the C function `cone_lateral_to_lateral_propagate`.
public func coneLateralToLateralPropagate(_ value: [Double], _ stdDev: [Double], corr: [Double]? = nil) throws -> PropagatedResult {
    try requireLength(stdDev.count, value.count, "stdDev", 1)
    if let corr { try requireLength(corr.count, value.count * value.count, "corr", 2) }
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: value.count)
    try checked { detailP in
        value.withUnsafeBufferPointer { valueP in
            stdDev.withUnsafeBufferPointer { stdDevP in
                gradient.withUnsafeMutableBufferPointer { gradientP in
                    withOptionalBuffer(corr) { corrP in
                        rm_viewfactor_cone_lateral_to_lateral_propagate(valueP.baseAddress, stdDevP.baseAddress, corrP, &outValue, &outStdDev, &outNote, gradientP.baseAddress, detailP)
                    }
                }
            }
        }
    }
    return PropagatedResult(value: outValue, stdDev: outStdDev, note: outNote, gradient: gradient)
}

/// Calls the C function `cone_lateral_to_lateral_propagate_f32`.
public func coneLateralToLateralPropagate(_ value: [Float], _ stdDev: [Float], corr: [Float]? = nil) throws -> PropagatedResultF32 {
    try requireLength(stdDev.count, value.count, "stdDev", 1)
    if let corr { try requireLength(corr.count, value.count * value.count, "corr", 2) }
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: value.count)
    try checked { detailP in
        value.withUnsafeBufferPointer { valueP in
            stdDev.withUnsafeBufferPointer { stdDevP in
                gradient.withUnsafeMutableBufferPointer { gradientP in
                    withOptionalBuffer(corr) { corrP in
                        rm_viewfactor_cone_lateral_to_lateral_propagate_f32(valueP.baseAddress, stdDevP.baseAddress, corrP, &outValue, &outStdDev, &outNote, gradientP.baseAddress, detailP)
                    }
                }
            }
        }
    }
    return PropagatedResultF32(value: outValue, stdDev: outStdDev, note: outNote, gradient: gradient)
}

/// Calls the C function `cone_lateral_to_lateral_u`.
public func coneLateralToLateral(_ halfAngle: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    try checked { detailP in
        rm_viewfactor_cone_lateral_to_lateral_u(halfAngle.c, &out, detailP)
    }
    return MeasuredResult(out)
}

/// Calls the C function `crossed_strings`.
public func crossedStrings(_ crossed: Double, _ uncrossed: Double, _ w1: Double) throws -> Double {
    var out: Double = 0
    try checked { detailP in
        rm_viewfactor_crossed_strings(crossed, uncrossed, w1, &out, detailP)
    }
    return out
}

/// Calls the C function `crossed_strings_f32`.
public func crossedStrings(_ crossed: Float, _ uncrossed: Float, _ w1: Float) throws -> Float {
    var out: Float = 0
    try checked { detailP in
        rm_viewfactor_crossed_strings_f32(crossed, uncrossed, w1, &out, detailP)
    }
    return out
}

/// Calls the C function `crossed_strings_f32_u`.
public func crossedStrings(_ crossed: MeasuredF32, _ uncrossed: MeasuredF32, _ w1: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    try checked { detailP in
        rm_viewfactor_crossed_strings_f32_u(crossed.c, uncrossed.c, w1.c, &out, detailP)
    }
    return MeasuredResultF32(out)
}

/// Calls the C function `crossed_strings_propagate`.
public func crossedStringsPropagate(_ value: [Double], _ stdDev: [Double], corr: [Double]? = nil) throws -> PropagatedResult {
    try requireLength(stdDev.count, value.count, "stdDev", 1)
    if let corr { try requireLength(corr.count, value.count * value.count, "corr", 2) }
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: value.count)
    try checked { detailP in
        value.withUnsafeBufferPointer { valueP in
            stdDev.withUnsafeBufferPointer { stdDevP in
                gradient.withUnsafeMutableBufferPointer { gradientP in
                    withOptionalBuffer(corr) { corrP in
                        rm_viewfactor_crossed_strings_propagate(valueP.baseAddress, stdDevP.baseAddress, corrP, &outValue, &outStdDev, &outNote, gradientP.baseAddress, detailP)
                    }
                }
            }
        }
    }
    return PropagatedResult(value: outValue, stdDev: outStdDev, note: outNote, gradient: gradient)
}

/// Calls the C function `crossed_strings_propagate_f32`.
public func crossedStringsPropagate(_ value: [Float], _ stdDev: [Float], corr: [Float]? = nil) throws -> PropagatedResultF32 {
    try requireLength(stdDev.count, value.count, "stdDev", 1)
    if let corr { try requireLength(corr.count, value.count * value.count, "corr", 2) }
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: value.count)
    try checked { detailP in
        value.withUnsafeBufferPointer { valueP in
            stdDev.withUnsafeBufferPointer { stdDevP in
                gradient.withUnsafeMutableBufferPointer { gradientP in
                    withOptionalBuffer(corr) { corrP in
                        rm_viewfactor_crossed_strings_propagate_f32(valueP.baseAddress, stdDevP.baseAddress, corrP, &outValue, &outStdDev, &outNote, gradientP.baseAddress, detailP)
                    }
                }
            }
        }
    }
    return PropagatedResultF32(value: outValue, stdDev: outStdDev, note: outNote, gradient: gradient)
}

/// Calls the C function `crossed_strings_u`.
public func crossedStrings(_ crossed: Measured, _ uncrossed: Measured, _ w1: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    try checked { detailP in
        rm_viewfactor_crossed_strings_u(crossed.c, uncrossed.c, w1.c, &out, detailP)
    }
    return MeasuredResult(out)
}

/// Calls the C function `cylinder_end_to_end`.
public func cylinderEndToEnd(_ r: Double, _ h: Double) throws -> Double {
    var out: Double = 0
    try checked { detailP in
        rm_viewfactor_cylinder_end_to_end(r, h, &out, detailP)
    }
    return out
}

/// Calls the C function `cylinder_end_to_end_f32`.
public func cylinderEndToEnd(_ r: Float, _ h: Float) throws -> Float {
    var out: Float = 0
    try checked { detailP in
        rm_viewfactor_cylinder_end_to_end_f32(r, h, &out, detailP)
    }
    return out
}

/// Calls the C function `cylinder_end_to_end_f32_u`.
public func cylinderEndToEnd(_ r: MeasuredF32, _ h: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    try checked { detailP in
        rm_viewfactor_cylinder_end_to_end_f32_u(r.c, h.c, &out, detailP)
    }
    return MeasuredResultF32(out)
}

/// Calls the C function `cylinder_end_to_end_propagate`.
public func cylinderEndToEndPropagate(_ value: [Double], _ stdDev: [Double], corr: [Double]? = nil) throws -> PropagatedResult {
    try requireLength(stdDev.count, value.count, "stdDev", 1)
    if let corr { try requireLength(corr.count, value.count * value.count, "corr", 2) }
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: value.count)
    try checked { detailP in
        value.withUnsafeBufferPointer { valueP in
            stdDev.withUnsafeBufferPointer { stdDevP in
                gradient.withUnsafeMutableBufferPointer { gradientP in
                    withOptionalBuffer(corr) { corrP in
                        rm_viewfactor_cylinder_end_to_end_propagate(valueP.baseAddress, stdDevP.baseAddress, corrP, &outValue, &outStdDev, &outNote, gradientP.baseAddress, detailP)
                    }
                }
            }
        }
    }
    return PropagatedResult(value: outValue, stdDev: outStdDev, note: outNote, gradient: gradient)
}

/// Calls the C function `cylinder_end_to_end_propagate_f32`.
public func cylinderEndToEndPropagate(_ value: [Float], _ stdDev: [Float], corr: [Float]? = nil) throws -> PropagatedResultF32 {
    try requireLength(stdDev.count, value.count, "stdDev", 1)
    if let corr { try requireLength(corr.count, value.count * value.count, "corr", 2) }
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: value.count)
    try checked { detailP in
        value.withUnsafeBufferPointer { valueP in
            stdDev.withUnsafeBufferPointer { stdDevP in
                gradient.withUnsafeMutableBufferPointer { gradientP in
                    withOptionalBuffer(corr) { corrP in
                        rm_viewfactor_cylinder_end_to_end_propagate_f32(valueP.baseAddress, stdDevP.baseAddress, corrP, &outValue, &outStdDev, &outNote, gradientP.baseAddress, detailP)
                    }
                }
            }
        }
    }
    return PropagatedResultF32(value: outValue, stdDev: outStdDev, note: outNote, gradient: gradient)
}

/// Calls the C function `cylinder_end_to_end_u`.
public func cylinderEndToEnd(_ r: Measured, _ h: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    try checked { detailP in
        rm_viewfactor_cylinder_end_to_end_u(r.c, h.c, &out, detailP)
    }
    return MeasuredResult(out)
}

/// Calls the C function `cylinder_end_to_side`.
public func cylinderEndToSide(_ r: Double, _ h: Double) throws -> Double {
    var out: Double = 0
    try checked { detailP in
        rm_viewfactor_cylinder_end_to_side(r, h, &out, detailP)
    }
    return out
}

/// Calls the C function `cylinder_end_to_side_f32`.
public func cylinderEndToSide(_ r: Float, _ h: Float) throws -> Float {
    var out: Float = 0
    try checked { detailP in
        rm_viewfactor_cylinder_end_to_side_f32(r, h, &out, detailP)
    }
    return out
}

/// Calls the C function `cylinder_end_to_side_f32_u`.
public func cylinderEndToSide(_ r: MeasuredF32, _ h: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    try checked { detailP in
        rm_viewfactor_cylinder_end_to_side_f32_u(r.c, h.c, &out, detailP)
    }
    return MeasuredResultF32(out)
}

/// Calls the C function `cylinder_end_to_side_propagate`.
public func cylinderEndToSidePropagate(_ value: [Double], _ stdDev: [Double], corr: [Double]? = nil) throws -> PropagatedResult {
    try requireLength(stdDev.count, value.count, "stdDev", 1)
    if let corr { try requireLength(corr.count, value.count * value.count, "corr", 2) }
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: value.count)
    try checked { detailP in
        value.withUnsafeBufferPointer { valueP in
            stdDev.withUnsafeBufferPointer { stdDevP in
                gradient.withUnsafeMutableBufferPointer { gradientP in
                    withOptionalBuffer(corr) { corrP in
                        rm_viewfactor_cylinder_end_to_side_propagate(valueP.baseAddress, stdDevP.baseAddress, corrP, &outValue, &outStdDev, &outNote, gradientP.baseAddress, detailP)
                    }
                }
            }
        }
    }
    return PropagatedResult(value: outValue, stdDev: outStdDev, note: outNote, gradient: gradient)
}

/// Calls the C function `cylinder_end_to_side_propagate_f32`.
public func cylinderEndToSidePropagate(_ value: [Float], _ stdDev: [Float], corr: [Float]? = nil) throws -> PropagatedResultF32 {
    try requireLength(stdDev.count, value.count, "stdDev", 1)
    if let corr { try requireLength(corr.count, value.count * value.count, "corr", 2) }
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: value.count)
    try checked { detailP in
        value.withUnsafeBufferPointer { valueP in
            stdDev.withUnsafeBufferPointer { stdDevP in
                gradient.withUnsafeMutableBufferPointer { gradientP in
                    withOptionalBuffer(corr) { corrP in
                        rm_viewfactor_cylinder_end_to_side_propagate_f32(valueP.baseAddress, stdDevP.baseAddress, corrP, &outValue, &outStdDev, &outNote, gradientP.baseAddress, detailP)
                    }
                }
            }
        }
    }
    return PropagatedResultF32(value: outValue, stdDev: outStdDev, note: outNote, gradient: gradient)
}

/// Calls the C function `cylinder_end_to_side_u`.
public func cylinderEndToSide(_ r: Measured, _ h: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    try checked { detailP in
        rm_viewfactor_cylinder_end_to_side_u(r.c, h.c, &out, detailP)
    }
    return MeasuredResult(out)
}

/// Calls the C function `cylinder_side_to_end`.
public func cylinderSideToEnd(_ r: Double, _ h: Double) throws -> Double {
    var out: Double = 0
    try checked { detailP in
        rm_viewfactor_cylinder_side_to_end(r, h, &out, detailP)
    }
    return out
}

/// Calls the C function `cylinder_side_to_end_f32`.
public func cylinderSideToEnd(_ r: Float, _ h: Float) throws -> Float {
    var out: Float = 0
    try checked { detailP in
        rm_viewfactor_cylinder_side_to_end_f32(r, h, &out, detailP)
    }
    return out
}

/// Calls the C function `cylinder_side_to_end_f32_u`.
public func cylinderSideToEnd(_ r: MeasuredF32, _ h: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    try checked { detailP in
        rm_viewfactor_cylinder_side_to_end_f32_u(r.c, h.c, &out, detailP)
    }
    return MeasuredResultF32(out)
}

/// Calls the C function `cylinder_side_to_end_propagate`.
public func cylinderSideToEndPropagate(_ value: [Double], _ stdDev: [Double], corr: [Double]? = nil) throws -> PropagatedResult {
    try requireLength(stdDev.count, value.count, "stdDev", 1)
    if let corr { try requireLength(corr.count, value.count * value.count, "corr", 2) }
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: value.count)
    try checked { detailP in
        value.withUnsafeBufferPointer { valueP in
            stdDev.withUnsafeBufferPointer { stdDevP in
                gradient.withUnsafeMutableBufferPointer { gradientP in
                    withOptionalBuffer(corr) { corrP in
                        rm_viewfactor_cylinder_side_to_end_propagate(valueP.baseAddress, stdDevP.baseAddress, corrP, &outValue, &outStdDev, &outNote, gradientP.baseAddress, detailP)
                    }
                }
            }
        }
    }
    return PropagatedResult(value: outValue, stdDev: outStdDev, note: outNote, gradient: gradient)
}

/// Calls the C function `cylinder_side_to_end_propagate_f32`.
public func cylinderSideToEndPropagate(_ value: [Float], _ stdDev: [Float], corr: [Float]? = nil) throws -> PropagatedResultF32 {
    try requireLength(stdDev.count, value.count, "stdDev", 1)
    if let corr { try requireLength(corr.count, value.count * value.count, "corr", 2) }
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: value.count)
    try checked { detailP in
        value.withUnsafeBufferPointer { valueP in
            stdDev.withUnsafeBufferPointer { stdDevP in
                gradient.withUnsafeMutableBufferPointer { gradientP in
                    withOptionalBuffer(corr) { corrP in
                        rm_viewfactor_cylinder_side_to_end_propagate_f32(valueP.baseAddress, stdDevP.baseAddress, corrP, &outValue, &outStdDev, &outNote, gradientP.baseAddress, detailP)
                    }
                }
            }
        }
    }
    return PropagatedResultF32(value: outValue, stdDev: outStdDev, note: outNote, gradient: gradient)
}

/// Calls the C function `cylinder_side_to_end_u`.
public func cylinderSideToEnd(_ r: Measured, _ h: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    try checked { detailP in
        rm_viewfactor_cylinder_side_to_end_u(r.c, h.c, &out, detailP)
    }
    return MeasuredResult(out)
}

/// Calls the C function `cylinder_side_to_self`.
public func cylinderSideToSelf(_ r: Double, _ h: Double) throws -> Double {
    var out: Double = 0
    try checked { detailP in
        rm_viewfactor_cylinder_side_to_self(r, h, &out, detailP)
    }
    return out
}

/// Calls the C function `cylinder_side_to_self_f32`.
public func cylinderSideToSelf(_ r: Float, _ h: Float) throws -> Float {
    var out: Float = 0
    try checked { detailP in
        rm_viewfactor_cylinder_side_to_self_f32(r, h, &out, detailP)
    }
    return out
}

/// Calls the C function `cylinder_side_to_self_f32_u`.
public func cylinderSideToSelf(_ r: MeasuredF32, _ h: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    try checked { detailP in
        rm_viewfactor_cylinder_side_to_self_f32_u(r.c, h.c, &out, detailP)
    }
    return MeasuredResultF32(out)
}

/// Calls the C function `cylinder_side_to_self_propagate`.
public func cylinderSideToSelfPropagate(_ value: [Double], _ stdDev: [Double], corr: [Double]? = nil) throws -> PropagatedResult {
    try requireLength(stdDev.count, value.count, "stdDev", 1)
    if let corr { try requireLength(corr.count, value.count * value.count, "corr", 2) }
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: value.count)
    try checked { detailP in
        value.withUnsafeBufferPointer { valueP in
            stdDev.withUnsafeBufferPointer { stdDevP in
                gradient.withUnsafeMutableBufferPointer { gradientP in
                    withOptionalBuffer(corr) { corrP in
                        rm_viewfactor_cylinder_side_to_self_propagate(valueP.baseAddress, stdDevP.baseAddress, corrP, &outValue, &outStdDev, &outNote, gradientP.baseAddress, detailP)
                    }
                }
            }
        }
    }
    return PropagatedResult(value: outValue, stdDev: outStdDev, note: outNote, gradient: gradient)
}

/// Calls the C function `cylinder_side_to_self_propagate_f32`.
public func cylinderSideToSelfPropagate(_ value: [Float], _ stdDev: [Float], corr: [Float]? = nil) throws -> PropagatedResultF32 {
    try requireLength(stdDev.count, value.count, "stdDev", 1)
    if let corr { try requireLength(corr.count, value.count * value.count, "corr", 2) }
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: value.count)
    try checked { detailP in
        value.withUnsafeBufferPointer { valueP in
            stdDev.withUnsafeBufferPointer { stdDevP in
                gradient.withUnsafeMutableBufferPointer { gradientP in
                    withOptionalBuffer(corr) { corrP in
                        rm_viewfactor_cylinder_side_to_self_propagate_f32(valueP.baseAddress, stdDevP.baseAddress, corrP, &outValue, &outStdDev, &outNote, gradientP.baseAddress, detailP)
                    }
                }
            }
        }
    }
    return PropagatedResultF32(value: outValue, stdDev: outStdDev, note: outNote, gradient: gradient)
}

/// Calls the C function `cylinder_side_to_self_u`.
public func cylinderSideToSelf(_ r: Measured, _ h: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    try checked { detailP in
        rm_viewfactor_cylinder_side_to_self_u(r.c, h.c, &out, detailP)
    }
    return MeasuredResult(out)
}

/// Calls the C function `disk_to_coaxial_annulus`.
public func diskToCoaxialAnnulus(_ r1: Double, _ rInner: Double, _ rOuter: Double, _ h: Double) throws -> Double {
    var out: Double = 0
    try checked { detailP in
        rm_viewfactor_disk_to_coaxial_annulus(r1, rInner, rOuter, h, &out, detailP)
    }
    return out
}

/// Calls the C function `disk_to_coaxial_annulus_f32`.
public func diskToCoaxialAnnulus(_ r1: Float, _ rInner: Float, _ rOuter: Float, _ h: Float) throws -> Float {
    var out: Float = 0
    try checked { detailP in
        rm_viewfactor_disk_to_coaxial_annulus_f32(r1, rInner, rOuter, h, &out, detailP)
    }
    return out
}

/// Calls the C function `disk_to_coaxial_annulus_f32_u`.
public func diskToCoaxialAnnulus(_ r1: MeasuredF32, _ rInner: MeasuredF32, _ rOuter: MeasuredF32, _ h: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    try checked { detailP in
        rm_viewfactor_disk_to_coaxial_annulus_f32_u(r1.c, rInner.c, rOuter.c, h.c, &out, detailP)
    }
    return MeasuredResultF32(out)
}

/// Calls the C function `disk_to_coaxial_annulus_propagate`.
public func diskToCoaxialAnnulusPropagate(_ value: [Double], _ stdDev: [Double], corr: [Double]? = nil) throws -> PropagatedResult {
    try requireLength(stdDev.count, value.count, "stdDev", 1)
    if let corr { try requireLength(corr.count, value.count * value.count, "corr", 2) }
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: value.count)
    try checked { detailP in
        value.withUnsafeBufferPointer { valueP in
            stdDev.withUnsafeBufferPointer { stdDevP in
                gradient.withUnsafeMutableBufferPointer { gradientP in
                    withOptionalBuffer(corr) { corrP in
                        rm_viewfactor_disk_to_coaxial_annulus_propagate(valueP.baseAddress, stdDevP.baseAddress, corrP, &outValue, &outStdDev, &outNote, gradientP.baseAddress, detailP)
                    }
                }
            }
        }
    }
    return PropagatedResult(value: outValue, stdDev: outStdDev, note: outNote, gradient: gradient)
}

/// Calls the C function `disk_to_coaxial_annulus_propagate_f32`.
public func diskToCoaxialAnnulusPropagate(_ value: [Float], _ stdDev: [Float], corr: [Float]? = nil) throws -> PropagatedResultF32 {
    try requireLength(stdDev.count, value.count, "stdDev", 1)
    if let corr { try requireLength(corr.count, value.count * value.count, "corr", 2) }
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: value.count)
    try checked { detailP in
        value.withUnsafeBufferPointer { valueP in
            stdDev.withUnsafeBufferPointer { stdDevP in
                gradient.withUnsafeMutableBufferPointer { gradientP in
                    withOptionalBuffer(corr) { corrP in
                        rm_viewfactor_disk_to_coaxial_annulus_propagate_f32(valueP.baseAddress, stdDevP.baseAddress, corrP, &outValue, &outStdDev, &outNote, gradientP.baseAddress, detailP)
                    }
                }
            }
        }
    }
    return PropagatedResultF32(value: outValue, stdDev: outStdDev, note: outNote, gradient: gradient)
}

/// Calls the C function `disk_to_coaxial_annulus_u`.
public func diskToCoaxialAnnulus(_ r1: Measured, _ rInner: Measured, _ rOuter: Measured, _ h: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    try checked { detailP in
        rm_viewfactor_disk_to_coaxial_annulus_u(r1.c, rInner.c, rOuter.c, h.c, &out, detailP)
    }
    return MeasuredResult(out)
}

/// Calls the C function `element_to_coaxial_disk`.
public func elementToCoaxialDisk(_ r: Double, _ h: Double) throws -> Double {
    var out: Double = 0
    try checked { detailP in
        rm_viewfactor_element_to_coaxial_disk(r, h, &out, detailP)
    }
    return out
}

/// Calls the C function `element_to_coaxial_disk_f32`.
public func elementToCoaxialDisk(_ r: Float, _ h: Float) throws -> Float {
    var out: Float = 0
    try checked { detailP in
        rm_viewfactor_element_to_coaxial_disk_f32(r, h, &out, detailP)
    }
    return out
}

/// Calls the C function `element_to_coaxial_disk_f32_u`.
public func elementToCoaxialDisk(_ r: MeasuredF32, _ h: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    try checked { detailP in
        rm_viewfactor_element_to_coaxial_disk_f32_u(r.c, h.c, &out, detailP)
    }
    return MeasuredResultF32(out)
}

/// Calls the C function `element_to_coaxial_disk_propagate`.
public func elementToCoaxialDiskPropagate(_ value: [Double], _ stdDev: [Double], corr: [Double]? = nil) throws -> PropagatedResult {
    try requireLength(stdDev.count, value.count, "stdDev", 1)
    if let corr { try requireLength(corr.count, value.count * value.count, "corr", 2) }
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: value.count)
    try checked { detailP in
        value.withUnsafeBufferPointer { valueP in
            stdDev.withUnsafeBufferPointer { stdDevP in
                gradient.withUnsafeMutableBufferPointer { gradientP in
                    withOptionalBuffer(corr) { corrP in
                        rm_viewfactor_element_to_coaxial_disk_propagate(valueP.baseAddress, stdDevP.baseAddress, corrP, &outValue, &outStdDev, &outNote, gradientP.baseAddress, detailP)
                    }
                }
            }
        }
    }
    return PropagatedResult(value: outValue, stdDev: outStdDev, note: outNote, gradient: gradient)
}

/// Calls the C function `element_to_coaxial_disk_propagate_f32`.
public func elementToCoaxialDiskPropagate(_ value: [Float], _ stdDev: [Float], corr: [Float]? = nil) throws -> PropagatedResultF32 {
    try requireLength(stdDev.count, value.count, "stdDev", 1)
    if let corr { try requireLength(corr.count, value.count * value.count, "corr", 2) }
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: value.count)
    try checked { detailP in
        value.withUnsafeBufferPointer { valueP in
            stdDev.withUnsafeBufferPointer { stdDevP in
                gradient.withUnsafeMutableBufferPointer { gradientP in
                    withOptionalBuffer(corr) { corrP in
                        rm_viewfactor_element_to_coaxial_disk_propagate_f32(valueP.baseAddress, stdDevP.baseAddress, corrP, &outValue, &outStdDev, &outNote, gradientP.baseAddress, detailP)
                    }
                }
            }
        }
    }
    return PropagatedResultF32(value: outValue, stdDev: outStdDev, note: outNote, gradient: gradient)
}

/// Calls the C function `element_to_coaxial_disk_u`.
public func elementToCoaxialDisk(_ r: Measured, _ h: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    try checked { detailP in
        rm_viewfactor_element_to_coaxial_disk_u(r.c, h.c, &out, detailP)
    }
    return MeasuredResult(out)
}

/// Calls the C function `element_to_parallel_annulus_offset`.
public func elementToParallelAnnulusOffset(_ rInner: Double, _ rOuter: Double, _ h: Double, _ e: Double) throws -> Double {
    var out: Double = 0
    try checked { detailP in
        rm_viewfactor_element_to_parallel_annulus_offset(rInner, rOuter, h, e, &out, detailP)
    }
    return out
}

/// Calls the C function `element_to_parallel_annulus_offset_f32`.
public func elementToParallelAnnulusOffset(_ rInner: Float, _ rOuter: Float, _ h: Float, _ e: Float) throws -> Float {
    var out: Float = 0
    try checked { detailP in
        rm_viewfactor_element_to_parallel_annulus_offset_f32(rInner, rOuter, h, e, &out, detailP)
    }
    return out
}

/// Calls the C function `element_to_parallel_annulus_offset_f32_u`.
public func elementToParallelAnnulusOffset(_ rInner: MeasuredF32, _ rOuter: MeasuredF32, _ h: MeasuredF32, _ e: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    try checked { detailP in
        rm_viewfactor_element_to_parallel_annulus_offset_f32_u(rInner.c, rOuter.c, h.c, e.c, &out, detailP)
    }
    return MeasuredResultF32(out)
}

/// Calls the C function `element_to_parallel_annulus_offset_propagate`.
public func elementToParallelAnnulusOffsetPropagate(_ value: [Double], _ stdDev: [Double], corr: [Double]? = nil) throws -> PropagatedResult {
    try requireLength(stdDev.count, value.count, "stdDev", 1)
    if let corr { try requireLength(corr.count, value.count * value.count, "corr", 2) }
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: value.count)
    try checked { detailP in
        value.withUnsafeBufferPointer { valueP in
            stdDev.withUnsafeBufferPointer { stdDevP in
                gradient.withUnsafeMutableBufferPointer { gradientP in
                    withOptionalBuffer(corr) { corrP in
                        rm_viewfactor_element_to_parallel_annulus_offset_propagate(valueP.baseAddress, stdDevP.baseAddress, corrP, &outValue, &outStdDev, &outNote, gradientP.baseAddress, detailP)
                    }
                }
            }
        }
    }
    return PropagatedResult(value: outValue, stdDev: outStdDev, note: outNote, gradient: gradient)
}

/// Calls the C function `element_to_parallel_annulus_offset_propagate_f32`.
public func elementToParallelAnnulusOffsetPropagate(_ value: [Float], _ stdDev: [Float], corr: [Float]? = nil) throws -> PropagatedResultF32 {
    try requireLength(stdDev.count, value.count, "stdDev", 1)
    if let corr { try requireLength(corr.count, value.count * value.count, "corr", 2) }
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: value.count)
    try checked { detailP in
        value.withUnsafeBufferPointer { valueP in
            stdDev.withUnsafeBufferPointer { stdDevP in
                gradient.withUnsafeMutableBufferPointer { gradientP in
                    withOptionalBuffer(corr) { corrP in
                        rm_viewfactor_element_to_parallel_annulus_offset_propagate_f32(valueP.baseAddress, stdDevP.baseAddress, corrP, &outValue, &outStdDev, &outNote, gradientP.baseAddress, detailP)
                    }
                }
            }
        }
    }
    return PropagatedResultF32(value: outValue, stdDev: outStdDev, note: outNote, gradient: gradient)
}

/// Calls the C function `element_to_parallel_annulus_offset_u`.
public func elementToParallelAnnulusOffset(_ rInner: Measured, _ rOuter: Measured, _ h: Measured, _ e: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    try checked { detailP in
        rm_viewfactor_element_to_parallel_annulus_offset_u(rInner.c, rOuter.c, h.c, e.c, &out, detailP)
    }
    return MeasuredResult(out)
}

/// Calls the C function `element_to_parallel_disk_offset`.
public func elementToParallelDiskOffset(_ r: Double, _ h: Double, _ e: Double) throws -> Double {
    var out: Double = 0
    try checked { detailP in
        rm_viewfactor_element_to_parallel_disk_offset(r, h, e, &out, detailP)
    }
    return out
}

/// Calls the C function `element_to_parallel_disk_offset_f32`.
public func elementToParallelDiskOffset(_ r: Float, _ h: Float, _ e: Float) throws -> Float {
    var out: Float = 0
    try checked { detailP in
        rm_viewfactor_element_to_parallel_disk_offset_f32(r, h, e, &out, detailP)
    }
    return out
}

/// Calls the C function `element_to_parallel_disk_offset_f32_u`.
public func elementToParallelDiskOffset(_ r: MeasuredF32, _ h: MeasuredF32, _ e: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    try checked { detailP in
        rm_viewfactor_element_to_parallel_disk_offset_f32_u(r.c, h.c, e.c, &out, detailP)
    }
    return MeasuredResultF32(out)
}

/// Calls the C function `element_to_parallel_disk_offset_propagate`.
public func elementToParallelDiskOffsetPropagate(_ value: [Double], _ stdDev: [Double], corr: [Double]? = nil) throws -> PropagatedResult {
    try requireLength(stdDev.count, value.count, "stdDev", 1)
    if let corr { try requireLength(corr.count, value.count * value.count, "corr", 2) }
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: value.count)
    try checked { detailP in
        value.withUnsafeBufferPointer { valueP in
            stdDev.withUnsafeBufferPointer { stdDevP in
                gradient.withUnsafeMutableBufferPointer { gradientP in
                    withOptionalBuffer(corr) { corrP in
                        rm_viewfactor_element_to_parallel_disk_offset_propagate(valueP.baseAddress, stdDevP.baseAddress, corrP, &outValue, &outStdDev, &outNote, gradientP.baseAddress, detailP)
                    }
                }
            }
        }
    }
    return PropagatedResult(value: outValue, stdDev: outStdDev, note: outNote, gradient: gradient)
}

/// Calls the C function `element_to_parallel_disk_offset_propagate_f32`.
public func elementToParallelDiskOffsetPropagate(_ value: [Float], _ stdDev: [Float], corr: [Float]? = nil) throws -> PropagatedResultF32 {
    try requireLength(stdDev.count, value.count, "stdDev", 1)
    if let corr { try requireLength(corr.count, value.count * value.count, "corr", 2) }
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: value.count)
    try checked { detailP in
        value.withUnsafeBufferPointer { valueP in
            stdDev.withUnsafeBufferPointer { stdDevP in
                gradient.withUnsafeMutableBufferPointer { gradientP in
                    withOptionalBuffer(corr) { corrP in
                        rm_viewfactor_element_to_parallel_disk_offset_propagate_f32(valueP.baseAddress, stdDevP.baseAddress, corrP, &outValue, &outStdDev, &outNote, gradientP.baseAddress, detailP)
                    }
                }
            }
        }
    }
    return PropagatedResultF32(value: outValue, stdDev: outStdDev, note: outNote, gradient: gradient)
}

/// Calls the C function `element_to_parallel_disk_offset_u`.
public func elementToParallelDiskOffset(_ r: Measured, _ h: Measured, _ e: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    try checked { detailP in
        rm_viewfactor_element_to_parallel_disk_offset_u(r.c, h.c, e.c, &out, detailP)
    }
    return MeasuredResult(out)
}

/// Calls the C function `element_to_parallel_rectangle`.
public func elementToParallelRectangle(_ a: Double, _ b: Double, _ c: Double) throws -> Double {
    var out: Double = 0
    try checked { detailP in
        rm_viewfactor_element_to_parallel_rectangle(a, b, c, &out, detailP)
    }
    return out
}

/// Calls the C function `element_to_parallel_rectangle_f32`.
public func elementToParallelRectangle(_ a: Float, _ b: Float, _ c: Float) throws -> Float {
    var out: Float = 0
    try checked { detailP in
        rm_viewfactor_element_to_parallel_rectangle_f32(a, b, c, &out, detailP)
    }
    return out
}

/// Calls the C function `element_to_parallel_rectangle_f32_u`.
public func elementToParallelRectangle(_ a: MeasuredF32, _ b: MeasuredF32, _ c: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    try checked { detailP in
        rm_viewfactor_element_to_parallel_rectangle_f32_u(a.c, b.c, c.c, &out, detailP)
    }
    return MeasuredResultF32(out)
}

/// Calls the C function `element_to_parallel_rectangle_offset`.
public func elementToParallelRectangleOffset(_ x0: Double, _ x1: Double, _ y0: Double, _ y1: Double, _ c: Double) throws -> Double {
    var out: Double = 0
    try checked { detailP in
        rm_viewfactor_element_to_parallel_rectangle_offset(x0, x1, y0, y1, c, &out, detailP)
    }
    return out
}

/// Calls the C function `element_to_parallel_rectangle_offset_f32`.
public func elementToParallelRectangleOffset(_ x0: Float, _ x1: Float, _ y0: Float, _ y1: Float, _ c: Float) throws -> Float {
    var out: Float = 0
    try checked { detailP in
        rm_viewfactor_element_to_parallel_rectangle_offset_f32(x0, x1, y0, y1, c, &out, detailP)
    }
    return out
}

/// Calls the C function `element_to_parallel_rectangle_offset_f32_u`.
public func elementToParallelRectangleOffset(_ x0: MeasuredF32, _ x1: MeasuredF32, _ y0: MeasuredF32, _ y1: MeasuredF32, _ c: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    try checked { detailP in
        rm_viewfactor_element_to_parallel_rectangle_offset_f32_u(x0.c, x1.c, y0.c, y1.c, c.c, &out, detailP)
    }
    return MeasuredResultF32(out)
}

/// Calls the C function `element_to_parallel_rectangle_offset_propagate`.
public func elementToParallelRectangleOffsetPropagate(_ value: [Double], _ stdDev: [Double], corr: [Double]? = nil) throws -> PropagatedResult {
    try requireLength(stdDev.count, value.count, "stdDev", 1)
    if let corr { try requireLength(corr.count, value.count * value.count, "corr", 2) }
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: value.count)
    try checked { detailP in
        value.withUnsafeBufferPointer { valueP in
            stdDev.withUnsafeBufferPointer { stdDevP in
                gradient.withUnsafeMutableBufferPointer { gradientP in
                    withOptionalBuffer(corr) { corrP in
                        rm_viewfactor_element_to_parallel_rectangle_offset_propagate(valueP.baseAddress, stdDevP.baseAddress, corrP, &outValue, &outStdDev, &outNote, gradientP.baseAddress, detailP)
                    }
                }
            }
        }
    }
    return PropagatedResult(value: outValue, stdDev: outStdDev, note: outNote, gradient: gradient)
}

/// Calls the C function `element_to_parallel_rectangle_offset_propagate_f32`.
public func elementToParallelRectangleOffsetPropagate(_ value: [Float], _ stdDev: [Float], corr: [Float]? = nil) throws -> PropagatedResultF32 {
    try requireLength(stdDev.count, value.count, "stdDev", 1)
    if let corr { try requireLength(corr.count, value.count * value.count, "corr", 2) }
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: value.count)
    try checked { detailP in
        value.withUnsafeBufferPointer { valueP in
            stdDev.withUnsafeBufferPointer { stdDevP in
                gradient.withUnsafeMutableBufferPointer { gradientP in
                    withOptionalBuffer(corr) { corrP in
                        rm_viewfactor_element_to_parallel_rectangle_offset_propagate_f32(valueP.baseAddress, stdDevP.baseAddress, corrP, &outValue, &outStdDev, &outNote, gradientP.baseAddress, detailP)
                    }
                }
            }
        }
    }
    return PropagatedResultF32(value: outValue, stdDev: outStdDev, note: outNote, gradient: gradient)
}

/// Calls the C function `element_to_parallel_rectangle_offset_u`.
public func elementToParallelRectangleOffset(_ x0: Measured, _ x1: Measured, _ y0: Measured, _ y1: Measured, _ c: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    try checked { detailP in
        rm_viewfactor_element_to_parallel_rectangle_offset_u(x0.c, x1.c, y0.c, y1.c, c.c, &out, detailP)
    }
    return MeasuredResult(out)
}

/// Calls the C function `element_to_parallel_rectangle_propagate`.
public func elementToParallelRectanglePropagate(_ value: [Double], _ stdDev: [Double], corr: [Double]? = nil) throws -> PropagatedResult {
    try requireLength(stdDev.count, value.count, "stdDev", 1)
    if let corr { try requireLength(corr.count, value.count * value.count, "corr", 2) }
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: value.count)
    try checked { detailP in
        value.withUnsafeBufferPointer { valueP in
            stdDev.withUnsafeBufferPointer { stdDevP in
                gradient.withUnsafeMutableBufferPointer { gradientP in
                    withOptionalBuffer(corr) { corrP in
                        rm_viewfactor_element_to_parallel_rectangle_propagate(valueP.baseAddress, stdDevP.baseAddress, corrP, &outValue, &outStdDev, &outNote, gradientP.baseAddress, detailP)
                    }
                }
            }
        }
    }
    return PropagatedResult(value: outValue, stdDev: outStdDev, note: outNote, gradient: gradient)
}

/// Calls the C function `element_to_parallel_rectangle_propagate_f32`.
public func elementToParallelRectanglePropagate(_ value: [Float], _ stdDev: [Float], corr: [Float]? = nil) throws -> PropagatedResultF32 {
    try requireLength(stdDev.count, value.count, "stdDev", 1)
    if let corr { try requireLength(corr.count, value.count * value.count, "corr", 2) }
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: value.count)
    try checked { detailP in
        value.withUnsafeBufferPointer { valueP in
            stdDev.withUnsafeBufferPointer { stdDevP in
                gradient.withUnsafeMutableBufferPointer { gradientP in
                    withOptionalBuffer(corr) { corrP in
                        rm_viewfactor_element_to_parallel_rectangle_propagate_f32(valueP.baseAddress, stdDevP.baseAddress, corrP, &outValue, &outStdDev, &outNote, gradientP.baseAddress, detailP)
                    }
                }
            }
        }
    }
    return PropagatedResultF32(value: outValue, stdDev: outStdDev, note: outNote, gradient: gradient)
}

/// Calls the C function `element_to_parallel_rectangle_u`.
public func elementToParallelRectangle(_ a: Measured, _ b: Measured, _ c: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    try checked { detailP in
        rm_viewfactor_element_to_parallel_rectangle_u(a.c, b.c, c.c, &out, detailP)
    }
    return MeasuredResult(out)
}

/// Calls the C function `element_to_perpendicular_rectangle`.
public func elementToPerpendicularRectangle(_ a: Double, _ b: Double, _ c: Double) throws -> Double {
    var out: Double = 0
    try checked { detailP in
        rm_viewfactor_element_to_perpendicular_rectangle(a, b, c, &out, detailP)
    }
    return out
}

/// Calls the C function `element_to_perpendicular_rectangle_f32`.
public func elementToPerpendicularRectangle(_ a: Float, _ b: Float, _ c: Float) throws -> Float {
    var out: Float = 0
    try checked { detailP in
        rm_viewfactor_element_to_perpendicular_rectangle_f32(a, b, c, &out, detailP)
    }
    return out
}

/// Calls the C function `element_to_perpendicular_rectangle_f32_u`.
public func elementToPerpendicularRectangle(_ a: MeasuredF32, _ b: MeasuredF32, _ c: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    try checked { detailP in
        rm_viewfactor_element_to_perpendicular_rectangle_f32_u(a.c, b.c, c.c, &out, detailP)
    }
    return MeasuredResultF32(out)
}

/// Calls the C function `element_to_perpendicular_rectangle_offset`.
public func elementToPerpendicularRectangleOffset(_ d: Double, _ y0: Double, _ y1: Double, _ z0: Double, _ z1: Double) throws -> Double {
    var out: Double = 0
    try checked { detailP in
        rm_viewfactor_element_to_perpendicular_rectangle_offset(d, y0, y1, z0, z1, &out, detailP)
    }
    return out
}

/// Calls the C function `element_to_perpendicular_rectangle_offset_f32`.
public func elementToPerpendicularRectangleOffset(_ d: Float, _ y0: Float, _ y1: Float, _ z0: Float, _ z1: Float) throws -> Float {
    var out: Float = 0
    try checked { detailP in
        rm_viewfactor_element_to_perpendicular_rectangle_offset_f32(d, y0, y1, z0, z1, &out, detailP)
    }
    return out
}

/// Calls the C function `element_to_perpendicular_rectangle_offset_f32_u`.
public func elementToPerpendicularRectangleOffset(_ d: MeasuredF32, _ y0: MeasuredF32, _ y1: MeasuredF32, _ z0: MeasuredF32, _ z1: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    try checked { detailP in
        rm_viewfactor_element_to_perpendicular_rectangle_offset_f32_u(d.c, y0.c, y1.c, z0.c, z1.c, &out, detailP)
    }
    return MeasuredResultF32(out)
}

/// Calls the C function `element_to_perpendicular_rectangle_offset_propagate`.
public func elementToPerpendicularRectangleOffsetPropagate(_ value: [Double], _ stdDev: [Double], corr: [Double]? = nil) throws -> PropagatedResult {
    try requireLength(stdDev.count, value.count, "stdDev", 1)
    if let corr { try requireLength(corr.count, value.count * value.count, "corr", 2) }
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: value.count)
    try checked { detailP in
        value.withUnsafeBufferPointer { valueP in
            stdDev.withUnsafeBufferPointer { stdDevP in
                gradient.withUnsafeMutableBufferPointer { gradientP in
                    withOptionalBuffer(corr) { corrP in
                        rm_viewfactor_element_to_perpendicular_rectangle_offset_propagate(valueP.baseAddress, stdDevP.baseAddress, corrP, &outValue, &outStdDev, &outNote, gradientP.baseAddress, detailP)
                    }
                }
            }
        }
    }
    return PropagatedResult(value: outValue, stdDev: outStdDev, note: outNote, gradient: gradient)
}

/// Calls the C function `element_to_perpendicular_rectangle_offset_propagate_f32`.
public func elementToPerpendicularRectangleOffsetPropagate(_ value: [Float], _ stdDev: [Float], corr: [Float]? = nil) throws -> PropagatedResultF32 {
    try requireLength(stdDev.count, value.count, "stdDev", 1)
    if let corr { try requireLength(corr.count, value.count * value.count, "corr", 2) }
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: value.count)
    try checked { detailP in
        value.withUnsafeBufferPointer { valueP in
            stdDev.withUnsafeBufferPointer { stdDevP in
                gradient.withUnsafeMutableBufferPointer { gradientP in
                    withOptionalBuffer(corr) { corrP in
                        rm_viewfactor_element_to_perpendicular_rectangle_offset_propagate_f32(valueP.baseAddress, stdDevP.baseAddress, corrP, &outValue, &outStdDev, &outNote, gradientP.baseAddress, detailP)
                    }
                }
            }
        }
    }
    return PropagatedResultF32(value: outValue, stdDev: outStdDev, note: outNote, gradient: gradient)
}

/// Calls the C function `element_to_perpendicular_rectangle_offset_u`.
public func elementToPerpendicularRectangleOffset(_ d: Measured, _ y0: Measured, _ y1: Measured, _ z0: Measured, _ z1: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    try checked { detailP in
        rm_viewfactor_element_to_perpendicular_rectangle_offset_u(d.c, y0.c, y1.c, z0.c, z1.c, &out, detailP)
    }
    return MeasuredResult(out)
}

/// Calls the C function `element_to_perpendicular_rectangle_propagate`.
public func elementToPerpendicularRectanglePropagate(_ value: [Double], _ stdDev: [Double], corr: [Double]? = nil) throws -> PropagatedResult {
    try requireLength(stdDev.count, value.count, "stdDev", 1)
    if let corr { try requireLength(corr.count, value.count * value.count, "corr", 2) }
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: value.count)
    try checked { detailP in
        value.withUnsafeBufferPointer { valueP in
            stdDev.withUnsafeBufferPointer { stdDevP in
                gradient.withUnsafeMutableBufferPointer { gradientP in
                    withOptionalBuffer(corr) { corrP in
                        rm_viewfactor_element_to_perpendicular_rectangle_propagate(valueP.baseAddress, stdDevP.baseAddress, corrP, &outValue, &outStdDev, &outNote, gradientP.baseAddress, detailP)
                    }
                }
            }
        }
    }
    return PropagatedResult(value: outValue, stdDev: outStdDev, note: outNote, gradient: gradient)
}

/// Calls the C function `element_to_perpendicular_rectangle_propagate_f32`.
public func elementToPerpendicularRectanglePropagate(_ value: [Float], _ stdDev: [Float], corr: [Float]? = nil) throws -> PropagatedResultF32 {
    try requireLength(stdDev.count, value.count, "stdDev", 1)
    if let corr { try requireLength(corr.count, value.count * value.count, "corr", 2) }
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: value.count)
    try checked { detailP in
        value.withUnsafeBufferPointer { valueP in
            stdDev.withUnsafeBufferPointer { stdDevP in
                gradient.withUnsafeMutableBufferPointer { gradientP in
                    withOptionalBuffer(corr) { corrP in
                        rm_viewfactor_element_to_perpendicular_rectangle_propagate_f32(valueP.baseAddress, stdDevP.baseAddress, corrP, &outValue, &outStdDev, &outNote, gradientP.baseAddress, detailP)
                    }
                }
            }
        }
    }
    return PropagatedResultF32(value: outValue, stdDev: outStdDev, note: outNote, gradient: gradient)
}

/// Calls the C function `element_to_perpendicular_rectangle_u`.
public func elementToPerpendicularRectangle(_ a: Measured, _ b: Measured, _ c: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    try checked { detailP in
        rm_viewfactor_element_to_perpendicular_rectangle_u(a.c, b.c, c.c, &out, detailP)
    }
    return MeasuredResult(out)
}

/// Calls the C function `element_to_sphere`.
public func elementToSphere(_ r: Double, _ d: Double) throws -> Double {
    var out: Double = 0
    try checked { detailP in
        rm_viewfactor_element_to_sphere(r, d, &out, detailP)
    }
    return out
}

/// Calls the C function `element_to_sphere_f32`.
public func elementToSphere(_ r: Float, _ d: Float) throws -> Float {
    var out: Float = 0
    try checked { detailP in
        rm_viewfactor_element_to_sphere_f32(r, d, &out, detailP)
    }
    return out
}

/// Calls the C function `element_to_sphere_f32_u`.
public func elementToSphere(_ r: MeasuredF32, _ d: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    try checked { detailP in
        rm_viewfactor_element_to_sphere_f32_u(r.c, d.c, &out, detailP)
    }
    return MeasuredResultF32(out)
}

/// Calls the C function `element_to_sphere_propagate`.
public func elementToSpherePropagate(_ value: [Double], _ stdDev: [Double], corr: [Double]? = nil) throws -> PropagatedResult {
    try requireLength(stdDev.count, value.count, "stdDev", 1)
    if let corr { try requireLength(corr.count, value.count * value.count, "corr", 2) }
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: value.count)
    try checked { detailP in
        value.withUnsafeBufferPointer { valueP in
            stdDev.withUnsafeBufferPointer { stdDevP in
                gradient.withUnsafeMutableBufferPointer { gradientP in
                    withOptionalBuffer(corr) { corrP in
                        rm_viewfactor_element_to_sphere_propagate(valueP.baseAddress, stdDevP.baseAddress, corrP, &outValue, &outStdDev, &outNote, gradientP.baseAddress, detailP)
                    }
                }
            }
        }
    }
    return PropagatedResult(value: outValue, stdDev: outStdDev, note: outNote, gradient: gradient)
}

/// Calls the C function `element_to_sphere_propagate_f32`.
public func elementToSpherePropagate(_ value: [Float], _ stdDev: [Float], corr: [Float]? = nil) throws -> PropagatedResultF32 {
    try requireLength(stdDev.count, value.count, "stdDev", 1)
    if let corr { try requireLength(corr.count, value.count * value.count, "corr", 2) }
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: value.count)
    try checked { detailP in
        value.withUnsafeBufferPointer { valueP in
            stdDev.withUnsafeBufferPointer { stdDevP in
                gradient.withUnsafeMutableBufferPointer { gradientP in
                    withOptionalBuffer(corr) { corrP in
                        rm_viewfactor_element_to_sphere_propagate_f32(valueP.baseAddress, stdDevP.baseAddress, corrP, &outValue, &outStdDev, &outNote, gradientP.baseAddress, detailP)
                    }
                }
            }
        }
    }
    return PropagatedResultF32(value: outValue, stdDev: outStdDev, note: outNote, gradient: gradient)
}

/// Calls the C function `element_to_sphere_u`.
public func elementToSphere(_ r: Measured, _ d: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    try checked { detailP in
        rm_viewfactor_element_to_sphere_u(r.c, d.c, &out, detailP)
    }
    return MeasuredResult(out)
}

/// Calls the C function `frustum_end_to_lateral`.
public func frustumEndToLateral(_ rEnd: Double, _ rOther: Double, _ h: Double) throws -> Double {
    var out: Double = 0
    try checked { detailP in
        rm_viewfactor_frustum_end_to_lateral(rEnd, rOther, h, &out, detailP)
    }
    return out
}

/// Calls the C function `frustum_end_to_lateral_f32`.
public func frustumEndToLateral(_ rEnd: Float, _ rOther: Float, _ h: Float) throws -> Float {
    var out: Float = 0
    try checked { detailP in
        rm_viewfactor_frustum_end_to_lateral_f32(rEnd, rOther, h, &out, detailP)
    }
    return out
}

/// Calls the C function `frustum_end_to_lateral_f32_u`.
public func frustumEndToLateral(_ rEnd: MeasuredF32, _ rOther: MeasuredF32, _ h: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    try checked { detailP in
        rm_viewfactor_frustum_end_to_lateral_f32_u(rEnd.c, rOther.c, h.c, &out, detailP)
    }
    return MeasuredResultF32(out)
}

/// Calls the C function `frustum_end_to_lateral_propagate`.
public func frustumEndToLateralPropagate(_ value: [Double], _ stdDev: [Double], corr: [Double]? = nil) throws -> PropagatedResult {
    try requireLength(stdDev.count, value.count, "stdDev", 1)
    if let corr { try requireLength(corr.count, value.count * value.count, "corr", 2) }
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: value.count)
    try checked { detailP in
        value.withUnsafeBufferPointer { valueP in
            stdDev.withUnsafeBufferPointer { stdDevP in
                gradient.withUnsafeMutableBufferPointer { gradientP in
                    withOptionalBuffer(corr) { corrP in
                        rm_viewfactor_frustum_end_to_lateral_propagate(valueP.baseAddress, stdDevP.baseAddress, corrP, &outValue, &outStdDev, &outNote, gradientP.baseAddress, detailP)
                    }
                }
            }
        }
    }
    return PropagatedResult(value: outValue, stdDev: outStdDev, note: outNote, gradient: gradient)
}

/// Calls the C function `frustum_end_to_lateral_propagate_f32`.
public func frustumEndToLateralPropagate(_ value: [Float], _ stdDev: [Float], corr: [Float]? = nil) throws -> PropagatedResultF32 {
    try requireLength(stdDev.count, value.count, "stdDev", 1)
    if let corr { try requireLength(corr.count, value.count * value.count, "corr", 2) }
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: value.count)
    try checked { detailP in
        value.withUnsafeBufferPointer { valueP in
            stdDev.withUnsafeBufferPointer { stdDevP in
                gradient.withUnsafeMutableBufferPointer { gradientP in
                    withOptionalBuffer(corr) { corrP in
                        rm_viewfactor_frustum_end_to_lateral_propagate_f32(valueP.baseAddress, stdDevP.baseAddress, corrP, &outValue, &outStdDev, &outNote, gradientP.baseAddress, detailP)
                    }
                }
            }
        }
    }
    return PropagatedResultF32(value: outValue, stdDev: outStdDev, note: outNote, gradient: gradient)
}

/// Calls the C function `frustum_end_to_lateral_u`.
public func frustumEndToLateral(_ rEnd: Measured, _ rOther: Measured, _ h: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    try checked { detailP in
        rm_viewfactor_frustum_end_to_lateral_u(rEnd.c, rOther.c, h.c, &out, detailP)
    }
    return MeasuredResult(out)
}

/// Calls the C function `frustum_lateral_to_end`.
public func frustumLateralToEnd(_ rEnd: Double, _ rOther: Double, _ h: Double) throws -> Double {
    var out: Double = 0
    try checked { detailP in
        rm_viewfactor_frustum_lateral_to_end(rEnd, rOther, h, &out, detailP)
    }
    return out
}

/// Calls the C function `frustum_lateral_to_end_f32`.
public func frustumLateralToEnd(_ rEnd: Float, _ rOther: Float, _ h: Float) throws -> Float {
    var out: Float = 0
    try checked { detailP in
        rm_viewfactor_frustum_lateral_to_end_f32(rEnd, rOther, h, &out, detailP)
    }
    return out
}

/// Calls the C function `frustum_lateral_to_end_f32_u`.
public func frustumLateralToEnd(_ rEnd: MeasuredF32, _ rOther: MeasuredF32, _ h: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    try checked { detailP in
        rm_viewfactor_frustum_lateral_to_end_f32_u(rEnd.c, rOther.c, h.c, &out, detailP)
    }
    return MeasuredResultF32(out)
}

/// Calls the C function `frustum_lateral_to_end_propagate`.
public func frustumLateralToEndPropagate(_ value: [Double], _ stdDev: [Double], corr: [Double]? = nil) throws -> PropagatedResult {
    try requireLength(stdDev.count, value.count, "stdDev", 1)
    if let corr { try requireLength(corr.count, value.count * value.count, "corr", 2) }
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: value.count)
    try checked { detailP in
        value.withUnsafeBufferPointer { valueP in
            stdDev.withUnsafeBufferPointer { stdDevP in
                gradient.withUnsafeMutableBufferPointer { gradientP in
                    withOptionalBuffer(corr) { corrP in
                        rm_viewfactor_frustum_lateral_to_end_propagate(valueP.baseAddress, stdDevP.baseAddress, corrP, &outValue, &outStdDev, &outNote, gradientP.baseAddress, detailP)
                    }
                }
            }
        }
    }
    return PropagatedResult(value: outValue, stdDev: outStdDev, note: outNote, gradient: gradient)
}

/// Calls the C function `frustum_lateral_to_end_propagate_f32`.
public func frustumLateralToEndPropagate(_ value: [Float], _ stdDev: [Float], corr: [Float]? = nil) throws -> PropagatedResultF32 {
    try requireLength(stdDev.count, value.count, "stdDev", 1)
    if let corr { try requireLength(corr.count, value.count * value.count, "corr", 2) }
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: value.count)
    try checked { detailP in
        value.withUnsafeBufferPointer { valueP in
            stdDev.withUnsafeBufferPointer { stdDevP in
                gradient.withUnsafeMutableBufferPointer { gradientP in
                    withOptionalBuffer(corr) { corrP in
                        rm_viewfactor_frustum_lateral_to_end_propagate_f32(valueP.baseAddress, stdDevP.baseAddress, corrP, &outValue, &outStdDev, &outNote, gradientP.baseAddress, detailP)
                    }
                }
            }
        }
    }
    return PropagatedResultF32(value: outValue, stdDev: outStdDev, note: outNote, gradient: gradient)
}

/// Calls the C function `frustum_lateral_to_end_u`.
public func frustumLateralToEnd(_ rEnd: Measured, _ rOther: Measured, _ h: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    try checked { detailP in
        rm_viewfactor_frustum_lateral_to_end_u(rEnd.c, rOther.c, h.c, &out, detailP)
    }
    return MeasuredResult(out)
}

/// Calls the C function `frustum_lateral_to_lateral`.
public func frustumLateralToLateral(_ r1: Double, _ r2: Double, _ h: Double) throws -> Double {
    var out: Double = 0
    try checked { detailP in
        rm_viewfactor_frustum_lateral_to_lateral(r1, r2, h, &out, detailP)
    }
    return out
}

/// Calls the C function `frustum_lateral_to_lateral_f32`.
public func frustumLateralToLateral(_ r1: Float, _ r2: Float, _ h: Float) throws -> Float {
    var out: Float = 0
    try checked { detailP in
        rm_viewfactor_frustum_lateral_to_lateral_f32(r1, r2, h, &out, detailP)
    }
    return out
}

/// Calls the C function `frustum_lateral_to_lateral_f32_u`.
public func frustumLateralToLateral(_ r1: MeasuredF32, _ r2: MeasuredF32, _ h: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    try checked { detailP in
        rm_viewfactor_frustum_lateral_to_lateral_f32_u(r1.c, r2.c, h.c, &out, detailP)
    }
    return MeasuredResultF32(out)
}

/// Calls the C function `frustum_lateral_to_lateral_propagate`.
public func frustumLateralToLateralPropagate(_ value: [Double], _ stdDev: [Double], corr: [Double]? = nil) throws -> PropagatedResult {
    try requireLength(stdDev.count, value.count, "stdDev", 1)
    if let corr { try requireLength(corr.count, value.count * value.count, "corr", 2) }
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: value.count)
    try checked { detailP in
        value.withUnsafeBufferPointer { valueP in
            stdDev.withUnsafeBufferPointer { stdDevP in
                gradient.withUnsafeMutableBufferPointer { gradientP in
                    withOptionalBuffer(corr) { corrP in
                        rm_viewfactor_frustum_lateral_to_lateral_propagate(valueP.baseAddress, stdDevP.baseAddress, corrP, &outValue, &outStdDev, &outNote, gradientP.baseAddress, detailP)
                    }
                }
            }
        }
    }
    return PropagatedResult(value: outValue, stdDev: outStdDev, note: outNote, gradient: gradient)
}

/// Calls the C function `frustum_lateral_to_lateral_propagate_f32`.
public func frustumLateralToLateralPropagate(_ value: [Float], _ stdDev: [Float], corr: [Float]? = nil) throws -> PropagatedResultF32 {
    try requireLength(stdDev.count, value.count, "stdDev", 1)
    if let corr { try requireLength(corr.count, value.count * value.count, "corr", 2) }
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: value.count)
    try checked { detailP in
        value.withUnsafeBufferPointer { valueP in
            stdDev.withUnsafeBufferPointer { stdDevP in
                gradient.withUnsafeMutableBufferPointer { gradientP in
                    withOptionalBuffer(corr) { corrP in
                        rm_viewfactor_frustum_lateral_to_lateral_propagate_f32(valueP.baseAddress, stdDevP.baseAddress, corrP, &outValue, &outStdDev, &outNote, gradientP.baseAddress, detailP)
                    }
                }
            }
        }
    }
    return PropagatedResultF32(value: outValue, stdDev: outStdDev, note: outNote, gradient: gradient)
}

/// Calls the C function `frustum_lateral_to_lateral_u`.
public func frustumLateralToLateral(_ r1: Measured, _ r2: Measured, _ h: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    try checked { detailP in
        rm_viewfactor_frustum_lateral_to_lateral_u(r1.c, r2.c, h.c, &out, detailP)
    }
    return MeasuredResult(out)
}

/// Calls the C function `gray_enclosure_heat_flows`.
public func grayEnclosureHeatFlows(_ n: Int, _ f: [Double], _ area: [Double], _ emissivity: [Double], _ eb: [Double]) throws -> [Double] {
    try requireRange(n, 1, 46340, "n", 0)
    var work = [Double](repeating: 0, count: n * (n + 1))
    var q = [Double](repeating: 0, count: n)
    try checked { detailP in
        f.withUnsafeBufferPointer { fP in
            area.withUnsafeBufferPointer { areaP in
                emissivity.withUnsafeBufferPointer { emissivityP in
                    eb.withUnsafeBufferPointer { ebP in
                        work.withUnsafeMutableBufferPointer { workP in
                            q.withUnsafeMutableBufferPointer { qP in
                                rm_viewfactor_gray_enclosure_heat_flows(n, fP.baseAddress, fP.count, areaP.baseAddress, areaP.count, emissivityP.baseAddress, emissivityP.count, ebP.baseAddress, ebP.count, workP.baseAddress, workP.count, qP.baseAddress, qP.count, detailP)
                            }
                        }
                    }
                }
            }
        }
    }
    return q
}

/// Calls the C function `gray_enclosure_heat_flows_f32`.
public func grayEnclosureHeatFlows(_ n: Int, _ f: [Float], _ area: [Float], _ emissivity: [Float], _ eb: [Float]) throws -> [Float] {
    try requireRange(n, 1, 46340, "n", 0)
    var work = [Float](repeating: 0, count: n * (n + 1))
    var q = [Float](repeating: 0, count: n)
    try checked { detailP in
        f.withUnsafeBufferPointer { fP in
            area.withUnsafeBufferPointer { areaP in
                emissivity.withUnsafeBufferPointer { emissivityP in
                    eb.withUnsafeBufferPointer { ebP in
                        work.withUnsafeMutableBufferPointer { workP in
                            q.withUnsafeMutableBufferPointer { qP in
                                rm_viewfactor_gray_enclosure_heat_flows_f32(n, fP.baseAddress, fP.count, areaP.baseAddress, areaP.count, emissivityP.baseAddress, emissivityP.count, ebP.baseAddress, ebP.count, workP.baseAddress, workP.count, qP.baseAddress, qP.count, detailP)
                            }
                        }
                    }
                }
            }
        }
    }
    return q
}

/// Calls the C function `parallel_cylinders`.
public func parallelCylinders(_ r: Double, _ d: Double) throws -> Double {
    var out: Double = 0
    try checked { detailP in
        rm_viewfactor_parallel_cylinders(r, d, &out, detailP)
    }
    return out
}

/// Calls the C function `parallel_cylinders_f32`.
public func parallelCylinders(_ r: Float, _ d: Float) throws -> Float {
    var out: Float = 0
    try checked { detailP in
        rm_viewfactor_parallel_cylinders_f32(r, d, &out, detailP)
    }
    return out
}

/// Calls the C function `parallel_cylinders_f32_u`.
public func parallelCylinders(_ r: MeasuredF32, _ d: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    try checked { detailP in
        rm_viewfactor_parallel_cylinders_f32_u(r.c, d.c, &out, detailP)
    }
    return MeasuredResultF32(out)
}

/// Calls the C function `parallel_cylinders_propagate`.
public func parallelCylindersPropagate(_ value: [Double], _ stdDev: [Double], corr: [Double]? = nil) throws -> PropagatedResult {
    try requireLength(stdDev.count, value.count, "stdDev", 1)
    if let corr { try requireLength(corr.count, value.count * value.count, "corr", 2) }
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: value.count)
    try checked { detailP in
        value.withUnsafeBufferPointer { valueP in
            stdDev.withUnsafeBufferPointer { stdDevP in
                gradient.withUnsafeMutableBufferPointer { gradientP in
                    withOptionalBuffer(corr) { corrP in
                        rm_viewfactor_parallel_cylinders_propagate(valueP.baseAddress, stdDevP.baseAddress, corrP, &outValue, &outStdDev, &outNote, gradientP.baseAddress, detailP)
                    }
                }
            }
        }
    }
    return PropagatedResult(value: outValue, stdDev: outStdDev, note: outNote, gradient: gradient)
}

/// Calls the C function `parallel_cylinders_propagate_f32`.
public func parallelCylindersPropagate(_ value: [Float], _ stdDev: [Float], corr: [Float]? = nil) throws -> PropagatedResultF32 {
    try requireLength(stdDev.count, value.count, "stdDev", 1)
    if let corr { try requireLength(corr.count, value.count * value.count, "corr", 2) }
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: value.count)
    try checked { detailP in
        value.withUnsafeBufferPointer { valueP in
            stdDev.withUnsafeBufferPointer { stdDevP in
                gradient.withUnsafeMutableBufferPointer { gradientP in
                    withOptionalBuffer(corr) { corrP in
                        rm_viewfactor_parallel_cylinders_propagate_f32(valueP.baseAddress, stdDevP.baseAddress, corrP, &outValue, &outStdDev, &outNote, gradientP.baseAddress, detailP)
                    }
                }
            }
        }
    }
    return PropagatedResultF32(value: outValue, stdDev: outStdDev, note: outNote, gradient: gradient)
}

/// Calls the C function `parallel_cylinders_u`.
public func parallelCylinders(_ r: Measured, _ d: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    try checked { detailP in
        rm_viewfactor_parallel_cylinders_u(r.c, d.c, &out, detailP)
    }
    return MeasuredResult(out)
}

/// Calls the C function `parallel_cylinders_unequal`.
public func parallelCylindersUnequal(_ r1: Double, _ r2: Double, _ d: Double) throws -> Double {
    var out: Double = 0
    try checked { detailP in
        rm_viewfactor_parallel_cylinders_unequal(r1, r2, d, &out, detailP)
    }
    return out
}

/// Calls the C function `parallel_cylinders_unequal_f32`.
public func parallelCylindersUnequal(_ r1: Float, _ r2: Float, _ d: Float) throws -> Float {
    var out: Float = 0
    try checked { detailP in
        rm_viewfactor_parallel_cylinders_unequal_f32(r1, r2, d, &out, detailP)
    }
    return out
}

/// Calls the C function `parallel_cylinders_unequal_f32_u`.
public func parallelCylindersUnequal(_ r1: MeasuredF32, _ r2: MeasuredF32, _ d: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    try checked { detailP in
        rm_viewfactor_parallel_cylinders_unequal_f32_u(r1.c, r2.c, d.c, &out, detailP)
    }
    return MeasuredResultF32(out)
}

/// Calls the C function `parallel_cylinders_unequal_propagate`.
public func parallelCylindersUnequalPropagate(_ value: [Double], _ stdDev: [Double], corr: [Double]? = nil) throws -> PropagatedResult {
    try requireLength(stdDev.count, value.count, "stdDev", 1)
    if let corr { try requireLength(corr.count, value.count * value.count, "corr", 2) }
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: value.count)
    try checked { detailP in
        value.withUnsafeBufferPointer { valueP in
            stdDev.withUnsafeBufferPointer { stdDevP in
                gradient.withUnsafeMutableBufferPointer { gradientP in
                    withOptionalBuffer(corr) { corrP in
                        rm_viewfactor_parallel_cylinders_unequal_propagate(valueP.baseAddress, stdDevP.baseAddress, corrP, &outValue, &outStdDev, &outNote, gradientP.baseAddress, detailP)
                    }
                }
            }
        }
    }
    return PropagatedResult(value: outValue, stdDev: outStdDev, note: outNote, gradient: gradient)
}

/// Calls the C function `parallel_cylinders_unequal_propagate_f32`.
public func parallelCylindersUnequalPropagate(_ value: [Float], _ stdDev: [Float], corr: [Float]? = nil) throws -> PropagatedResultF32 {
    try requireLength(stdDev.count, value.count, "stdDev", 1)
    if let corr { try requireLength(corr.count, value.count * value.count, "corr", 2) }
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: value.count)
    try checked { detailP in
        value.withUnsafeBufferPointer { valueP in
            stdDev.withUnsafeBufferPointer { stdDevP in
                gradient.withUnsafeMutableBufferPointer { gradientP in
                    withOptionalBuffer(corr) { corrP in
                        rm_viewfactor_parallel_cylinders_unequal_propagate_f32(valueP.baseAddress, stdDevP.baseAddress, corrP, &outValue, &outStdDev, &outNote, gradientP.baseAddress, detailP)
                    }
                }
            }
        }
    }
    return PropagatedResultF32(value: outValue, stdDev: outStdDev, note: outNote, gradient: gradient)
}

/// Calls the C function `parallel_cylinders_unequal_u`.
public func parallelCylindersUnequal(_ r1: Measured, _ r2: Measured, _ d: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    try checked { detailP in
        rm_viewfactor_parallel_cylinders_unequal_u(r1.c, r2.c, d.c, &out, detailP)
    }
    return MeasuredResult(out)
}

/// Calls the C function `parallel_rectangles`.
public func parallelRectangles(_ a: Double, _ b: Double, _ c: Double) throws -> Double {
    var out: Double = 0
    try checked { detailP in
        rm_viewfactor_parallel_rectangles(a, b, c, &out, detailP)
    }
    return out
}

/// Calls the C function `parallel_rectangles_f32`.
public func parallelRectangles(_ a: Float, _ b: Float, _ c: Float) throws -> Float {
    var out: Float = 0
    try checked { detailP in
        rm_viewfactor_parallel_rectangles_f32(a, b, c, &out, detailP)
    }
    return out
}

/// Calls the C function `parallel_rectangles_f32_u`.
public func parallelRectangles(_ a: MeasuredF32, _ b: MeasuredF32, _ c: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    try checked { detailP in
        rm_viewfactor_parallel_rectangles_f32_u(a.c, b.c, c.c, &out, detailP)
    }
    return MeasuredResultF32(out)
}

/// Calls the C function `parallel_rectangles_offset`.
public func parallelRectanglesOffset(_ r1: Rect, _ r2: Rect, _ z: Double) throws -> Double {
    var out: Double = 0
    try checked { detailP in
        withUnsafePointer(to: r1.c) { r1P in
            withUnsafePointer(to: r2.c) { r2P in
                rm_viewfactor_parallel_rectangles_offset(r1P, r2P, z, &out, detailP)
            }
        }
    }
    return out
}

/// Calls the C function `parallel_rectangles_offset_f32`.
public func parallelRectanglesOffset(_ r1: RectF32, _ r2: RectF32, _ z: Float) throws -> Float {
    var out: Float = 0
    try checked { detailP in
        withUnsafePointer(to: r1.c) { r1P in
            withUnsafePointer(to: r2.c) { r2P in
                rm_viewfactor_parallel_rectangles_offset_f32(r1P, r2P, z, &out, detailP)
            }
        }
    }
    return out
}

/// Calls the C function `parallel_rectangles_offset_f32_u`.
public func parallelRectanglesOffset(_ r1: RectMeasuredF32, _ r2: RectMeasuredF32, _ z: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    try checked { detailP in
        withUnsafePointer(to: r1.c) { r1P in
            withUnsafePointer(to: r2.c) { r2P in
                rm_viewfactor_parallel_rectangles_offset_f32_u(r1P, r2P, z.c, &out, detailP)
            }
        }
    }
    return MeasuredResultF32(out)
}

/// Calls the C function `parallel_rectangles_offset_propagate`.
public func parallelRectanglesOffsetPropagate(_ value: [Double], _ stdDev: [Double], corr: [Double]? = nil) throws -> PropagatedResult {
    try requireLength(stdDev.count, value.count, "stdDev", 1)
    if let corr { try requireLength(corr.count, value.count * value.count, "corr", 2) }
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: value.count)
    try checked { detailP in
        value.withUnsafeBufferPointer { valueP in
            stdDev.withUnsafeBufferPointer { stdDevP in
                gradient.withUnsafeMutableBufferPointer { gradientP in
                    withOptionalBuffer(corr) { corrP in
                        rm_viewfactor_parallel_rectangles_offset_propagate(valueP.baseAddress, stdDevP.baseAddress, corrP, &outValue, &outStdDev, &outNote, gradientP.baseAddress, detailP)
                    }
                }
            }
        }
    }
    return PropagatedResult(value: outValue, stdDev: outStdDev, note: outNote, gradient: gradient)
}

/// Calls the C function `parallel_rectangles_offset_propagate_f32`.
public func parallelRectanglesOffsetPropagate(_ value: [Float], _ stdDev: [Float], corr: [Float]? = nil) throws -> PropagatedResultF32 {
    try requireLength(stdDev.count, value.count, "stdDev", 1)
    if let corr { try requireLength(corr.count, value.count * value.count, "corr", 2) }
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: value.count)
    try checked { detailP in
        value.withUnsafeBufferPointer { valueP in
            stdDev.withUnsafeBufferPointer { stdDevP in
                gradient.withUnsafeMutableBufferPointer { gradientP in
                    withOptionalBuffer(corr) { corrP in
                        rm_viewfactor_parallel_rectangles_offset_propagate_f32(valueP.baseAddress, stdDevP.baseAddress, corrP, &outValue, &outStdDev, &outNote, gradientP.baseAddress, detailP)
                    }
                }
            }
        }
    }
    return PropagatedResultF32(value: outValue, stdDev: outStdDev, note: outNote, gradient: gradient)
}

/// Calls the C function `parallel_rectangles_offset_u`.
public func parallelRectanglesOffset(_ r1: RectMeasured, _ r2: RectMeasured, _ z: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    try checked { detailP in
        withUnsafePointer(to: r1.c) { r1P in
            withUnsafePointer(to: r2.c) { r2P in
                rm_viewfactor_parallel_rectangles_offset_u(r1P, r2P, z.c, &out, detailP)
            }
        }
    }
    return MeasuredResult(out)
}

/// Calls the C function `parallel_rectangles_propagate`.
public func parallelRectanglesPropagate(_ value: [Double], _ stdDev: [Double], corr: [Double]? = nil) throws -> PropagatedResult {
    try requireLength(stdDev.count, value.count, "stdDev", 1)
    if let corr { try requireLength(corr.count, value.count * value.count, "corr", 2) }
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: value.count)
    try checked { detailP in
        value.withUnsafeBufferPointer { valueP in
            stdDev.withUnsafeBufferPointer { stdDevP in
                gradient.withUnsafeMutableBufferPointer { gradientP in
                    withOptionalBuffer(corr) { corrP in
                        rm_viewfactor_parallel_rectangles_propagate(valueP.baseAddress, stdDevP.baseAddress, corrP, &outValue, &outStdDev, &outNote, gradientP.baseAddress, detailP)
                    }
                }
            }
        }
    }
    return PropagatedResult(value: outValue, stdDev: outStdDev, note: outNote, gradient: gradient)
}

/// Calls the C function `parallel_rectangles_propagate_f32`.
public func parallelRectanglesPropagate(_ value: [Float], _ stdDev: [Float], corr: [Float]? = nil) throws -> PropagatedResultF32 {
    try requireLength(stdDev.count, value.count, "stdDev", 1)
    if let corr { try requireLength(corr.count, value.count * value.count, "corr", 2) }
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: value.count)
    try checked { detailP in
        value.withUnsafeBufferPointer { valueP in
            stdDev.withUnsafeBufferPointer { stdDevP in
                gradient.withUnsafeMutableBufferPointer { gradientP in
                    withOptionalBuffer(corr) { corrP in
                        rm_viewfactor_parallel_rectangles_propagate_f32(valueP.baseAddress, stdDevP.baseAddress, corrP, &outValue, &outStdDev, &outNote, gradientP.baseAddress, detailP)
                    }
                }
            }
        }
    }
    return PropagatedResultF32(value: outValue, stdDev: outStdDev, note: outNote, gradient: gradient)
}

/// Calls the C function `parallel_rectangles_u`.
public func parallelRectangles(_ a: Measured, _ b: Measured, _ c: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    try checked { detailP in
        rm_viewfactor_parallel_rectangles_u(a.c, b.c, c.c, &out, detailP)
    }
    return MeasuredResult(out)
}

/// Calls the C function `parallel_strips`.
public func parallelStrips(_ w: Double, _ h: Double) throws -> Double {
    var out: Double = 0
    try checked { detailP in
        rm_viewfactor_parallel_strips(w, h, &out, detailP)
    }
    return out
}

/// Calls the C function `parallel_strips_f32`.
public func parallelStrips(_ w: Float, _ h: Float) throws -> Float {
    var out: Float = 0
    try checked { detailP in
        rm_viewfactor_parallel_strips_f32(w, h, &out, detailP)
    }
    return out
}

/// Calls the C function `parallel_strips_f32_u`.
public func parallelStrips(_ w: MeasuredF32, _ h: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    try checked { detailP in
        rm_viewfactor_parallel_strips_f32_u(w.c, h.c, &out, detailP)
    }
    return MeasuredResultF32(out)
}

/// Calls the C function `parallel_strips_offset`.
public func parallelStripsOffset(_ w1: Double, _ w2: Double, _ s: Double, _ h: Double) throws -> Double {
    var out: Double = 0
    try checked { detailP in
        rm_viewfactor_parallel_strips_offset(w1, w2, s, h, &out, detailP)
    }
    return out
}

/// Calls the C function `parallel_strips_offset_f32`.
public func parallelStripsOffset(_ w1: Float, _ w2: Float, _ s: Float, _ h: Float) throws -> Float {
    var out: Float = 0
    try checked { detailP in
        rm_viewfactor_parallel_strips_offset_f32(w1, w2, s, h, &out, detailP)
    }
    return out
}

/// Calls the C function `parallel_strips_offset_f32_u`.
public func parallelStripsOffset(_ w1: MeasuredF32, _ w2: MeasuredF32, _ s: MeasuredF32, _ h: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    try checked { detailP in
        rm_viewfactor_parallel_strips_offset_f32_u(w1.c, w2.c, s.c, h.c, &out, detailP)
    }
    return MeasuredResultF32(out)
}

/// Calls the C function `parallel_strips_offset_propagate`.
public func parallelStripsOffsetPropagate(_ value: [Double], _ stdDev: [Double], corr: [Double]? = nil) throws -> PropagatedResult {
    try requireLength(stdDev.count, value.count, "stdDev", 1)
    if let corr { try requireLength(corr.count, value.count * value.count, "corr", 2) }
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: value.count)
    try checked { detailP in
        value.withUnsafeBufferPointer { valueP in
            stdDev.withUnsafeBufferPointer { stdDevP in
                gradient.withUnsafeMutableBufferPointer { gradientP in
                    withOptionalBuffer(corr) { corrP in
                        rm_viewfactor_parallel_strips_offset_propagate(valueP.baseAddress, stdDevP.baseAddress, corrP, &outValue, &outStdDev, &outNote, gradientP.baseAddress, detailP)
                    }
                }
            }
        }
    }
    return PropagatedResult(value: outValue, stdDev: outStdDev, note: outNote, gradient: gradient)
}

/// Calls the C function `parallel_strips_offset_propagate_f32`.
public func parallelStripsOffsetPropagate(_ value: [Float], _ stdDev: [Float], corr: [Float]? = nil) throws -> PropagatedResultF32 {
    try requireLength(stdDev.count, value.count, "stdDev", 1)
    if let corr { try requireLength(corr.count, value.count * value.count, "corr", 2) }
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: value.count)
    try checked { detailP in
        value.withUnsafeBufferPointer { valueP in
            stdDev.withUnsafeBufferPointer { stdDevP in
                gradient.withUnsafeMutableBufferPointer { gradientP in
                    withOptionalBuffer(corr) { corrP in
                        rm_viewfactor_parallel_strips_offset_propagate_f32(valueP.baseAddress, stdDevP.baseAddress, corrP, &outValue, &outStdDev, &outNote, gradientP.baseAddress, detailP)
                    }
                }
            }
        }
    }
    return PropagatedResultF32(value: outValue, stdDev: outStdDev, note: outNote, gradient: gradient)
}

/// Calls the C function `parallel_strips_offset_u`.
public func parallelStripsOffset(_ w1: Measured, _ w2: Measured, _ s: Measured, _ h: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    try checked { detailP in
        rm_viewfactor_parallel_strips_offset_u(w1.c, w2.c, s.c, h.c, &out, detailP)
    }
    return MeasuredResult(out)
}

/// Calls the C function `parallel_strips_propagate`.
public func parallelStripsPropagate(_ value: [Double], _ stdDev: [Double], corr: [Double]? = nil) throws -> PropagatedResult {
    try requireLength(stdDev.count, value.count, "stdDev", 1)
    if let corr { try requireLength(corr.count, value.count * value.count, "corr", 2) }
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: value.count)
    try checked { detailP in
        value.withUnsafeBufferPointer { valueP in
            stdDev.withUnsafeBufferPointer { stdDevP in
                gradient.withUnsafeMutableBufferPointer { gradientP in
                    withOptionalBuffer(corr) { corrP in
                        rm_viewfactor_parallel_strips_propagate(valueP.baseAddress, stdDevP.baseAddress, corrP, &outValue, &outStdDev, &outNote, gradientP.baseAddress, detailP)
                    }
                }
            }
        }
    }
    return PropagatedResult(value: outValue, stdDev: outStdDev, note: outNote, gradient: gradient)
}

/// Calls the C function `parallel_strips_propagate_f32`.
public func parallelStripsPropagate(_ value: [Float], _ stdDev: [Float], corr: [Float]? = nil) throws -> PropagatedResultF32 {
    try requireLength(stdDev.count, value.count, "stdDev", 1)
    if let corr { try requireLength(corr.count, value.count * value.count, "corr", 2) }
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: value.count)
    try checked { detailP in
        value.withUnsafeBufferPointer { valueP in
            stdDev.withUnsafeBufferPointer { stdDevP in
                gradient.withUnsafeMutableBufferPointer { gradientP in
                    withOptionalBuffer(corr) { corrP in
                        rm_viewfactor_parallel_strips_propagate_f32(valueP.baseAddress, stdDevP.baseAddress, corrP, &outValue, &outStdDev, &outNote, gradientP.baseAddress, detailP)
                    }
                }
            }
        }
    }
    return PropagatedResultF32(value: outValue, stdDev: outStdDev, note: outNote, gradient: gradient)
}

/// Calls the C function `parallel_strips_u`.
public func parallelStrips(_ w: Measured, _ h: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    try checked { detailP in
        rm_viewfactor_parallel_strips_u(w.c, h.c, &out, detailP)
    }
    return MeasuredResult(out)
}

/// Calls the C function `perpendicular_rectangles`.
public func perpendicularRectangles(_ w: Double, _ h: Double, _ l: Double) throws -> Double {
    var out: Double = 0
    try checked { detailP in
        rm_viewfactor_perpendicular_rectangles(w, h, l, &out, detailP)
    }
    return out
}

/// Calls the C function `perpendicular_rectangles_f32`.
public func perpendicularRectangles(_ w: Float, _ h: Float, _ l: Float) throws -> Float {
    var out: Float = 0
    try checked { detailP in
        rm_viewfactor_perpendicular_rectangles_f32(w, h, l, &out, detailP)
    }
    return out
}

/// Calls the C function `perpendicular_rectangles_f32_u`.
public func perpendicularRectangles(_ w: MeasuredF32, _ h: MeasuredF32, _ l: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    try checked { detailP in
        rm_viewfactor_perpendicular_rectangles_f32_u(w.c, h.c, l.c, &out, detailP)
    }
    return MeasuredResultF32(out)
}

/// Calls the C function `perpendicular_rectangles_offset`.
public func perpendicularRectanglesOffset(_ r1: Rect, _ r2: Rect) throws -> Double {
    var out: Double = 0
    try checked { detailP in
        withUnsafePointer(to: r1.c) { r1P in
            withUnsafePointer(to: r2.c) { r2P in
                rm_viewfactor_perpendicular_rectangles_offset(r1P, r2P, &out, detailP)
            }
        }
    }
    return out
}

/// Calls the C function `perpendicular_rectangles_offset_f32`.
public func perpendicularRectanglesOffset(_ r1: RectF32, _ r2: RectF32) throws -> Float {
    var out: Float = 0
    try checked { detailP in
        withUnsafePointer(to: r1.c) { r1P in
            withUnsafePointer(to: r2.c) { r2P in
                rm_viewfactor_perpendicular_rectangles_offset_f32(r1P, r2P, &out, detailP)
            }
        }
    }
    return out
}

/// Calls the C function `perpendicular_rectangles_offset_f32_u`.
public func perpendicularRectanglesOffset(_ r1: RectMeasuredF32, _ r2: RectMeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    try checked { detailP in
        withUnsafePointer(to: r1.c) { r1P in
            withUnsafePointer(to: r2.c) { r2P in
                rm_viewfactor_perpendicular_rectangles_offset_f32_u(r1P, r2P, &out, detailP)
            }
        }
    }
    return MeasuredResultF32(out)
}

/// Calls the C function `perpendicular_rectangles_offset_propagate`.
public func perpendicularRectanglesOffsetPropagate(_ value: [Double], _ stdDev: [Double], corr: [Double]? = nil) throws -> PropagatedResult {
    try requireLength(stdDev.count, value.count, "stdDev", 1)
    if let corr { try requireLength(corr.count, value.count * value.count, "corr", 2) }
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: value.count)
    try checked { detailP in
        value.withUnsafeBufferPointer { valueP in
            stdDev.withUnsafeBufferPointer { stdDevP in
                gradient.withUnsafeMutableBufferPointer { gradientP in
                    withOptionalBuffer(corr) { corrP in
                        rm_viewfactor_perpendicular_rectangles_offset_propagate(valueP.baseAddress, stdDevP.baseAddress, corrP, &outValue, &outStdDev, &outNote, gradientP.baseAddress, detailP)
                    }
                }
            }
        }
    }
    return PropagatedResult(value: outValue, stdDev: outStdDev, note: outNote, gradient: gradient)
}

/// Calls the C function `perpendicular_rectangles_offset_propagate_f32`.
public func perpendicularRectanglesOffsetPropagate(_ value: [Float], _ stdDev: [Float], corr: [Float]? = nil) throws -> PropagatedResultF32 {
    try requireLength(stdDev.count, value.count, "stdDev", 1)
    if let corr { try requireLength(corr.count, value.count * value.count, "corr", 2) }
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: value.count)
    try checked { detailP in
        value.withUnsafeBufferPointer { valueP in
            stdDev.withUnsafeBufferPointer { stdDevP in
                gradient.withUnsafeMutableBufferPointer { gradientP in
                    withOptionalBuffer(corr) { corrP in
                        rm_viewfactor_perpendicular_rectangles_offset_propagate_f32(valueP.baseAddress, stdDevP.baseAddress, corrP, &outValue, &outStdDev, &outNote, gradientP.baseAddress, detailP)
                    }
                }
            }
        }
    }
    return PropagatedResultF32(value: outValue, stdDev: outStdDev, note: outNote, gradient: gradient)
}

/// Calls the C function `perpendicular_rectangles_offset_u`.
public func perpendicularRectanglesOffset(_ r1: RectMeasured, _ r2: RectMeasured) throws -> MeasuredResult {
    var out = rm_measured_out()
    try checked { detailP in
        withUnsafePointer(to: r1.c) { r1P in
            withUnsafePointer(to: r2.c) { r2P in
                rm_viewfactor_perpendicular_rectangles_offset_u(r1P, r2P, &out, detailP)
            }
        }
    }
    return MeasuredResult(out)
}

/// Calls the C function `perpendicular_rectangles_propagate`.
public func perpendicularRectanglesPropagate(_ value: [Double], _ stdDev: [Double], corr: [Double]? = nil) throws -> PropagatedResult {
    try requireLength(stdDev.count, value.count, "stdDev", 1)
    if let corr { try requireLength(corr.count, value.count * value.count, "corr", 2) }
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: value.count)
    try checked { detailP in
        value.withUnsafeBufferPointer { valueP in
            stdDev.withUnsafeBufferPointer { stdDevP in
                gradient.withUnsafeMutableBufferPointer { gradientP in
                    withOptionalBuffer(corr) { corrP in
                        rm_viewfactor_perpendicular_rectangles_propagate(valueP.baseAddress, stdDevP.baseAddress, corrP, &outValue, &outStdDev, &outNote, gradientP.baseAddress, detailP)
                    }
                }
            }
        }
    }
    return PropagatedResult(value: outValue, stdDev: outStdDev, note: outNote, gradient: gradient)
}

/// Calls the C function `perpendicular_rectangles_propagate_f32`.
public func perpendicularRectanglesPropagate(_ value: [Float], _ stdDev: [Float], corr: [Float]? = nil) throws -> PropagatedResultF32 {
    try requireLength(stdDev.count, value.count, "stdDev", 1)
    if let corr { try requireLength(corr.count, value.count * value.count, "corr", 2) }
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: value.count)
    try checked { detailP in
        value.withUnsafeBufferPointer { valueP in
            stdDev.withUnsafeBufferPointer { stdDevP in
                gradient.withUnsafeMutableBufferPointer { gradientP in
                    withOptionalBuffer(corr) { corrP in
                        rm_viewfactor_perpendicular_rectangles_propagate_f32(valueP.baseAddress, stdDevP.baseAddress, corrP, &outValue, &outStdDev, &outNote, gradientP.baseAddress, detailP)
                    }
                }
            }
        }
    }
    return PropagatedResultF32(value: outValue, stdDev: outStdDev, note: outNote, gradient: gradient)
}

/// Calls the C function `perpendicular_rectangles_u`.
public func perpendicularRectangles(_ w: Measured, _ h: Measured, _ l: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    try checked { detailP in
        rm_viewfactor_perpendicular_rectangles_u(w.c, h.c, l.c, &out, detailP)
    }
    return MeasuredResult(out)
}

/// Calls the C function `plane_to_tube_row`.
public func planeToTubeRow(_ d: Double, _ s: Double) throws -> Double {
    var out: Double = 0
    try checked { detailP in
        rm_viewfactor_plane_to_tube_row(d, s, &out, detailP)
    }
    return out
}

/// Calls the C function `plane_to_tube_row_f32`.
public func planeToTubeRow(_ d: Float, _ s: Float) throws -> Float {
    var out: Float = 0
    try checked { detailP in
        rm_viewfactor_plane_to_tube_row_f32(d, s, &out, detailP)
    }
    return out
}

/// Calls the C function `plane_to_tube_row_f32_u`.
public func planeToTubeRow(_ d: MeasuredF32, _ s: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    try checked { detailP in
        rm_viewfactor_plane_to_tube_row_f32_u(d.c, s.c, &out, detailP)
    }
    return MeasuredResultF32(out)
}

/// Calls the C function `plane_to_tube_row_propagate`.
public func planeToTubeRowPropagate(_ value: [Double], _ stdDev: [Double], corr: [Double]? = nil) throws -> PropagatedResult {
    try requireLength(stdDev.count, value.count, "stdDev", 1)
    if let corr { try requireLength(corr.count, value.count * value.count, "corr", 2) }
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: value.count)
    try checked { detailP in
        value.withUnsafeBufferPointer { valueP in
            stdDev.withUnsafeBufferPointer { stdDevP in
                gradient.withUnsafeMutableBufferPointer { gradientP in
                    withOptionalBuffer(corr) { corrP in
                        rm_viewfactor_plane_to_tube_row_propagate(valueP.baseAddress, stdDevP.baseAddress, corrP, &outValue, &outStdDev, &outNote, gradientP.baseAddress, detailP)
                    }
                }
            }
        }
    }
    return PropagatedResult(value: outValue, stdDev: outStdDev, note: outNote, gradient: gradient)
}

/// Calls the C function `plane_to_tube_row_propagate_f32`.
public func planeToTubeRowPropagate(_ value: [Float], _ stdDev: [Float], corr: [Float]? = nil) throws -> PropagatedResultF32 {
    try requireLength(stdDev.count, value.count, "stdDev", 1)
    if let corr { try requireLength(corr.count, value.count * value.count, "corr", 2) }
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: value.count)
    try checked { detailP in
        value.withUnsafeBufferPointer { valueP in
            stdDev.withUnsafeBufferPointer { stdDevP in
                gradient.withUnsafeMutableBufferPointer { gradientP in
                    withOptionalBuffer(corr) { corrP in
                        rm_viewfactor_plane_to_tube_row_propagate_f32(valueP.baseAddress, stdDevP.baseAddress, corrP, &outValue, &outStdDev, &outNote, gradientP.baseAddress, detailP)
                    }
                }
            }
        }
    }
    return PropagatedResultF32(value: outValue, stdDev: outStdDev, note: outNote, gradient: gradient)
}

/// Calls the C function `plane_to_tube_row_u`.
public func planeToTubeRow(_ d: Measured, _ s: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    try checked { detailP in
        rm_viewfactor_plane_to_tube_row_u(d.c, s.c, &out, detailP)
    }
    return MeasuredResult(out)
}

/// Calls the C function `reciprocity`.
public func reciprocity(_ f12: Double, _ a1: Double, _ a2: Double) throws -> Double {
    var out: Double = 0
    try checked { detailP in
        rm_viewfactor_reciprocity(f12, a1, a2, &out, detailP)
    }
    return out
}

/// Calls the C function `reciprocity_f32`.
public func reciprocity(_ f12: Float, _ a1: Float, _ a2: Float) throws -> Float {
    var out: Float = 0
    try checked { detailP in
        rm_viewfactor_reciprocity_f32(f12, a1, a2, &out, detailP)
    }
    return out
}

/// Calls the C function `reciprocity_f32_u`.
public func reciprocity(_ f12: MeasuredF32, _ a1: MeasuredF32, _ a2: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    try checked { detailP in
        rm_viewfactor_reciprocity_f32_u(f12.c, a1.c, a2.c, &out, detailP)
    }
    return MeasuredResultF32(out)
}

/// Calls the C function `reciprocity_propagate`.
public func reciprocityPropagate(_ value: [Double], _ stdDev: [Double], corr: [Double]? = nil) throws -> PropagatedResult {
    try requireLength(stdDev.count, value.count, "stdDev", 1)
    if let corr { try requireLength(corr.count, value.count * value.count, "corr", 2) }
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: value.count)
    try checked { detailP in
        value.withUnsafeBufferPointer { valueP in
            stdDev.withUnsafeBufferPointer { stdDevP in
                gradient.withUnsafeMutableBufferPointer { gradientP in
                    withOptionalBuffer(corr) { corrP in
                        rm_viewfactor_reciprocity_propagate(valueP.baseAddress, stdDevP.baseAddress, corrP, &outValue, &outStdDev, &outNote, gradientP.baseAddress, detailP)
                    }
                }
            }
        }
    }
    return PropagatedResult(value: outValue, stdDev: outStdDev, note: outNote, gradient: gradient)
}

/// Calls the C function `reciprocity_propagate_f32`.
public func reciprocityPropagate(_ value: [Float], _ stdDev: [Float], corr: [Float]? = nil) throws -> PropagatedResultF32 {
    try requireLength(stdDev.count, value.count, "stdDev", 1)
    if let corr { try requireLength(corr.count, value.count * value.count, "corr", 2) }
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: value.count)
    try checked { detailP in
        value.withUnsafeBufferPointer { valueP in
            stdDev.withUnsafeBufferPointer { stdDevP in
                gradient.withUnsafeMutableBufferPointer { gradientP in
                    withOptionalBuffer(corr) { corrP in
                        rm_viewfactor_reciprocity_propagate_f32(valueP.baseAddress, stdDevP.baseAddress, corrP, &outValue, &outStdDev, &outNote, gradientP.baseAddress, detailP)
                    }
                }
            }
        }
    }
    return PropagatedResultF32(value: outValue, stdDev: outStdDev, note: outNote, gradient: gradient)
}

/// Calls the C function `reciprocity_u`.
public func reciprocity(_ f12: Measured, _ a1: Measured, _ a2: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    try checked { detailP in
        rm_viewfactor_reciprocity_u(f12.c, a1.c, a2.c, &out, detailP)
    }
    return MeasuredResult(out)
}

/// Calls the C function `reradiating_exchange`.
public func reradiatingExchange(_ e1: Double, _ e2: Double, _ a1: Double, _ a2: Double, _ f12: Double) throws -> Double {
    var out: Double = 0
    try checked { detailP in
        rm_viewfactor_reradiating_exchange(e1, e2, a1, a2, f12, &out, detailP)
    }
    return out
}

/// Calls the C function `reradiating_exchange_f32`.
public func reradiatingExchange(_ e1: Float, _ e2: Float, _ a1: Float, _ a2: Float, _ f12: Float) throws -> Float {
    var out: Float = 0
    try checked { detailP in
        rm_viewfactor_reradiating_exchange_f32(e1, e2, a1, a2, f12, &out, detailP)
    }
    return out
}

/// Calls the C function `reradiating_exchange_f32_u`.
public func reradiatingExchange(_ e1: MeasuredF32, _ e2: MeasuredF32, _ a1: MeasuredF32, _ a2: MeasuredF32, _ f12: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    try checked { detailP in
        rm_viewfactor_reradiating_exchange_f32_u(e1.c, e2.c, a1.c, a2.c, f12.c, &out, detailP)
    }
    return MeasuredResultF32(out)
}

/// Calls the C function `reradiating_exchange_propagate`.
public func reradiatingExchangePropagate(_ value: [Double], _ stdDev: [Double], corr: [Double]? = nil) throws -> PropagatedResult {
    try requireLength(stdDev.count, value.count, "stdDev", 1)
    if let corr { try requireLength(corr.count, value.count * value.count, "corr", 2) }
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: value.count)
    try checked { detailP in
        value.withUnsafeBufferPointer { valueP in
            stdDev.withUnsafeBufferPointer { stdDevP in
                gradient.withUnsafeMutableBufferPointer { gradientP in
                    withOptionalBuffer(corr) { corrP in
                        rm_viewfactor_reradiating_exchange_propagate(valueP.baseAddress, stdDevP.baseAddress, corrP, &outValue, &outStdDev, &outNote, gradientP.baseAddress, detailP)
                    }
                }
            }
        }
    }
    return PropagatedResult(value: outValue, stdDev: outStdDev, note: outNote, gradient: gradient)
}

/// Calls the C function `reradiating_exchange_propagate_f32`.
public func reradiatingExchangePropagate(_ value: [Float], _ stdDev: [Float], corr: [Float]? = nil) throws -> PropagatedResultF32 {
    try requireLength(stdDev.count, value.count, "stdDev", 1)
    if let corr { try requireLength(corr.count, value.count * value.count, "corr", 2) }
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: value.count)
    try checked { detailP in
        value.withUnsafeBufferPointer { valueP in
            stdDev.withUnsafeBufferPointer { stdDevP in
                gradient.withUnsafeMutableBufferPointer { gradientP in
                    withOptionalBuffer(corr) { corrP in
                        rm_viewfactor_reradiating_exchange_propagate_f32(valueP.baseAddress, stdDevP.baseAddress, corrP, &outValue, &outStdDev, &outNote, gradientP.baseAddress, detailP)
                    }
                }
            }
        }
    }
    return PropagatedResultF32(value: outValue, stdDev: outStdDev, note: outNote, gradient: gradient)
}

/// Calls the C function `reradiating_exchange_u`.
public func reradiatingExchange(_ e1: Measured, _ e2: Measured, _ a1: Measured, _ a2: Measured, _ f12: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    try checked { detailP in
        rm_viewfactor_reradiating_exchange_u(e1.c, e2.c, a1.c, a2.c, f12.c, &out, detailP)
    }
    return MeasuredResult(out)
}

/// Calls the C function `shielded_plates_exchange`.
public func shieldedPlatesExchange(_ e1: Double, _ e2: Double, _ eShield: Double, _ shields: UInt32) throws -> Double {
    var out: Double = 0
    try checked { detailP in
        rm_viewfactor_shielded_plates_exchange(e1, e2, eShield, shields, &out, detailP)
    }
    return out
}

/// Calls the C function `shielded_plates_exchange_f32`.
public func shieldedPlatesExchange(_ e1: Float, _ e2: Float, _ eShield: Float, _ shields: UInt32) throws -> Float {
    var out: Float = 0
    try checked { detailP in
        rm_viewfactor_shielded_plates_exchange_f32(e1, e2, eShield, shields, &out, detailP)
    }
    return out
}

/// Calls the C function `shielded_plates_exchange_f32_u`.
public func shieldedPlatesExchange(_ e1: MeasuredF32, _ e2: MeasuredF32, _ eShield: MeasuredF32, _ shields: UInt32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    try checked { detailP in
        rm_viewfactor_shielded_plates_exchange_f32_u(e1.c, e2.c, eShield.c, shields, &out, detailP)
    }
    return MeasuredResultF32(out)
}

/// Calls the C function `shielded_plates_exchange_propagate`.
public func shieldedPlatesExchangePropagate(_ value: [Double], _ stdDev: [Double], _ shields: UInt32, corr: [Double]? = nil) throws -> PropagatedResult {
    try requireLength(stdDev.count, value.count, "stdDev", 1)
    if let corr { try requireLength(corr.count, value.count * value.count, "corr", 2) }
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: value.count)
    try checked { detailP in
        value.withUnsafeBufferPointer { valueP in
            stdDev.withUnsafeBufferPointer { stdDevP in
                gradient.withUnsafeMutableBufferPointer { gradientP in
                    withOptionalBuffer(corr) { corrP in
                        rm_viewfactor_shielded_plates_exchange_propagate(valueP.baseAddress, stdDevP.baseAddress, corrP, shields, &outValue, &outStdDev, &outNote, gradientP.baseAddress, detailP)
                    }
                }
            }
        }
    }
    return PropagatedResult(value: outValue, stdDev: outStdDev, note: outNote, gradient: gradient)
}

/// Calls the C function `shielded_plates_exchange_propagate_f32`.
public func shieldedPlatesExchangePropagate(_ value: [Float], _ stdDev: [Float], _ shields: UInt32, corr: [Float]? = nil) throws -> PropagatedResultF32 {
    try requireLength(stdDev.count, value.count, "stdDev", 1)
    if let corr { try requireLength(corr.count, value.count * value.count, "corr", 2) }
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: value.count)
    try checked { detailP in
        value.withUnsafeBufferPointer { valueP in
            stdDev.withUnsafeBufferPointer { stdDevP in
                gradient.withUnsafeMutableBufferPointer { gradientP in
                    withOptionalBuffer(corr) { corrP in
                        rm_viewfactor_shielded_plates_exchange_propagate_f32(valueP.baseAddress, stdDevP.baseAddress, corrP, shields, &outValue, &outStdDev, &outNote, gradientP.baseAddress, detailP)
                    }
                }
            }
        }
    }
    return PropagatedResultF32(value: outValue, stdDev: outStdDev, note: outNote, gradient: gradient)
}

/// Calls the C function `shielded_plates_exchange_u`.
public func shieldedPlatesExchange(_ e1: Measured, _ e2: Measured, _ eShield: Measured, _ shields: UInt32) throws -> MeasuredResult {
    var out = rm_measured_out()
    try checked { detailP in
        rm_viewfactor_shielded_plates_exchange_u(e1.c, e2.c, eShield.c, shields, &out, detailP)
    }
    return MeasuredResult(out)
}

/// Calls the C function `sphere_to_coaxial_annulus`.
public func sphereToCoaxialAnnulus(_ rInner: Double, _ rOuter: Double, _ h: Double) throws -> Double {
    var out: Double = 0
    try checked { detailP in
        rm_viewfactor_sphere_to_coaxial_annulus(rInner, rOuter, h, &out, detailP)
    }
    return out
}

/// Calls the C function `sphere_to_coaxial_annulus_f32`.
public func sphereToCoaxialAnnulus(_ rInner: Float, _ rOuter: Float, _ h: Float) throws -> Float {
    var out: Float = 0
    try checked { detailP in
        rm_viewfactor_sphere_to_coaxial_annulus_f32(rInner, rOuter, h, &out, detailP)
    }
    return out
}

/// Calls the C function `sphere_to_coaxial_annulus_f32_u`.
public func sphereToCoaxialAnnulus(_ rInner: MeasuredF32, _ rOuter: MeasuredF32, _ h: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    try checked { detailP in
        rm_viewfactor_sphere_to_coaxial_annulus_f32_u(rInner.c, rOuter.c, h.c, &out, detailP)
    }
    return MeasuredResultF32(out)
}

/// Calls the C function `sphere_to_coaxial_annulus_propagate`.
public func sphereToCoaxialAnnulusPropagate(_ value: [Double], _ stdDev: [Double], corr: [Double]? = nil) throws -> PropagatedResult {
    try requireLength(stdDev.count, value.count, "stdDev", 1)
    if let corr { try requireLength(corr.count, value.count * value.count, "corr", 2) }
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: value.count)
    try checked { detailP in
        value.withUnsafeBufferPointer { valueP in
            stdDev.withUnsafeBufferPointer { stdDevP in
                gradient.withUnsafeMutableBufferPointer { gradientP in
                    withOptionalBuffer(corr) { corrP in
                        rm_viewfactor_sphere_to_coaxial_annulus_propagate(valueP.baseAddress, stdDevP.baseAddress, corrP, &outValue, &outStdDev, &outNote, gradientP.baseAddress, detailP)
                    }
                }
            }
        }
    }
    return PropagatedResult(value: outValue, stdDev: outStdDev, note: outNote, gradient: gradient)
}

/// Calls the C function `sphere_to_coaxial_annulus_propagate_f32`.
public func sphereToCoaxialAnnulusPropagate(_ value: [Float], _ stdDev: [Float], corr: [Float]? = nil) throws -> PropagatedResultF32 {
    try requireLength(stdDev.count, value.count, "stdDev", 1)
    if let corr { try requireLength(corr.count, value.count * value.count, "corr", 2) }
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: value.count)
    try checked { detailP in
        value.withUnsafeBufferPointer { valueP in
            stdDev.withUnsafeBufferPointer { stdDevP in
                gradient.withUnsafeMutableBufferPointer { gradientP in
                    withOptionalBuffer(corr) { corrP in
                        rm_viewfactor_sphere_to_coaxial_annulus_propagate_f32(valueP.baseAddress, stdDevP.baseAddress, corrP, &outValue, &outStdDev, &outNote, gradientP.baseAddress, detailP)
                    }
                }
            }
        }
    }
    return PropagatedResultF32(value: outValue, stdDev: outStdDev, note: outNote, gradient: gradient)
}

/// Calls the C function `sphere_to_coaxial_annulus_u`.
public func sphereToCoaxialAnnulus(_ rInner: Measured, _ rOuter: Measured, _ h: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    try checked { detailP in
        rm_viewfactor_sphere_to_coaxial_annulus_u(rInner.c, rOuter.c, h.c, &out, detailP)
    }
    return MeasuredResult(out)
}

/// Calls the C function `sphere_to_coaxial_disk`.
public func sphereToCoaxialDisk(_ r: Double, _ h: Double) throws -> Double {
    var out: Double = 0
    try checked { detailP in
        rm_viewfactor_sphere_to_coaxial_disk(r, h, &out, detailP)
    }
    return out
}

/// Calls the C function `sphere_to_coaxial_disk_f32`.
public func sphereToCoaxialDisk(_ r: Float, _ h: Float) throws -> Float {
    var out: Float = 0
    try checked { detailP in
        rm_viewfactor_sphere_to_coaxial_disk_f32(r, h, &out, detailP)
    }
    return out
}

/// Calls the C function `sphere_to_coaxial_disk_f32_u`.
public func sphereToCoaxialDisk(_ r: MeasuredF32, _ h: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    try checked { detailP in
        rm_viewfactor_sphere_to_coaxial_disk_f32_u(r.c, h.c, &out, detailP)
    }
    return MeasuredResultF32(out)
}

/// Calls the C function `sphere_to_coaxial_disk_propagate`.
public func sphereToCoaxialDiskPropagate(_ value: [Double], _ stdDev: [Double], corr: [Double]? = nil) throws -> PropagatedResult {
    try requireLength(stdDev.count, value.count, "stdDev", 1)
    if let corr { try requireLength(corr.count, value.count * value.count, "corr", 2) }
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: value.count)
    try checked { detailP in
        value.withUnsafeBufferPointer { valueP in
            stdDev.withUnsafeBufferPointer { stdDevP in
                gradient.withUnsafeMutableBufferPointer { gradientP in
                    withOptionalBuffer(corr) { corrP in
                        rm_viewfactor_sphere_to_coaxial_disk_propagate(valueP.baseAddress, stdDevP.baseAddress, corrP, &outValue, &outStdDev, &outNote, gradientP.baseAddress, detailP)
                    }
                }
            }
        }
    }
    return PropagatedResult(value: outValue, stdDev: outStdDev, note: outNote, gradient: gradient)
}

/// Calls the C function `sphere_to_coaxial_disk_propagate_f32`.
public func sphereToCoaxialDiskPropagate(_ value: [Float], _ stdDev: [Float], corr: [Float]? = nil) throws -> PropagatedResultF32 {
    try requireLength(stdDev.count, value.count, "stdDev", 1)
    if let corr { try requireLength(corr.count, value.count * value.count, "corr", 2) }
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: value.count)
    try checked { detailP in
        value.withUnsafeBufferPointer { valueP in
            stdDev.withUnsafeBufferPointer { stdDevP in
                gradient.withUnsafeMutableBufferPointer { gradientP in
                    withOptionalBuffer(corr) { corrP in
                        rm_viewfactor_sphere_to_coaxial_disk_propagate_f32(valueP.baseAddress, stdDevP.baseAddress, corrP, &outValue, &outStdDev, &outNote, gradientP.baseAddress, detailP)
                    }
                }
            }
        }
    }
    return PropagatedResultF32(value: outValue, stdDev: outStdDev, note: outNote, gradient: gradient)
}

/// Calls the C function `sphere_to_coaxial_disk_u`.
public func sphereToCoaxialDisk(_ r: Measured, _ h: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    try checked { detailP in
        rm_viewfactor_sphere_to_coaxial_disk_u(r.c, h.c, &out, detailP)
    }
    return MeasuredResult(out)
}

/// Calls the C function `sphere_to_parallel_rectangle_offset`.
public func sphereToParallelRectangleOffset(_ x0: Double, _ x1: Double, _ y0: Double, _ y1: Double, _ h: Double) throws -> Double {
    var out: Double = 0
    try checked { detailP in
        rm_viewfactor_sphere_to_parallel_rectangle_offset(x0, x1, y0, y1, h, &out, detailP)
    }
    return out
}

/// Calls the C function `sphere_to_parallel_rectangle_offset_f32`.
public func sphereToParallelRectangleOffset(_ x0: Float, _ x1: Float, _ y0: Float, _ y1: Float, _ h: Float) throws -> Float {
    var out: Float = 0
    try checked { detailP in
        rm_viewfactor_sphere_to_parallel_rectangle_offset_f32(x0, x1, y0, y1, h, &out, detailP)
    }
    return out
}

/// Calls the C function `sphere_to_parallel_rectangle_offset_f32_u`.
public func sphereToParallelRectangleOffset(_ x0: MeasuredF32, _ x1: MeasuredF32, _ y0: MeasuredF32, _ y1: MeasuredF32, _ h: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    try checked { detailP in
        rm_viewfactor_sphere_to_parallel_rectangle_offset_f32_u(x0.c, x1.c, y0.c, y1.c, h.c, &out, detailP)
    }
    return MeasuredResultF32(out)
}

/// Calls the C function `sphere_to_parallel_rectangle_offset_propagate`.
public func sphereToParallelRectangleOffsetPropagate(_ value: [Double], _ stdDev: [Double], corr: [Double]? = nil) throws -> PropagatedResult {
    try requireLength(stdDev.count, value.count, "stdDev", 1)
    if let corr { try requireLength(corr.count, value.count * value.count, "corr", 2) }
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: value.count)
    try checked { detailP in
        value.withUnsafeBufferPointer { valueP in
            stdDev.withUnsafeBufferPointer { stdDevP in
                gradient.withUnsafeMutableBufferPointer { gradientP in
                    withOptionalBuffer(corr) { corrP in
                        rm_viewfactor_sphere_to_parallel_rectangle_offset_propagate(valueP.baseAddress, stdDevP.baseAddress, corrP, &outValue, &outStdDev, &outNote, gradientP.baseAddress, detailP)
                    }
                }
            }
        }
    }
    return PropagatedResult(value: outValue, stdDev: outStdDev, note: outNote, gradient: gradient)
}

/// Calls the C function `sphere_to_parallel_rectangle_offset_propagate_f32`.
public func sphereToParallelRectangleOffsetPropagate(_ value: [Float], _ stdDev: [Float], corr: [Float]? = nil) throws -> PropagatedResultF32 {
    try requireLength(stdDev.count, value.count, "stdDev", 1)
    if let corr { try requireLength(corr.count, value.count * value.count, "corr", 2) }
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: value.count)
    try checked { detailP in
        value.withUnsafeBufferPointer { valueP in
            stdDev.withUnsafeBufferPointer { stdDevP in
                gradient.withUnsafeMutableBufferPointer { gradientP in
                    withOptionalBuffer(corr) { corrP in
                        rm_viewfactor_sphere_to_parallel_rectangle_offset_propagate_f32(valueP.baseAddress, stdDevP.baseAddress, corrP, &outValue, &outStdDev, &outNote, gradientP.baseAddress, detailP)
                    }
                }
            }
        }
    }
    return PropagatedResultF32(value: outValue, stdDev: outStdDev, note: outNote, gradient: gradient)
}

/// Calls the C function `sphere_to_parallel_rectangle_offset_u`.
public func sphereToParallelRectangleOffset(_ x0: Measured, _ x1: Measured, _ y0: Measured, _ y1: Measured, _ h: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    try checked { detailP in
        rm_viewfactor_sphere_to_parallel_rectangle_offset_u(x0.c, x1.c, y0.c, y1.c, h.c, &out, detailP)
    }
    return MeasuredResult(out)
}

/// Calls the C function `sphere_to_rectangle_corner`.
public func sphereToRectangleCorner(_ a: Double, _ b: Double, _ h: Double) throws -> Double {
    var out: Double = 0
    try checked { detailP in
        rm_viewfactor_sphere_to_rectangle_corner(a, b, h, &out, detailP)
    }
    return out
}

/// Calls the C function `sphere_to_rectangle_corner_f32`.
public func sphereToRectangleCorner(_ a: Float, _ b: Float, _ h: Float) throws -> Float {
    var out: Float = 0
    try checked { detailP in
        rm_viewfactor_sphere_to_rectangle_corner_f32(a, b, h, &out, detailP)
    }
    return out
}

/// Calls the C function `sphere_to_rectangle_corner_f32_u`.
public func sphereToRectangleCorner(_ a: MeasuredF32, _ b: MeasuredF32, _ h: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    try checked { detailP in
        rm_viewfactor_sphere_to_rectangle_corner_f32_u(a.c, b.c, h.c, &out, detailP)
    }
    return MeasuredResultF32(out)
}

/// Calls the C function `sphere_to_rectangle_corner_propagate`.
public func sphereToRectangleCornerPropagate(_ value: [Double], _ stdDev: [Double], corr: [Double]? = nil) throws -> PropagatedResult {
    try requireLength(stdDev.count, value.count, "stdDev", 1)
    if let corr { try requireLength(corr.count, value.count * value.count, "corr", 2) }
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: value.count)
    try checked { detailP in
        value.withUnsafeBufferPointer { valueP in
            stdDev.withUnsafeBufferPointer { stdDevP in
                gradient.withUnsafeMutableBufferPointer { gradientP in
                    withOptionalBuffer(corr) { corrP in
                        rm_viewfactor_sphere_to_rectangle_corner_propagate(valueP.baseAddress, stdDevP.baseAddress, corrP, &outValue, &outStdDev, &outNote, gradientP.baseAddress, detailP)
                    }
                }
            }
        }
    }
    return PropagatedResult(value: outValue, stdDev: outStdDev, note: outNote, gradient: gradient)
}

/// Calls the C function `sphere_to_rectangle_corner_propagate_f32`.
public func sphereToRectangleCornerPropagate(_ value: [Float], _ stdDev: [Float], corr: [Float]? = nil) throws -> PropagatedResultF32 {
    try requireLength(stdDev.count, value.count, "stdDev", 1)
    if let corr { try requireLength(corr.count, value.count * value.count, "corr", 2) }
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: value.count)
    try checked { detailP in
        value.withUnsafeBufferPointer { valueP in
            stdDev.withUnsafeBufferPointer { stdDevP in
                gradient.withUnsafeMutableBufferPointer { gradientP in
                    withOptionalBuffer(corr) { corrP in
                        rm_viewfactor_sphere_to_rectangle_corner_propagate_f32(valueP.baseAddress, stdDevP.baseAddress, corrP, &outValue, &outStdDev, &outNote, gradientP.baseAddress, detailP)
                    }
                }
            }
        }
    }
    return PropagatedResultF32(value: outValue, stdDev: outStdDev, note: outNote, gradient: gradient)
}

/// Calls the C function `sphere_to_rectangle_corner_u`.
public func sphereToRectangleCorner(_ a: Measured, _ b: Measured, _ h: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    try checked { detailP in
        rm_viewfactor_sphere_to_rectangle_corner_u(a.c, b.c, h.c, &out, detailP)
    }
    return MeasuredResult(out)
}

/// Calls the C function `sphere_to_triangle`.
public func sphereToTriangle(_ p0: [Double], _ p1: [Double], _ p2: [Double]) throws -> Double {
    try requireLength(p0.count, 3, "p0", 0)
    try requireLength(p1.count, 3, "p1", 1)
    try requireLength(p2.count, 3, "p2", 2)
    var out: Double = 0
    try checked { detailP in
        p0.withUnsafeBufferPointer { p0P in
            p1.withUnsafeBufferPointer { p1P in
                p2.withUnsafeBufferPointer { p2P in
                    rm_viewfactor_sphere_to_triangle(p0P.baseAddress, p1P.baseAddress, p2P.baseAddress, &out, detailP)
                }
            }
        }
    }
    return out
}

/// Calls the C function `sphere_to_triangle_f32`.
public func sphereToTriangle(_ p0: [Float], _ p1: [Float], _ p2: [Float]) throws -> Float {
    try requireLength(p0.count, 3, "p0", 0)
    try requireLength(p1.count, 3, "p1", 1)
    try requireLength(p2.count, 3, "p2", 2)
    var out: Float = 0
    try checked { detailP in
        p0.withUnsafeBufferPointer { p0P in
            p1.withUnsafeBufferPointer { p1P in
                p2.withUnsafeBufferPointer { p2P in
                    rm_viewfactor_sphere_to_triangle_f32(p0P.baseAddress, p1P.baseAddress, p2P.baseAddress, &out, detailP)
                }
            }
        }
    }
    return out
}

/// Calls the C function `strip_to_cylinder`.
public func stripToCylinder(_ r: Double, _ b1: Double, _ b2: Double, _ c: Double) throws -> Double {
    var out: Double = 0
    try checked { detailP in
        rm_viewfactor_strip_to_cylinder(r, b1, b2, c, &out, detailP)
    }
    return out
}

/// Calls the C function `strip_to_cylinder_f32`.
public func stripToCylinder(_ r: Float, _ b1: Float, _ b2: Float, _ c: Float) throws -> Float {
    var out: Float = 0
    try checked { detailP in
        rm_viewfactor_strip_to_cylinder_f32(r, b1, b2, c, &out, detailP)
    }
    return out
}

/// Calls the C function `strip_to_cylinder_f32_u`.
public func stripToCylinder(_ r: MeasuredF32, _ b1: MeasuredF32, _ b2: MeasuredF32, _ c: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    try checked { detailP in
        rm_viewfactor_strip_to_cylinder_f32_u(r.c, b1.c, b2.c, c.c, &out, detailP)
    }
    return MeasuredResultF32(out)
}

/// Calls the C function `strip_to_cylinder_propagate`.
public func stripToCylinderPropagate(_ value: [Double], _ stdDev: [Double], corr: [Double]? = nil) throws -> PropagatedResult {
    try requireLength(stdDev.count, value.count, "stdDev", 1)
    if let corr { try requireLength(corr.count, value.count * value.count, "corr", 2) }
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: value.count)
    try checked { detailP in
        value.withUnsafeBufferPointer { valueP in
            stdDev.withUnsafeBufferPointer { stdDevP in
                gradient.withUnsafeMutableBufferPointer { gradientP in
                    withOptionalBuffer(corr) { corrP in
                        rm_viewfactor_strip_to_cylinder_propagate(valueP.baseAddress, stdDevP.baseAddress, corrP, &outValue, &outStdDev, &outNote, gradientP.baseAddress, detailP)
                    }
                }
            }
        }
    }
    return PropagatedResult(value: outValue, stdDev: outStdDev, note: outNote, gradient: gradient)
}

/// Calls the C function `strip_to_cylinder_propagate_f32`.
public func stripToCylinderPropagate(_ value: [Float], _ stdDev: [Float], corr: [Float]? = nil) throws -> PropagatedResultF32 {
    try requireLength(stdDev.count, value.count, "stdDev", 1)
    if let corr { try requireLength(corr.count, value.count * value.count, "corr", 2) }
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: value.count)
    try checked { detailP in
        value.withUnsafeBufferPointer { valueP in
            stdDev.withUnsafeBufferPointer { stdDevP in
                gradient.withUnsafeMutableBufferPointer { gradientP in
                    withOptionalBuffer(corr) { corrP in
                        rm_viewfactor_strip_to_cylinder_propagate_f32(valueP.baseAddress, stdDevP.baseAddress, corrP, &outValue, &outStdDev, &outNote, gradientP.baseAddress, detailP)
                    }
                }
            }
        }
    }
    return PropagatedResultF32(value: outValue, stdDev: outStdDev, note: outNote, gradient: gradient)
}

/// Calls the C function `strip_to_cylinder_u`.
public func stripToCylinder(_ r: Measured, _ b1: Measured, _ b2: Measured, _ c: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    try checked { detailP in
        rm_viewfactor_strip_to_cylinder_u(r.c, b1.c, b2.c, c.c, &out, detailP)
    }
    return MeasuredResult(out)
}

/// Calls the C function `strips_common_edge`.
public func stripsCommonEdge(_ w1: Double, _ w2: Double, _ angle: Double) throws -> Double {
    var out: Double = 0
    try checked { detailP in
        rm_viewfactor_strips_common_edge(w1, w2, angle, &out, detailP)
    }
    return out
}

/// Calls the C function `strips_common_edge_f32`.
public func stripsCommonEdge(_ w1: Float, _ w2: Float, _ angle: Float) throws -> Float {
    var out: Float = 0
    try checked { detailP in
        rm_viewfactor_strips_common_edge_f32(w1, w2, angle, &out, detailP)
    }
    return out
}

/// Calls the C function `strips_common_edge_f32_u`.
public func stripsCommonEdge(_ w1: MeasuredF32, _ w2: MeasuredF32, _ angle: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    try checked { detailP in
        rm_viewfactor_strips_common_edge_f32_u(w1.c, w2.c, angle.c, &out, detailP)
    }
    return MeasuredResultF32(out)
}

/// Calls the C function `strips_common_edge_propagate`.
public func stripsCommonEdgePropagate(_ value: [Double], _ stdDev: [Double], corr: [Double]? = nil) throws -> PropagatedResult {
    try requireLength(stdDev.count, value.count, "stdDev", 1)
    if let corr { try requireLength(corr.count, value.count * value.count, "corr", 2) }
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: value.count)
    try checked { detailP in
        value.withUnsafeBufferPointer { valueP in
            stdDev.withUnsafeBufferPointer { stdDevP in
                gradient.withUnsafeMutableBufferPointer { gradientP in
                    withOptionalBuffer(corr) { corrP in
                        rm_viewfactor_strips_common_edge_propagate(valueP.baseAddress, stdDevP.baseAddress, corrP, &outValue, &outStdDev, &outNote, gradientP.baseAddress, detailP)
                    }
                }
            }
        }
    }
    return PropagatedResult(value: outValue, stdDev: outStdDev, note: outNote, gradient: gradient)
}

/// Calls the C function `strips_common_edge_propagate_f32`.
public func stripsCommonEdgePropagate(_ value: [Float], _ stdDev: [Float], corr: [Float]? = nil) throws -> PropagatedResultF32 {
    try requireLength(stdDev.count, value.count, "stdDev", 1)
    if let corr { try requireLength(corr.count, value.count * value.count, "corr", 2) }
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: value.count)
    try checked { detailP in
        value.withUnsafeBufferPointer { valueP in
            stdDev.withUnsafeBufferPointer { stdDevP in
                gradient.withUnsafeMutableBufferPointer { gradientP in
                    withOptionalBuffer(corr) { corrP in
                        rm_viewfactor_strips_common_edge_propagate_f32(valueP.baseAddress, stdDevP.baseAddress, corrP, &outValue, &outStdDev, &outNote, gradientP.baseAddress, detailP)
                    }
                }
            }
        }
    }
    return PropagatedResultF32(value: outValue, stdDev: outStdDev, note: outNote, gradient: gradient)
}

/// Calls the C function `strips_common_edge_u`.
public func stripsCommonEdge(_ w1: Measured, _ w2: Measured, _ angle: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    try checked { detailP in
        rm_viewfactor_strips_common_edge_u(w1.c, w2.c, angle.c, &out, detailP)
    }
    return MeasuredResult(out)
}

/// Calls the C function `summation_remainder`.
public func summationRemainder(_ known: [Double]) throws -> Double {
    var out: Double = 0
    try checked { detailP in
        known.withUnsafeBufferPointer { knownP in
            rm_viewfactor_summation_remainder(knownP.baseAddress, knownP.count, &out, detailP)
        }
    }
    return out
}

/// Calls the C function `summation_remainder_f32`.
public func summationRemainder(_ known: [Float]) throws -> Float {
    var out: Float = 0
    try checked { detailP in
        known.withUnsafeBufferPointer { knownP in
            rm_viewfactor_summation_remainder_f32(knownP.baseAddress, knownP.count, &out, detailP)
        }
    }
    return out
}

/// Calls the C function `two_surface_exchange`.
public func twoSurfaceExchange(_ e1: Double, _ e2: Double, _ a1: Double, _ a2: Double, _ f12: Double) throws -> Double {
    var out: Double = 0
    try checked { detailP in
        rm_viewfactor_two_surface_exchange(e1, e2, a1, a2, f12, &out, detailP)
    }
    return out
}

/// Calls the C function `two_surface_exchange_f32`.
public func twoSurfaceExchange(_ e1: Float, _ e2: Float, _ a1: Float, _ a2: Float, _ f12: Float) throws -> Float {
    var out: Float = 0
    try checked { detailP in
        rm_viewfactor_two_surface_exchange_f32(e1, e2, a1, a2, f12, &out, detailP)
    }
    return out
}

/// Calls the C function `two_surface_exchange_f32_u`.
public func twoSurfaceExchange(_ e1: MeasuredF32, _ e2: MeasuredF32, _ a1: MeasuredF32, _ a2: MeasuredF32, _ f12: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    try checked { detailP in
        rm_viewfactor_two_surface_exchange_f32_u(e1.c, e2.c, a1.c, a2.c, f12.c, &out, detailP)
    }
    return MeasuredResultF32(out)
}

/// Calls the C function `two_surface_exchange_propagate`.
public func twoSurfaceExchangePropagate(_ value: [Double], _ stdDev: [Double], corr: [Double]? = nil) throws -> PropagatedResult {
    try requireLength(stdDev.count, value.count, "stdDev", 1)
    if let corr { try requireLength(corr.count, value.count * value.count, "corr", 2) }
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: value.count)
    try checked { detailP in
        value.withUnsafeBufferPointer { valueP in
            stdDev.withUnsafeBufferPointer { stdDevP in
                gradient.withUnsafeMutableBufferPointer { gradientP in
                    withOptionalBuffer(corr) { corrP in
                        rm_viewfactor_two_surface_exchange_propagate(valueP.baseAddress, stdDevP.baseAddress, corrP, &outValue, &outStdDev, &outNote, gradientP.baseAddress, detailP)
                    }
                }
            }
        }
    }
    return PropagatedResult(value: outValue, stdDev: outStdDev, note: outNote, gradient: gradient)
}

/// Calls the C function `two_surface_exchange_propagate_f32`.
public func twoSurfaceExchangePropagate(_ value: [Float], _ stdDev: [Float], corr: [Float]? = nil) throws -> PropagatedResultF32 {
    try requireLength(stdDev.count, value.count, "stdDev", 1)
    if let corr { try requireLength(corr.count, value.count * value.count, "corr", 2) }
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var gradient = [Float](repeating: 0, count: value.count)
    try checked { detailP in
        value.withUnsafeBufferPointer { valueP in
            stdDev.withUnsafeBufferPointer { stdDevP in
                gradient.withUnsafeMutableBufferPointer { gradientP in
                    withOptionalBuffer(corr) { corrP in
                        rm_viewfactor_two_surface_exchange_propagate_f32(valueP.baseAddress, stdDevP.baseAddress, corrP, &outValue, &outStdDev, &outNote, gradientP.baseAddress, detailP)
                    }
                }
            }
        }
    }
    return PropagatedResultF32(value: outValue, stdDev: outStdDev, note: outNote, gradient: gradient)
}

/// Calls the C function `two_surface_exchange_u`.
public func twoSurfaceExchange(_ e1: Measured, _ e2: Measured, _ a1: Measured, _ a2: Measured, _ f12: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    try checked { detailP in
        rm_viewfactor_two_surface_exchange_u(e1.c, e2.c, a1.c, a2.c, f12.c, &out, detailP)
    }
    return MeasuredResult(out)
}
