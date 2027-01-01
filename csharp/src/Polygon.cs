using System.Runtime.InteropServices;

namespace RiceMath.Viewfactor;

public static unsafe partial class ViewFactor
{
    /// <summary>Integrates two flat polygons. Coordinates are packed x, y, z triples in one unit.</summary>
    /// <returns>F_ab, F_ba, area_a, area_b, and the error estimate, in that order.</returns>
    public static double[] PolygonViewFactor(ReadOnlySpan<double> a, ReadOnlySpan<double> b,
        double flatTol = 1e-8, double relTol = 1e-10, uint maxDepth = 40, uint maxLeaves = 2048)
    {
        if (a.Length % 3 != 0 || b.Length % 3 != 0)
        {
            throw new ArgumentException("Polygon coordinates need complete x, y, z triples.");
        }
        double[] left = a.IsEmpty ? new double[3] : a.ToArray();
        double[] right = b.IsEmpty ? new double[3] : b.ToArray();
        double[] work = new double[checked(a.Length + b.Length + 6)];
        double[] output = new double[5];
        fixed (double* pa = left, pb = right, pw = work, po = output)
        {
            int code = Native.Polygon(pa, (nuint)(a.Length / 3), pb, (nuint)(b.Length / 3),
                pw, (nuint)(work.Length / 3), flatTol, relTol, maxDepth, maxLeaves, po, out NativeDetail detail);
            Native.Check(code, in detail, output[0]);
        }
        return output;
    }

    /// <summary>Integrates two flat polygons. Coordinates are packed x, y, z triples in one unit.</summary>
    /// <returns>F_ab, F_ba, area_a, area_b, and the error estimate, in that order.</returns>
    public static float[] PolygonViewFactor(ReadOnlySpan<float> a, ReadOnlySpan<float> b,
        float flatTol = 1e-4f, float relTol = 1e-5f, uint maxDepth = 40, uint maxLeaves = 2048)
    {
        if (a.Length % 3 != 0 || b.Length % 3 != 0)
        {
            throw new ArgumentException("Polygon coordinates need complete x, y, z triples.");
        }
        float[] left = a.IsEmpty ? new float[3] : a.ToArray();
        float[] right = b.IsEmpty ? new float[3] : b.ToArray();
        float[] work = new float[checked(a.Length + b.Length + 6)];
        float[] output = new float[5];
        fixed (float* pa = left, pb = right, pw = work, po = output)
        {
            int code = Native.PolygonF32(pa, (nuint)(a.Length / 3), pb, (nuint)(b.Length / 3),
                pw, (nuint)(work.Length / 3), flatTol, relTol, maxDepth, maxLeaves, po, out NativeDetail detail);
            Native.Check(code, in detail, output[0]);
        }
        return output;
    }

}

internal static unsafe partial class Native
{
    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_polygon_view_factor")]
    internal static partial int Polygon(double* a, nuint aLen, double* b, nuint bLen,
        double* work, nuint workLen, double flatTol, double relTol, uint maxDepth, uint maxLeaves,
        double* output, out NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_polygon_view_factor_f32")]
    internal static partial int PolygonF32(float* a, nuint aLen, float* b, nuint bLen,
        float* work, nuint workLen, float flatTol, float relTol, uint maxDepth, uint maxLeaves,
        float* output, out NativeDetail detail);
}
