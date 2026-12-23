using System.Runtime.InteropServices;

namespace RiceMath.Viewfactor;

/// <summary>A rectangle with sides parallel to the axes, from x0 to x1 and from y0 to y1.</summary>
/// <param name="X0">Lower x edge.</param>
/// <param name="X1">Upper x edge.</param>
/// <param name="Y0">Lower y edge.</param>
/// <param name="Y1">Upper y edge.</param>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct Rect(double X0, double X1, double Y0, double Y1);

/// <summary>A rectangle as <see cref="Rect"/>, in single precision.</summary>
/// <param name="X0">Lower x edge.</param>
/// <param name="X1">Upper x edge.</param>
/// <param name="Y0">Lower y edge.</param>
/// <param name="Y1">Upper y edge.</param>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct RectF32(float X0, float X1, float Y0, float Y1);
