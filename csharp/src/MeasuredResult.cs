namespace RiceMath.Viewfactor;

/// <summary>The result of a call with measured inputs.</summary>
public sealed record MeasuredResult
{
    private readonly double value;
    private readonly double stdDev;
    private readonly double[] gradient;

    internal MeasuredResult(double value, double stdDev, double[] gradient, IReadOnlyList<string> warnings, string? unavailableReason)
    {
        this.value = value;
        this.stdDev = stdDev;
        this.gradient = gradient;
        Warnings = warnings;
        UnavailableReason = unavailableReason;
    }

    /// <summary>Gives a result whose output is unavailable.</summary>
    /// <param name="reason">Why the output is unavailable.</param>
    /// <returns>The result.</returns>
    public static MeasuredResult Unavailable(string reason) => new(double.NaN, double.NaN, [], [], reason);

    /// <summary>Gets the warnings of the call, for example near_limit; empty when there is none.</summary>
    public IReadOnlyList<string> Warnings { get; }

    /// <summary>Gets the reason when the output is unavailable, else null.</summary>
    public string? UnavailableReason { get; }

    /// <summary>Gets a value that tells whether the output can be read.</summary>
    public bool IsAvailable => UnavailableReason == null;

    /// <summary>Gets the nominal result, with the same bits as the plain call. Throws when the output is unavailable.</summary>
    public double Value => Need(value);

    /// <summary>Gets the standard deviation of the result. Throws when the output is unavailable.</summary>
    public double StdDev => Need(stdDev);

    /// <summary>Gets a copy of the partial derivatives by the inputs, in the order of the plain call. Throws when the output is unavailable.</summary>
    public double[] Gradient => (double[])Need(gradient).Clone();

    /// <summary>Gives the result as text, with its warnings.</summary>
    /// <returns>The text.</returns>
    public override string ToString()
    {
        if (UnavailableReason != null)
        {
            return "MeasuredResult unavailable: " + UnavailableReason;
        }

        string text = FormattableString.Invariant($"{value:R} +/- {stdDev:R}");
        return Warnings.Count == 0 ? text : text + " [" + string.Join("; ", Warnings) + "]";
    }

    private T Need<T>(T item) => UnavailableReason == null ? item : throw ViewFactorException.Unavailable(UnavailableReason);
}
