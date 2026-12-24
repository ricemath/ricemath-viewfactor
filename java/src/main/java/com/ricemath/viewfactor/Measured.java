package com.ricemath.viewfactor;

import java.util.OptionalDouble;
import java.util.OptionalLong;

/**
 * One measured number: a nominal value and its standard deviation.
 *
 * @param value the nominal value
 * @param stdDev the standard deviation; finite and not negative
 */
public record Measured(double value, double stdDev) {
    /** Rejects a standard deviation that is negative, infinite or NaN. */
    public Measured {
        if (Double.isNaN(stdDev) || Double.isInfinite(stdDev) || stdDev < 0.0) {
            throw new ViewFactorException(ErrorKind.INVALID_INPUT, 1, "std_dev",
                    "std_dev must be finite and not negative", OptionalLong.empty(), OptionalLong.empty(),
                    OptionalLong.empty(), OptionalDouble.empty(), OptionalDouble.of(stdDev));
        }
    }

    /**
     * Gives an exact input.
     *
     * @param x the value
     * @return a measured number with the standard deviation 0
     */
    public static Measured exact(double x) {
        return new Measured(x, 0.0);
    }
}
