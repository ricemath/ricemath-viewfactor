// DO NOT EDIT: written by tools/gen_swift.py from the C headers.
// Change the generator, then run it again.

import CRiceMathViewfactor

/// A rectangle with the sides x0 to x1 and y0 to y1 (double precision).
public struct Rect: Sendable, Equatable {
    public var x0: Double
    public var x1: Double
    public var y0: Double
    public var y1: Double

    /// Makes a rectangle.
    public init(x0: Double, x1: Double, y0: Double, y1: Double) {
        self.x0 = x0
        self.x1 = x1
        self.y0 = y0
        self.y1 = y1
    }

    var c: rm_viewfactor_rect {
        rm_viewfactor_rect(x0: x0, x1: x1, y0: y0, y1: y1)
    }
}

/// One measured number: a value and its standard deviation (double precision).
public struct Measured: Sendable, Equatable {
    public var value: Double
    public var stdDev: Double

    /// Makes a measured number; the standard deviation 0 is an exact input.
    public init(_ value: Double, stdDev: Double = 0) {
        self.value = value
        self.stdDev = stdDev
    }

    var c: rm_measured {
        rm_measured(value: value, std_dev: stdDev)
    }
}

/// A rectangle whose sides are measured numbers (double precision).
public struct RectMeasured: Sendable, Equatable {
    public var x0: Measured
    public var x1: Measured
    public var y0: Measured
    public var y1: Measured

    /// Makes a rectangle of measured sides.
    public init(x0: Measured, x1: Measured, y0: Measured, y1: Measured) {
        self.x0 = x0
        self.x1 = x1
        self.y0 = y0
        self.y1 = y1
    }

    var c: rm_viewfactor_rect_measured {
        rm_viewfactor_rect_measured(x0: x0.c, x1: x1.c, y0: y0.c, y1: y1.c)
    }
}

/// The result of a call with measured inputs (double precision).
public struct MeasuredResult: Sendable, Equatable {
    /// The nominal result.
    public let value: Double
    /// The standard deviation of the result, in the unit of the result.
    public let stdDev: Double
    /// The note code; 0 when there is no note.
    public let noteCode: Int32
    /// The note as text, or nil when there is no note.
    public let note: String?

    init(_ out: rm_measured_out) {
        value = out.value
        stdDev = out.std_dev
        noteCode = out.note
        note = out.note == 0 ? nil : noteText(out.note)
    }
}

/// The result of a propagation call with a gradient (double precision).
public struct PropagatedResult: Sendable, Equatable {
    /// The nominal result.
    public let value: Double
    /// The standard deviation of the result, in the unit of the result.
    public let stdDev: Double
    /// The note code; 0 when there is no note.
    public let noteCode: Int32
    /// The note as text, or nil when there is no note.
    public let note: String?
    /// The partial derivatives of the result for each input.
    public let gradient: [Double]

    init(value: Double, stdDev: Double, note: Int32, gradient: [Double]) {
        self.value = value
        self.stdDev = stdDev
        self.noteCode = note
        self.note = note == 0 ? nil : noteText(note)
        self.gradient = gradient
    }
}

/// A rectangle with the sides x0 to x1 and y0 to y1 (float precision).
public struct RectF32: Sendable, Equatable {
    public var x0: Float
    public var x1: Float
    public var y0: Float
    public var y1: Float

    /// Makes a rectangle.
    public init(x0: Float, x1: Float, y0: Float, y1: Float) {
        self.x0 = x0
        self.x1 = x1
        self.y0 = y0
        self.y1 = y1
    }

    var c: rm_viewfactor_rect_f32 {
        rm_viewfactor_rect_f32(x0: x0, x1: x1, y0: y0, y1: y1)
    }
}

/// One measured number: a value and its standard deviation (float precision).
public struct MeasuredF32: Sendable, Equatable {
    public var value: Float
    public var stdDev: Float

    /// Makes a measured number; the standard deviation 0 is an exact input.
    public init(_ value: Float, stdDev: Float = 0) {
        self.value = value
        self.stdDev = stdDev
    }

    var c: rm_measured_f32 {
        rm_measured_f32(value: value, std_dev: stdDev)
    }
}

/// A rectangle whose sides are measured numbers (float precision).
public struct RectMeasuredF32: Sendable, Equatable {
    public var x0: MeasuredF32
    public var x1: MeasuredF32
    public var y0: MeasuredF32
    public var y1: MeasuredF32

    /// Makes a rectangle of measured sides.
    public init(x0: MeasuredF32, x1: MeasuredF32, y0: MeasuredF32, y1: MeasuredF32) {
        self.x0 = x0
        self.x1 = x1
        self.y0 = y0
        self.y1 = y1
    }

    var c: rm_viewfactor_rect_measured_f32 {
        rm_viewfactor_rect_measured_f32(x0: x0.c, x1: x1.c, y0: y0.c, y1: y1.c)
    }
}

/// The result of a call with measured inputs (float precision).
public struct MeasuredResultF32: Sendable, Equatable {
    /// The nominal result.
    public let value: Float
    /// The standard deviation of the result, in the unit of the result.
    public let stdDev: Float
    /// The note code; 0 when there is no note.
    public let noteCode: Int32
    /// The note as text, or nil when there is no note.
    public let note: String?

    init(_ out: rm_measured_out_f32) {
        value = out.value
        stdDev = out.std_dev
        noteCode = out.note
        note = out.note == 0 ? nil : noteText(out.note)
    }
}

/// The result of a propagation call with a gradient (float precision).
public struct PropagatedResultF32: Sendable, Equatable {
    /// The nominal result.
    public let value: Float
    /// The standard deviation of the result, in the unit of the result.
    public let stdDev: Float
    /// The note code; 0 when there is no note.
    public let noteCode: Int32
    /// The note as text, or nil when there is no note.
    public let note: String?
    /// The partial derivatives of the result for each input.
    public let gradient: [Float]

    init(value: Float, stdDev: Float, note: Int32, gradient: [Float]) {
        self.value = value
        self.stdDev = stdDev
        self.noteCode = note
        self.note = note == 0 ? nil : noteText(note)
        self.gradient = gradient
    }
}
