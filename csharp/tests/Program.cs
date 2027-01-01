using System.Globalization;
using System.Reflection;
using System.Text.RegularExpressions;
using RiceMath.Viewfactor;

namespace RiceMath.Viewfactor.Tests;

/// <summary>Console tests: the exit code is not 0 when a check fails.</summary>
internal static class Program
{
    private static int failures;

    private static int Main()
    {
        string root = FindRoot();
        Run("coverage", () => Coverage(root));
        Run("replay", () => Replay(root));
        Run("polygon", () => Polygon(root));
        Run("uncertain", () => Uncertain(root));
        Run("errors", Errors);
        Run("direct", Direct);
        Run("threads", () => Threads(root));
        Console.WriteLine(failures == 0 ? "csharp tests: ok" : $"csharp tests: {failures} failed");
        return failures == 0 ? 0 : 1;
    }

    private static void Run(string name, Action test)
    {
        try
        {
            test();
            Console.WriteLine($"{name}: done");
        }
        catch (Exception e)
        {
            Fail($"{name}: {e}");
        }
    }

    private static void Fail(string message)
    {
        failures++;
        Console.Error.WriteLine("FAIL " + message);
    }

    private static void Ok(bool condition, string message)
    {
        if (!condition)
        {
            Fail(message);
        }
    }

    private static string FindRoot()
    {
        string? dir = Directory.GetCurrentDirectory();
        while (dir != null && !File.Exists(Path.Combine(dir, "tests", "fixtures", "values.tsv")))
        {
            dir = Path.GetDirectoryName(dir);
        }

        return dir ?? throw new InvalidOperationException("run the tests inside the repository");
    }

    private static string Pascal(string snake) =>
        string.Concat(snake.Split('_').Select(p => char.ToUpperInvariant(p[0]) + p[1..]));

    // Every function of the C header has a method, or a named reason in csharp/README.md.
    private static void Coverage(string root)
    {
        string header = File.ReadAllText(Path.Combine(root, "capi", "include", "ricemath_viewfactor.h"));
        string readme = File.ReadAllText(Path.Combine(root, "csharp", "README.md"));
        MethodInfo[] methods = typeof(ViewFactor).GetMethods(BindingFlags.Public | BindingFlags.Static);
        int count = 0;
        foreach (Match m in Regex.Matches(header, @"^(?:int32_t|const char \*) (rm_viewfactor_\w+)\(", RegexOptions.Multiline))
        {
            count++;
            string c = m.Groups[1].Value;
            string name = c["rm_viewfactor_".Length..];
            bool single = name.EndsWith("_f32", StringComparison.Ordinal);
            string method = Pascal(single ? name[..^4] : name);
            bool found = methods.Any(x => x.Name == method && (!single || UsesFloat(x)));
            if (!found)
            {
                Ok(readme.Contains("`" + c + "`", StringComparison.Ordinal), $"{c} has no method and no reason in csharp/README.md");
            }
        }

        Ok(count > 100, $"functions listed: {count}");
    }

    private static bool UsesFloat(MethodInfo m) =>
        m.ReturnType == typeof(float) || m.ReturnType == typeof(float[]);

    private static double Num(string s) => s.ToLowerInvariant() switch
    {
        "inf" or "+inf" or "infinity" => double.PositiveInfinity,
        "-inf" or "-infinity" => double.NegativeInfinity,
        "nan" => double.NaN,
        _ => double.Parse(s, CultureInfo.InvariantCulture),
    };

    private static void Replay(string root)
    {
        int rows = ReplayFile(Path.Combine(root, "tests", "fixtures", "values.tsv"), false);
        rows += ReplayFile(Path.Combine(root, "tests", "fixtures", "values_f32.tsv"), true);
        Ok(rows > 1000, $"rows replayed: {rows}");
        Console.WriteLine($"replayed {rows} rows");
    }

