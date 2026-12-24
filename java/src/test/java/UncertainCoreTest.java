import com.ricemath.viewfactor.ErrorKind;
import com.ricemath.viewfactor.Measured;
import com.ricemath.viewfactor.MeasuredResult;
import com.ricemath.viewfactor.ViewFactor;
import com.ricemath.viewfactor.ViewFactorException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.logging.Handler;
import java.util.logging.Level;
import java.util.logging.LogRecord;
import java.util.logging.Logger;

/** Proves Measured, MeasuredResult and the overloads of the first function group. */
public final class UncertainCoreTest {
    private UncertainCoreTest() {
    }

    private static double[] numbers(String text) {
        String[] part = text.split(",");
        double[] out = new double[part.length];
        for (int i = 0; i < part.length; i++) {
            out[i] = Double.parseDouble(part[i]);
        }
        return out;
    }

    private static boolean same(double a, double b) {
        return Double.doubleToLongBits(a) == Double.doubleToLongBits(b);
    }

    private static boolean close(double a, double b) {
        return Math.abs(a - b) <= 1e-12 * Math.max(1.0, Math.abs(b));
    }

    private static MeasuredResult overload(String name, Measured[] m) {
        return switch (name) {
            case "reciprocity" -> ViewFactor.reciprocity(m[0], m[1], m[2]);
            case "parallel_rectangles" -> ViewFactor.parallelRectangles(m[0], m[1], m[2]);
            default -> ViewFactor.perpendicularRectangles(m[0], m[1], m[2]);
        };
    }

    private static double plain(String name, double[] v) {
        return switch (name) {
            case "reciprocity" -> ViewFactor.reciprocity(v[0], v[1], v[2]);
            case "parallel_rectangles" -> ViewFactor.parallelRectangles(v[0], v[1], v[2]);
            default -> ViewFactor.perpendicularRectangles(v[0], v[1], v[2]);
        };
    }

    private static MeasuredResult propagate(String name, double[] v, double[] s) {
        return switch (name) {
            case "reciprocity" -> ViewFactor.reciprocityPropagate(v, s, null);
            case "parallel_rectangles" -> ViewFactor.parallelRectanglesPropagate(v, s, null);
            default -> ViewFactor.perpendicularRectanglesPropagate(v, s, null);
        };
    }

    private static void plainCalls() {
        // Compiles without a cast: double and float arguments pick the plain methods, not Measured.
        double d = ViewFactor.parallelRectangles(1.0, 2.0, 3.0);
        float f = ViewFactor.parallelRectangles(1.0f, 2.0f, 3.0f);
        double r = ViewFactor.reciprocity(0.3, 1.0, 2.0);
        float rf = ViewFactor.reciprocity(0.3f, 1.0f, 2.0f);
        double p = ViewFactor.perpendicularRectangles(1.0, 2.0, 1.5);
        float pf = ViewFactor.perpendicularRectangles(1.0f, 2.0f, 1.5f);
        Check.ok(d > 0 && f > 0 && r > 0 && rf > 0 && p > 0 && pf > 0, "plain results");
        Check.ok(same(d, ViewFactor.parallelRectangles(Measured.exact(1.0), Measured.exact(2.0),
                Measured.exact(3.0)).value()), "plain bits equal exact bits");
    }

    private static void badStdDev() {
        for (double bad : new double[] {-1.0, Double.NEGATIVE_INFINITY, Double.POSITIVE_INFINITY, Double.NaN}) {
            try {
                new Measured(1.0, bad);
                Check.ok(false, "no exception for std_dev " + bad);
            } catch (ViewFactorException e) {
                Check.ok(e.getMessage().contains("std_dev"), "message " + e.getMessage());
                Check.ok(e.kind() == ErrorKind.INVALID_INPUT, "kind " + e.kind());
            }
        }
    }

