package com.ricemath.viewfactor;

import java.util.Arrays;
import java.util.List;
import java.util.Objects;
import java.util.OptionalDouble;
import java.util.OptionalLong;

/**
 * The result of a call with measured inputs.
 *
 * @param value the nominal result; the same bits as the plain call
 * @param stdDev the standard deviation of the result
 * @param gradient the partial derivatives of the result by the inputs, in the order of the plain call
 * @param warnings the warnings of the call; empty when there is none
 * @param unavailableReason the reason when the output is unavailable, else null
 */
public record MeasuredResult(double value, double stdDev, double[] gradient, List<String> warnings,
        String unavailableReason) {
    /** Copies the mutable parts. */
    public MeasuredResult {
        gradient = gradient == null ? new double[0] : gradient.clone();
        warnings = List.copyOf(warnings);
    }

    /**
     * Gives a result whose output is unavailable.
     *
     * @param reason why the output is unavailable
     * @return the result
     */
    public static MeasuredResult unavailable(String reason) {
        return new MeasuredResult(Double.NaN, Double.NaN, new double[0], List.of(), reason);
    }

    /**
     * Tells whether the output can be read.
     *
     * @return false when the output is unavailable
     */
    public boolean isAvailable() {
        return unavailableReason == null;
    }

    private void need() {
        if (unavailableReason != null) {
            throw new ViewFactorException(ErrorKind.UNAVAILABLE, -1, "", unavailableReason, OptionalLong.empty(),
                    OptionalLong.empty(), OptionalLong.empty(), OptionalDouble.empty(), OptionalDouble.empty());
        }
    }

    /**
     * Gives the nominal result.
     *
     * @return the value
     * @throws ViewFactorException when the output is unavailable
     */
    @Override
    public double value() {
        need();
        return value;
    }

    /**
     * Gives the standard deviation of the result.
     *
     * @return the standard deviation
     * @throws ViewFactorException when the output is unavailable
     */
    @Override
    public double stdDev() {
        need();
        return stdDev;
    }

    /**
     * Gives a copy of the gradient.
     *
     * @return the partial derivatives
     * @throws ViewFactorException when the output is unavailable
     */
    @Override
    public double[] gradient() {
        need();
        return gradient.clone();
    }

    @Override
    public boolean equals(Object other) {
        return other instanceof MeasuredResult r && Double.compare(value, r.value) == 0
                && Double.compare(stdDev, r.stdDev) == 0 && Arrays.equals(gradient, r.gradient)
                && warnings.equals(r.warnings) && Objects.equals(unavailableReason, r.unavailableReason);
    }

    @Override
    public int hashCode() {
        return Objects.hash(value, stdDev, Arrays.hashCode(gradient), warnings, unavailableReason);
    }

    @Override
    public String toString() {
        if (unavailableReason != null) {
            return "MeasuredResult[unavailable: " + unavailableReason + "]";
        }
        return "MeasuredResult[value=" + value + ", stdDev=" + stdDev + ", gradient=" + Arrays.toString(gradient)
                + ", warnings=" + warnings + "]";
    }
}