    private static int ReplayFile(string file, bool single)
    {
        double eps = single ? Math.Pow(2, -23) : Math.Pow(2, -52);
        List<string>? header = null;
        int rows = 0;
        foreach (string line in File.ReadAllLines(file))
        {
            if (line.Length == 0 || line[0] == '#')
            {
                continue;
            }

            string[] cells = line.Split('\t');
            if (header == null)
            {
                header = [.. cells];
                continue;
            }

            string Cell(string column) => cells[header.IndexOf(column)];
            string function = Cell("function");
            string error = Cell("error");
            List<double> v = [];
            for (int i = 1; i <= 9; i++)
            {
                string cell = Cell("a" + i);
                if (cell != "-")
                {
                    v.Add(Num(cell));
                }
            }

            rows++;
            string where = $"{Path.GetFileName(file)} {function} [{string.Join(' ', v)}]";
            double y = double.NaN;
            ViewFactorException? thrown = null;
            try
            {
                y = Call(function, v, single);
            }
            catch (ViewFactorException e)
            {
                thrown = e;
            }
            catch (TargetInvocationException e) when (e.InnerException is ViewFactorException inner)
            {
                thrown = inner;
            }

            if (error != "-")
            {
                bool good = thrown != null;
                if (good && error == "NoValue")
                {
                    good = thrown!.Kind == ErrorKind.NoValue;
                }
                else if (good && error.StartsWith("InvalidInput:", StringComparison.Ordinal))
                {
                    good = thrown!.Kind == ErrorKind.InvalidInput && thrown.Field == error["InvalidInput:".Length..];
                }

                Ok(good, $"{where}: expected {error}, got {thrown}");
                continue;
            }

            Ok(thrown == null, $"{where}: unexpected {thrown}");
            if (thrown != null)
            {
                continue;
            }

            double o = Num(Cell("o"));
            double bound = Num(Cell("k")) * eps * Num(Cell("scale"));
            Ok(Math.Abs(y - o) <= bound && !double.IsNaN(y), $"{where}: got {y} oracle {o} bound {bound}");
            string x = Cell("x");
            if (x != "-")
            {
                double xv = Num(x);
                Ok(Math.Abs(y - xv) <= bound + Math.Abs(xv - o), $"{where}: second route disagrees");
            }
        }

        return rows;
    }

    private static double Call(string function, List<double> v, bool single)
    {
        float F(int i) => (float)v[i];
        if (function == "summation_remainder")
        {
            return single
                ? ViewFactor.SummationRemainder(v.Select(d => (float)d).ToArray())
                : ViewFactor.SummationRemainder(v.ToArray());
        }

        if (function == "parallel_rectangles_offset")
        {
            return single
                ? ViewFactor.ParallelRectanglesOffset(new RectF32(F(0), F(1), F(2), F(3)), new RectF32(F(4), F(5), F(6), F(7)), F(8))
                : ViewFactor.ParallelRectanglesOffset(new Rect(v[0], v[1], v[2], v[3]), new Rect(v[4], v[5], v[6], v[7]), v[8]);
        }

        if (function == "perpendicular_rectangles_offset")
        {
            return single
                ? ViewFactor.PerpendicularRectanglesOffset(new RectF32(F(0), F(1), F(2), F(3)), new RectF32(F(4), F(5), F(6), F(7)))
                : ViewFactor.PerpendicularRectanglesOffset(new Rect(v[0], v[1], v[2], v[3]), new Rect(v[4], v[5], v[6], v[7]));
        }

        Type t = single ? typeof(float) : typeof(double);
        MethodInfo m = typeof(ViewFactor).GetMethods(BindingFlags.Public | BindingFlags.Static)
            .Single(x => x.Name == Pascal(function) && x.GetParameters().Length == v.Count
                && x.GetParameters().All(p => p.ParameterType == t));
        object[] args = v.Select(d => single ? (object)(float)d : d).ToArray();
        return Convert.ToDouble(m.Invoke(null, args), CultureInfo.InvariantCulture);
    }

    // A rejected input gives an exception with the kind and the fields, and the process goes on.
    private static void Uncertain(string root)
    {
        UncertainTests.PlainCalls(Ok);
        UncertainTests.Behaviour(Ok);
        int rows = UncertainTests.Replay(root, Ok);
        Ok(rows == 97, $"uncertain rows replayed: {rows}");
        string readme = File.ReadAllText(Path.Combine(root, "csharp", "README.md"));
        Ok(readme.Contains(UncertainTests.ReadmeOutput().ReplaceLineEndings("\n"), StringComparison.Ordinal), "README output equals the example output:\n" + UncertainTests.ReadmeOutput());
    }