    private static void reference() throws Exception {
        List<String> lines = Files.readAllLines(Path.of("tests/data/uncertain_reference.tsv"));
        int rows = 0;
        for (String line : lines.subList(1, lines.size())) {
            String[] c = line.split("\t");
            String name = c[0];
            if (!name.equals("reciprocity") && !name.equals("parallel_rectangles")
                    && !name.equals("perpendicular_rectangles")) {
                continue;
            }
            rows++;
            double[] v = numbers(c[1]);
            double[] s = numbers(c[2]);
            double[] g = numbers(c[3]);
            double sd = Double.parseDouble(c[4]);
            Measured[] m = new Measured[v.length];
            for (int i = 0; i < v.length; i++) {
                m[i] = new Measured(v[i], s[i]);
            }
            for (MeasuredResult res : new MeasuredResult[] {overload(name, m), propagate(name, v, s)}) {
                Check.ok(close(res.stdDev(), sd), name + " stdDev " + res.stdDev() + " vs " + sd);
                Check.ok(same(res.value(), plain(name, v)), name + " value bits");
                for (int i = 0; i < g.length; i++) {
                    Check.ok(close(res.gradient()[i], g[i]), name + " gradient " + i);
                }
                Check.ok(res.isAvailable() && res.warnings().isEmpty(), name + " no warning");
            }
            // Exact inputs: stdDev is 0 and the bits are those of the plain call.
            Measured[] e = new Measured[v.length];
            for (int i = 0; i < v.length; i++) {
                e[i] = Measured.exact(v[i]);
            }
            MeasuredResult ex = overload(name, e);
            Check.ok(ex.stdDev() == 0.0, name + " exact stdDev " + ex.stdDev());
            Check.ok(same(ex.value(), plain(name, v)), name + " exact value bits");
        }
        Check.ok(rows >= 3, "reference rows found: " + rows);
    }

    private static void nearLimit() {
        List<LogRecord> seen = new ArrayList<>();
        Handler handler = new Handler() {
            @Override
            public void publish(LogRecord record) {
                seen.add(record);
            }

            @Override
            public void flush() {
            }

            @Override
            public void close() {
            }
        };
        Logger logger = Logger.getLogger("com.ricemath.viewfactor");
        logger.addHandler(handler);
        try {
            MeasuredResult r = ViewFactor.parallelRectangles(new Measured(0.01, 0.01), Measured.exact(1.0),
                    Measured.exact(1.0));
            Check.ok(r.isAvailable() && r.value() > 0.0, "full result near a limit");
            Check.ok(r.warnings().size() == 1 && r.warnings().get(0).contains("near_limit")
                    && r.warnings().get(0).contains("a"), "warnings " + r.warnings());
            Check.ok(r.toString().contains("near_limit"), "toString " + r);
            long warnings = seen.stream().filter(x -> x.getLevel().intValue() >= Level.WARNING.intValue()).count();
            Check.ok(warnings == 1, "WARNING count " + warnings);
        } finally {
            logger.removeHandler(handler);
        }
        try {
            ViewFactor.parallelRectangles(new Measured(-1.0, 0.1), Measured.exact(1.0), Measured.exact(1.0));
            Check.ok(false, "no exception for a nominal value out of range");
        } catch (ViewFactorException e) {
            Check.ok(e.kind() == ErrorKind.INVALID_INPUT, "kind " + e.kind());
        }
    }

    private static void unavailable() {
        MeasuredResult r = MeasuredResult.unavailable("the output has a jump");
        Check.ok(!r.isAvailable(), "isAvailable");
        try {
            r.value();
            Check.ok(false, "read of an unavailable output");
        } catch (ViewFactorException e) {
            Check.ok(e.kind() == ErrorKind.UNAVAILABLE && e.reason().contains("jump"), "reason " + e.reason());
        }
    }

    public static void main(String[] args) throws Exception {
        plainCalls();
        badStdDev();
        reference();
        nearLimit();
        unavailable();
        Check.done("UncertainCoreTest");
    }
}
