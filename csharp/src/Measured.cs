namespace RiceMath.Viewfactor;

/// <summary>One measured number: a nominal value and its standard deviation.</summary>
public readonly record struct Measured
{
    /// <summary>Makes a measured number. Throws when the standard deviation is negative, infinite or NaN.</summary>
    /// <param name="value">The nominal value.</param>
    /// <param name="stdDev">The standard deviation; finite and not negative.</param>
    public Measured(double value, double stdDev)
    {
        if (double.IsNaN(stdDev) || double.IsInfinity(stdDev) || stdDev < 0.0)
        {
            throw ViewFactorException.BadStdDev(stdDev, 0);
        }

        Value = value;
        StdDev = stdDev;
    }

    /// <summary>Gets the nominal value.</summary>
    public double Value { get; }

    /// <summary>Gets the standard deviation; it has the unit of the value.</summary>
    public double StdDev { get; }

    /// <summary>Gives an exact input: the standard deviation is 0.</summary>
    /// <param name="x">The value.</param>
    /// <returns>A measured number with the standard deviation 0.</returns>
    public static Measured Exact(double x) => new(x, 0.0);

    /// <summary>Splits the measured number into its value and standard deviation.</summary>
    /// <param name="value">The nominal value.</param>
    /// <param name="stdDev">The standard deviation.</param>
    public void Deconstruct(out double value, out double stdDev)
    {
        value = Value;
        stdDev = StdDev;
    }
}
