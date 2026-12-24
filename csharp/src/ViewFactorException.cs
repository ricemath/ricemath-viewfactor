using System.Text;

namespace RiceMath.Viewfactor;

/// <summary>The exception that a method throws when the C library rejects an input.</summary>
public sealed class ViewFactorException : Exception
{
    internal ViewFactorException(ErrorKind kind, int? position, string field, string reason, NativeDetailValues values)
        : base(Describe(kind, field, reason))
    {
        Kind = kind;
        Position = position;
        Field = field;
        Reason = reason;
        Expected = values.Expected;
        Found = values.Found;
        Index = values.Index;
        ExpectedValue = values.ExpectedValue;
        FoundValue = values.FoundValue;
    }

    /// <summary>Gets the error kind.</summary>
    public ErrorKind Kind { get; }

    /// <summary>Gets the zero-based position of the bad argument, when the library gives it.</summary>
    public int? Position { get; }

    /// <summary>Gets the name of the bad input; empty when there is none.</summary>
    public string Field { get; }

    /// <summary>Gets the reason text; empty when there is none.</summary>
    public string Reason { get; }

    /// <summary>Gets the expected integer value, when the library gives it.</summary>
    public ulong? Expected { get; }

    /// <summary>Gets the integer value that was found, when the library gives it.</summary>
    public ulong? Found { get; }

    /// <summary>Gets the index of the bad item, when the library gives it.</summary>
    public ulong? Index { get; }

    /// <summary>Gets the expected floating-point value, when the library gives it.</summary>
    public double? ExpectedValue { get; }

    /// <summary>Gets the floating-point value that was found, when the library gives it.</summary>
    public double? FoundValue { get; }

    internal static ViewFactorException Invalid(string field, string reason) =>
        new(ErrorKind.InvalidInput, null, field, reason, default);

    internal static ViewFactorException Unavailable(string reason) =>
        new(ErrorKind.Unavailable, null, string.Empty, reason, default);

    internal static ViewFactorException BadStdDev(double stdDev, int index)
    {
        NativeDetailValues values = default;
        values.FoundValue = stdDev;
        values.Index = (ulong)index;
        return new ViewFactorException(ErrorKind.InvalidInput, 1, "std_dev", "std_dev must be finite and not negative", values);
    }

    internal static unsafe ViewFactorException From(int code, in NativeDetail detail)
    {
        int raw = code & 255;
        ErrorKind kind = raw is >= 1 and <= 4 ? (ErrorKind)raw : ErrorKind.UnknownError;
        int? position = code >= 256 ? (code / 256) - 1 : null;
        NativeDetailValues values = default;
        uint set = detail.Set;
        if ((set & 1) != 0)
        {
            values.Expected = detail.Expected;
        }

        if ((set & 2) != 0)
        {
            values.Found = detail.Found;
        }

        if ((set & 4) != 0)
        {
            values.Index = detail.Index;
        }

        if ((set & 8) != 0)
        {
            values.ExpectedValue = detail.ExpectedValue;
        }

        if ((set & 16) != 0)
        {
            values.FoundValue = detail.FoundValue;
        }

        string field;
        string reason;
        fixed (NativeDetail* p = &detail)
        {
            field = Text(p->Field, 32);
            reason = Text(p->Reason, 128);
        }

        return new ViewFactorException(kind, position, field, reason, values);
    }

    private static unsafe string Text(byte* start, int max)
    {
        int n = 0;
        while (n < max && start[n] != 0)
        {
            n++;
        }

        return Encoding.UTF8.GetString(start, n);
    }

    private static string Describe(ErrorKind kind, string field, string reason) =>
        kind + (field.Length == 0 ? string.Empty : " in " + field) + (reason.Length == 0 ? string.Empty : ": " + reason);
}

internal struct NativeDetailValues
{
    public ulong? Expected;
    public ulong? Found;
    public ulong? Index;
    public double? ExpectedValue;
    public double? FoundValue;
}
