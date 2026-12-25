using System.Globalization;
using System.Reflection;
using RiceMath.Viewfactor;

namespace RiceMath.Viewfactor.Tests;

/// <summary>Tests of the overloads that take measured numbers.</summary>
internal static class UncertainTests
{
    private static string Pascal(string snake) =>
        string.Concat(snake.Split('_').Select(p => char.ToUpperInvariant(p[0]) + p[1..]));

    private static bool Near(double a, double b) => Math.Abs(a - b) <= (1e-9 * Math.Abs(b)) + 1e-14;

    private static double[] List(string s) =>
        [.. s.Split(',').Select(v => double.Parse(v, CultureInfo.InvariantCulture))];

    // Plain calls with double and float arguments compile without a cast, so no overload is ambiguous.
    internal static void PlainCalls(Action<bool, string> ok)
    {
        double d = ViewFactor.ParallelRectangles(1.0, 1.0, 1.0);
        float f = ViewFactor.ParallelRectangles(1.0f, 1.0f, 1.0f);
        double e = ViewFactor.ConcentricSpheres(1, 2);
        ok(Math.Abs(d - 0.199825) < 1e-6, "plain double call: " + d);
        ok(Math.Abs(f - d) < 1e-6, "plain float call: " + f);
        ok(e > 0 && e < 1, "plain integer literals pick the double overload: " + e);
    }

    // Replays tests/data/uncertain_reference.tsv through the Measured overloads.
    internal static int Replay(string root, Action<bool, string> ok)
    {
        int rows = 0;
        MethodInfo[] methods = typeof(ViewFactor).GetMethods(BindingFlags.Public | BindingFlags.Static);
        foreach (string line in File.ReadAllLines(Path.Combine(root, "tests", "data", "uncertain_reference.tsv")))
        {
            if (line.Length == 0 || line[0] == '#' || line.StartsWith("function\t", StringComparison.Ordinal))
            {
                continue;
            }

            string[] cells = line.Split('\t');
            double[] x = List(cells[1]);
            double[] u = List(cells[2]);
            double[] g = List(cells[3]);
            double s = double.Parse(cells[4], CultureInfo.InvariantCulture);
            string name = Pascal(cells[0]);
            bool shields = name == "ShieldedPlatesExchange";
            object[] measured = [.. x.Select((v, i) => (object)new Measured(v, u[i]))];
            object[] plain = [.. x.Select(v => (object)v)];
            if (shields)
            {
                measured = [.. measured, 2u];
                plain = [.. plain, 2u];
            }

            if (name == "ParallelRectanglesOffset")
            {
                plain = [new Rect(x[0], x[1], x[2], x[3]), new Rect(x[4], x[5], x[6], x[7]), x[8]];
            }

            if (name == "PerpendicularRectanglesOffset")
            {
                plain = [new Rect(x[0], x[1], x[2], x[3]), new Rect(x[4], x[5], x[6], x[7])];
            }

            MethodInfo? m = methods.FirstOrDefault(c => c.Name == name && c.ReturnType == typeof(MeasuredResult) && c.GetParameters().Length == measured.Length && c.GetParameters()[0].ParameterType == typeof(Measured));
            MethodInfo? p = methods.FirstOrDefault(c => c.Name == name && c.ReturnType == typeof(double) && c.GetParameters().Length == plain.Length);
            if (m == null || p == null)
            {
                ok(false, name + " has no overload");
                continue;
            }

            var r = (MeasuredResult)m.Invoke(null, measured)!;
            if (p != null)
            {
                double nominal = (double)p.Invoke(null, plain)!;
                ok(BitConverter.DoubleToInt64Bits(r.Value) == BitConverter.DoubleToInt64Bits(nominal), name + ": value differs from the plain call");
            }

            ok(Near(r.StdDev, s), $"{name}: std_dev {r.StdDev} reference {s}");
            double[] grad = r.Gradient;
            ok(grad.Length == g.Length && grad.Zip(g).All(t => Near(t.First, t.Second)), name + ": gradient");
            rows++;
        }

        return rows;
    }

    internal static void Behaviour(Action<bool, string> ok)
    {
        MeasuredResult exact = ViewFactor.ParallelRectangles(Measured.Exact(1), Measured.Exact(1), Measured.Exact(1));
        ok(exact.StdDev == 0 && exact.Warnings.Count == 0, "all inputs exact give std_dev 0");
        double[] value = [1.0, 1.0, 1.0];
        MeasuredResult low = ViewFactor.ParallelRectanglesPropagate(value, [0.1, 0.1, 0.1], default);
        MeasuredResult full = ViewFactor.ParallelRectanglesPropagate(value, [0.1, 0.1, 0.1], [1, 0, 0, 0, 1, 0, 0, 0, 1]);
        ok(low.StdDev == full.StdDev, "no matrix equals the identity");

        foreach (double bad in new[] { -1.0, double.NaN, double.PositiveInfinity })
        {
            try
            {
                _ = new Measured(1.0, bad);
                ok(false, "std_dev " + bad + " was accepted");
            }
            catch (ViewFactorException e)
            {
                ok(e.Field == "std_dev" && e.Kind == ErrorKind.InvalidInput, "error names std_dev: " + e.Message);
            }
        }

        // A nominal value outside the range is an error, as in the plain call.
        try
        {
            _ = ViewFactor.ParallelRectangles(Measured.Exact(-1), Measured.Exact(1), Measured.Exact(1));
            ok(false, "negative side was accepted");
        }
        catch (ViewFactorException e)
        {
            ok(e.Kind == ErrorKind.InvalidInput, "negative side: " + e.Message);
        }

        // A nominal value within 2 standard deviations of its limit gives the full result and a named warning.
        MeasuredResult near = ViewFactor.ParallelRectangles(new Measured(1, 0.6), new Measured(1, 0), new Measured(1, 0));
        ok(near.IsAvailable && near.Warnings.Count == 1 && near.Warnings[0].Contains("near_limit", StringComparison.Ordinal) && near.Warnings[0].Contains('a'), "near_limit warning: " + near);
        ok(near.ToString().Contains("near_limit", StringComparison.Ordinal), "ToString shows the warning");

        var gone = MeasuredResult.Unavailable("jump");
        ok(!gone.IsAvailable, "unavailable result");
        try
        {
            _ = gone.Value;
            ok(false, "an unavailable value was read");
        }
        catch (ViewFactorException e)
        {
            ok(e.Kind == ErrorKind.Unavailable && e.Reason == "jump", "unavailable reason");
        }
    }

    // The README shows this output for these calls.
    internal static string ReadmeOutput()
    {
        MeasuredResult r = ViewFactor.ParallelRectangles(new Measured(1.0, 0.01), new Measured(1.0, 0.01), new Measured(1.0, 0.01));
        MeasuredResult w = ViewFactor.ParallelRectangles(new Measured(1.0, 0.6), Measured.Exact(1.0), Measured.Exact(1.0));
        return "plain: " + ViewFactor.ParallelRectangles(1.0, 1.0, 1.0).ToString("R", CultureInfo.InvariantCulture) + "\nuncertain: " + r + "\nwarning: " + w;
    }
}
