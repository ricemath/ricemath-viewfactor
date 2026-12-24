namespace RiceMath.Viewfactor;

/// <summary>The kind of an error that the C library reports.</summary>
public enum ErrorKind
{
    /// <summary>An input is not a finite number or is out of range.</summary>
    InvalidInput = 1,

    /// <summary>The inputs are valid but the result is not a finite number.</summary>
    NoValue = 2,

    /// <summary>A required pointer was null.</summary>
    NullPointer = 3,

    /// <summary>The computation panicked.</summary>
    Panic = 4,

    /// <summary>An error that this package does not know.</summary>
    UnknownError = 5,

    /// <summary>An output of a call with measured inputs is unavailable.</summary>
    Unavailable = 6,
}
