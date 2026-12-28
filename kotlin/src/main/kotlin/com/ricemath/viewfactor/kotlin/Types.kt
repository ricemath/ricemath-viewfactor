// DO NOT EDIT: written by tools/gen_kotlin.py from the Java package.
// Change the generator, then run it again.

package com.ricemath.viewfactor.kotlin

/** A rectangle with the sides x0 to x1 and y0 to y1 (double precision). */
typealias Rect = com.ricemath.viewfactor.Rect

/** A rectangle with the sides x0 to x1 and y0 to y1 (single precision). */
typealias RectF32 = com.ricemath.viewfactor.RectF32

/** One measured number: a value and its standard deviation. */
typealias Measured = com.ricemath.viewfactor.Measured

/** A result with `value`, `stdDev`, `gradient` and `warnings`. */
typealias MeasuredResult = com.ricemath.viewfactor.MeasuredResult

/** The kind of an error of the library. */
typealias ErrorKind = com.ricemath.viewfactor.ErrorKind

/** The error that a call throws when the library rejects the input. */
typealias ViewFactorException = com.ricemath.viewfactor.ViewFactorException

/**
 * Makes a measured number.
 *
 * @param value the nominal value
 * @param stdDev the standard deviation; finite and not negative; 0 for an exact input
 * @return the measured number
 */
fun measured(value: Double, stdDev: Double = 0.0): Measured = Measured(value, stdDev)