    // Given oracle polygons, when called through C#, then results meet the fixture bounds.
    private static void Polygon(string root)
    {
        int rows = 0;
        foreach (string line in File.ReadLines(Path.Combine(root, "tests", "fixtures", "polygon.tsv")))
        {
            if (!line.StartsWith("polygon_view_factor\t", StringComparison.Ordinal)) continue;
            string[] fields = line.Split('\t');
            double[] a = fields[3].Split(' ').Select(x => double.Parse(x, CultureInfo.InvariantCulture)).ToArray();
            double[] b = fields[4].Split(' ').Select(x => double.Parse(x, CultureInfo.InvariantCulture)).ToArray();
            double expected = double.Parse(fields[5], CultureInfo.InvariantCulture);
            double tolerance = double.Parse(fields[2], CultureInfo.InvariantCulture);
            double[] result = ViewFactor.PolygonViewFactor(a, b);
            double actual = result[0];
            Ok(Math.Abs(result[0] * result[2] - result[1] * result[3]) < 1e-10, "polygon reciprocity");
            // Disk oracle coordinates are f64; replay the other shapes after float rounding.
            if (fields[1] != "disk64")
            {
                float[] single = ViewFactor.PolygonViewFactor(a.Select(x => (float)x).ToArray(), b.Select(x => (float)x).ToArray());
                Ok(Math.Abs(single[0] - expected) < 1e-4, "polygon single " + fields[1]);
            }
            Ok(Math.Abs(actual - expected) <= tolerance, "polygon " + fields[1]);
            rows++;
        }
        Ok(rows == 22, "polygon row count");
        ViewFactorException error = Assert.Throws(() => ViewFactor.PolygonViewFactor(new double[3], new double[9])[0]);
        Ok(error.Kind == ErrorKind.InvalidInput, "polygon malformed coordinates");
    }

    private static void Errors()
    {
        ViewFactorException e = Assert.Throws(() => ViewFactor.ParallelRectangles(-1.0, 1.0, 1.0));
        Ok(e.Kind == ErrorKind.InvalidInput, "kind of a negative side");
        Ok(e.Field == "a", "field of a negative side: " + e.Field);
        Ok(e.Reason.Length > 0, "reason of a negative side");
        Ok(e.Message.Contains("InvalidInput", StringComparison.Ordinal), "message names the kind");
        ViewFactorException g = Assert.Throws(() => ViewFactor.ParallelRectangles(float.NaN, 1.0f, 1.0f) > 0 ? 0 : 0);
        Ok(g.Kind == ErrorKind.InvalidInput, "kind of a NaN side");
        ViewFactorException t = Assert.Throws(() => ViewFactor.SphereToTriangle(new double[2], new double[3], new double[3]));
        Ok(t.Field == "p0", "field of a short point");
        Ok(ViewFactor.Version().Length > 0, "version text");
    }

    private static void Direct()
    {
        double f = ViewFactor.ParallelRectangles(1.0, 1.0, 1.0);
        Ok(Math.Abs(f - 0.199825) < 1e-6, "two unit squares: " + f);
        float s = ViewFactor.ParallelRectangles(1.0f, 1.0f, 1.0f);
        Ok(Math.Abs(s - f) < 1e-6, "single precision agrees: " + s);
        double[] q = ViewFactor.GrayEnclosureHeatFlows(2, new double[] { 0, 1, 1, 0 }, new double[] { 1, 1 }, new double[] { 1, 1 }, new double[] { 2, 1 });
        Ok(q.Length == 2 && Math.Abs(q[0] + q[1]) < 1e-12 && Math.Abs(Math.Abs(q[0]) - 1) < 1e-12, "two black surfaces: " + string.Join(' ', q));
        double r = ViewFactor.SummationRemainder(ReadOnlySpan<double>.Empty);
        Ok(Math.Abs(r - 1.0) < 1e-15, "empty summation: " + r);
        double tri = ViewFactor.SphereToTriangle(new double[] { 1, 0, 0 }, new double[] { 0, 1, 0 }, new double[] { 0, 0, 1 });
        Ok(tri is >= 0 and <= 1, "triangle: " + tri);
    }

    private static void Threads(string root)
    {
        double expected = ViewFactor.ConcentricSpheres(1.0, 2.0);
        double expectedPlates = ViewFactor.ParallelRectangles(1.0, 2.0, 0.5);
        int bad = 0;
        Thread[] threads = new Thread[4];
        for (int i = 0; i < threads.Length; i++)
        {
            threads[i] = new Thread(() =>
            {
                for (int n = 0; n < 2000; n++)
                {
                    if (ViewFactor.ConcentricSpheres(1.0, 2.0) != expected || ViewFactor.ParallelRectangles(1.0, 2.0, 0.5) != expectedPlates)
                    {
                        Interlocked.Increment(ref bad);
                    }

                    try
                    {
                        ViewFactor.ParallelRectangles(-1.0, 1.0, 1.0);
                        Interlocked.Increment(ref bad);
                    }
                    catch (ViewFactorException)
                    {
                    }
                }
            });
            threads[i].Start();
        }

        foreach (Thread t in threads)
        {
            t.Join();
        }

        Ok(bad == 0, $"thread mismatches: {bad}");
        Ok(root.Length > 0, "root");
    }
}

internal static class Assert
{
    public static ViewFactorException Throws(Func<double> call)
    {
        try
        {
            call();
        }
        catch (ViewFactorException e)
        {
            return e;
        }

        throw new InvalidOperationException("no ViewFactorException was thrown");
    }
}
