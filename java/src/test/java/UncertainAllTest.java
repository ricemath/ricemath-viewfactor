import com.ricemath.viewfactor.ErrorKind;
import com.ricemath.viewfactor.Measured;
import com.ricemath.viewfactor.MeasuredResult;
import com.ricemath.viewfactor.Rect;
import com.ricemath.viewfactor.ViewFactor;
import com.ricemath.viewfactor.ViewFactorException;
import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/** Proves the Measured overloads and the Propagate methods of every in-scope function. */
public final class UncertainAllTest {
    private static final int SHIELDS = 2;

    private UncertainAllTest() {
    }

    private record Row(String name, double[] value, double[] stdDev, double[] gradient, double sd) {
    }

    private static String camel(String snake) {
        String[] p = snake.split("_");
        StringBuilder b = new StringBuilder(p[0]);
        for (int i = 1; i < p.length; i++) {
            b.append(Character.toUpperCase(p[i].charAt(0))).append(p[i].substring(1));
        }
        return b.toString();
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
        return Math.abs(a - b) <= 1e-10 * Math.max(1.0, Math.abs(b));
    }

    /** The names of the functions in scope, from the page that lists them. */
    private static List<String> inScope() throws Exception {
        List<String> out = new ArrayList<>();
        Pattern p = Pattern.compile("^\\| `\\w+::(\\w+)` \\| in scope \\|");
        for (String line : Files.readAllLines(Path.of("docs/uncertainty-scope.md"))) {
            Matcher m = p.matcher(line);
            if (m.find()) {
                out.add(m.group(1));
            }
        }
        return out;
    }

    private static List<Row> rows() throws Exception {
        List<String> lines = Files.readAllLines(Path.of("tests/data/uncertain_reference.tsv"));
        List<Row> out = new ArrayList<>();
        for (String line : lines.subList(1, lines.size())) {
            String[] c = line.split("\t");
            out.add(new Row(c[0], numbers(c[1]), numbers(c[2]), numbers(c[3]), Double.parseDouble(c[4])));
        }
        return out;
    }

    private static Method find(String name, boolean measured) {
        for (Method m : ViewFactor.class.getMethods()) {
            if (!m.getName().equals(name) || m.getReturnType() != MeasuredResult.class) {
                continue;
            }
            Class<?>[] t = m.getParameterTypes();
            boolean isMeasured = t.length > 0 && t[0] == Measured.class;
            boolean isArrays = t.length > 0 && t[0] == double[].class;
            if (measured ? isMeasured : isArrays) {
                return m;
            }
        }
        return null;
    }

    private static Method plain(String name) {
        for (Method m : ViewFactor.class.getMethods()) {
            if (m.getName().equals(name) && m.getReturnType() == double.class) {
                return m;
            }
        }
        return null;
    }

    private static boolean hasCount(Method m) {
        Class<?>[] t = m.getParameterTypes();
        return t.length > 0 && t[t.length - 1] == int.class;
    }

    private static Object invoke(Method m, Object... args) throws Exception {
        try {
            return m.invoke(null, args);
        } catch (InvocationTargetException e) {
            if (e.getCause() instanceof RuntimeException r) {
                throw r;
            }
            throw e;
        }
    }

    private static MeasuredResult viaMeasured(String name, double[] v, double[] s) throws Exception {
        Method m = find(camel(name), true);
        List<Object> args = new ArrayList<>();
        for (int i = 0; i < v.length; i++) {
            args.add(new Measured(v[i], s[i]));
        }
        if (hasCount(m)) {
            args.add(SHIELDS);
        }
        return (MeasuredResult) invoke(m, args.toArray());
    }

    private static MeasuredResult viaPropagate(String name, double[] v, double[] s, double[] corr) throws Exception {
        Method m = find(camel(name) + "Propagate", false);
        return hasCount(m) ? (MeasuredResult) invoke(m, v, s, corr, SHIELDS)
                : (MeasuredResult) invoke(m, v, s, corr);
    }

    private static double viaPlain(String name, double[] v) throws Exception {
        Method m = plain(camel(name));
        List<Object> args = new ArrayList<>();
        if (m.getParameterTypes()[0] == Rect.class) {
            args.add(new Rect(v[0], v[1], v[2], v[3]));
            args.add(new Rect(v[4], v[5], v[6], v[7]));
            if (v.length == 9) {
                args.add(v[8]);
            }
        } else {
            for (double x : v) {
                args.add(x);
            }
            if (hasCount(m)) {
                args.add(SHIELDS);
            }
        }
        return (Double) invoke(m, args.toArray());
    }

    /** The in-scope functions that have no C _propagate export yet: the Java binding cannot call them. */
    private static final List<String> NO_C_EXPORT = List.of("perpendicular_rectangles_offset");

    private static List<String> bound() throws Exception {
        List<String> names = new ArrayList<>(inScope());
        String header = Files.readString(Path.of("capi/include/ricemath_viewfactor_propagate.h"));
        for (String n : new ArrayList<>(names)) {
            if (!header.contains("rm_viewfactor_" + n + "_propagate(")) {
                Check.ok(NO_C_EXPORT.contains(n), "in scope, but no C export and not listed as a gap: " + n);
                System.out.println("GAP: no C _propagate export for " + n);
                names.remove(n);
            }
        }
        return names;
    }

    private static void everyFunctionHasItsOverload() throws Exception {
        List<String> names = bound();
        Check.ok(names.size() >= 45, "in-scope functions found: " + names.size());
        for (String n : names) {
            Check.ok(find(camel(n), true) != null, "missing Measured overload: " + camel(n));
            Check.ok(find(camel(n) + "Propagate", false) != null, "missing Propagate method: " + camel(n));
        }
    }

    private static void referenceTable(List<Row> rows) throws Exception {
        List<String> scope = inScope();
        int checked = 0;
        for (Row r : rows) {
            Check.ok(scope.contains(r.name()), "row of a function that is not in scope: " + r.name());
            checked++;
            for (MeasuredResult res : new MeasuredResult[] {viaMeasured(r.name(), r.value(), r.stdDev()),
                viaPropagate(r.name(), r.value(), r.stdDev(), null)}) {
                Check.ok(close(res.stdDev(), r.sd()), r.name() + " stdDev " + res.stdDev() + " vs " + r.sd());
                Check.ok(res.gradient().length == r.gradient().length, r.name() + " gradient length");
                for (int i = 0; i < r.gradient().length; i++) {
                    Check.ok(close(res.gradient()[i], r.gradient()[i]), r.name() + " gradient " + i);
                }
                Check.ok(same(res.value(), viaPlain(r.name(), r.value())), r.name() + " value bits");
            }
            MeasuredResult exact = viaPropagate(r.name(), r.value(), new double[r.value().length], null);
            Check.ok(exact.stdDev() == 0.0 && same(exact.value(), viaPlain(r.name(), r.value())),
                    r.name() + " exact input gives the plain bits");
        }
        Check.ok(checked == rows.size(), "rows replayed " + checked + " of " + rows.size());
        List<String> seen = new ArrayList<>();
        for (Row r : rows) {
            seen.add(r.name());
        }
        for (String n : scope) {
            if (!seen.contains(n)) {
                System.out.println("note: the reference table has no row for " + n);
            }
        }
    }

    private static int inputsOf(String name) throws Exception {
        for (Row r : rows()) {
            if (r.name().equals(name)) {
                return r.value().length;
            }
        }
        throw new IllegalStateException("no reference row for " + name);
    }

    private static void errorsAreNamed() throws Exception {
        for (String n : bound()) {
            int inputs = inputsOf(n);
            double[] v = new double[inputs];
            Arrays.fill(v, Double.NaN);
            try {
                viaPropagate(n, v, new double[inputs], null);
                Check.ok(false, n + ": no exception for a NaN input");
            } catch (ViewFactorException e) {
                Check.ok(e.kind() != null && e.reason() != null && !e.reason().isEmpty()
                        && !e.getMessage().isEmpty(), n + ": exception without a reason");
                Check.ok(e.position().isPresent() || !e.field().isEmpty(), n + ": no input named in " + e.getMessage());
            }
        }
        try {
            ViewFactor.cylinderEndToEnd(new Measured(-1.0, 0.1), Measured.exact(1.0));
            Check.ok(false, "negative radius accepted");
        } catch (ViewFactorException e) {
            Check.ok(e.kind() == ErrorKind.INVALID_INPUT && e.position().isPresent(), "negative radius " + e);
        }
        // A jump (an infinite slope at the edge of the range) in a function with one output.
        try {
            ViewFactor.parallelCylinders(new Measured(1.0, 0.01), new Measured(2.0, 0.01));
            Check.ok(false, "no exception at d = 2 r");
        } catch (ViewFactorException e) {
            Check.ok((e.kind() == ErrorKind.NO_VALUE || e.kind() == ErrorKind.UNAVAILABLE) && !e.reason().isEmpty(), "unavailable " + e);
        }
    }

    private static void cornersAndLimits(List<Row> rows) throws Exception {
        int warned = 0;
        for (Row r : rows) {
            for (double factor : new double[] {0.02, 0.1, 0.3}) {
                double[] s = new double[r.value().length];
                for (int i = 0; i < s.length; i++) {
                    s[i] = Math.abs(r.value()[i]) * factor;
                }
                try {
                    MeasuredResult res = viaPropagate(r.name(), r.value(), s, null);
                    if (res.warnings().isEmpty()) {
                        continue;
                    }
                    warned++;
                    Check.ok(res.warnings().get(0).startsWith("near_limit"), r.name() + " warning text");
                    double sum = 0.0;
                    for (int i = 0; i < s.length; i++) {
                        sum += res.gradient()[i] * res.gradient()[i] * s[i] * s[i];
                    }
                    Check.ok(close(res.stdDev(), Math.sqrt(sum)), r.name() + " stdDev agrees with the gradient");
                } catch (ViewFactorException e) {
                    Check.ok(e.kind() == ErrorKind.NO_VALUE || e.kind() == ErrorKind.UNAVAILABLE
                            || e.kind() == ErrorKind.INVALID_INPUT,
                            r.name() + " unexpected kind " + e.kind());
                }
            }
        }
        Check.ok(warned > 0, "no near_limit result found in the table");
        System.out.println("near_limit results: " + warned);
    }

    private static void correlation(List<Row> rows) throws Exception {
        int used = 0;
        for (Row r : rows) {
            int n = r.value().length;
            if (n < 2) {
                continue;
            }
            double[] corr = new double[n * n];
            double[] identity = new double[n * n];
            for (int i = 0; i < n; i++) {
                for (int j = 0; j < n; j++) {
                    corr[i * n + j] = i == j ? 1.0 : 0.3;
                    identity[i * n + j] = i == j ? 1.0 : 0.0;
                }
            }
            MeasuredResult none = viaPropagate(r.name(), r.value(), r.stdDev(), null);
            MeasuredResult id = viaPropagate(r.name(), r.value(), r.stdDev(), identity);
            MeasuredResult full = viaPropagate(r.name(), r.value(), r.stdDev(), corr);
            Check.ok(same(none.stdDev(), id.stdDev()), r.name() + " no matrix equals identity");
            double var = 0.0;
            double[] g = full.gradient();
            for (int i = 0; i < n; i++) {
                for (int j = 0; j < n; j++) {
                    var += g[i] * g[j] * r.stdDev()[i] * r.stdDev()[j] * corr[i * n + j];
                }
            }
            Check.ok(Math.abs(full.stdDev() * full.stdDev() - var) <= 1e-9 * Math.max(var, 1e-30),
                    r.name() + " variance " + full.stdDev() * full.stdDev() + " vs " + var);
            used++;
        }
        Check.ok(used > 0, "correlation rows");
    }

    public static void main(String[] args) throws Exception {
        java.util.logging.Logger.getLogger("com.ricemath.viewfactor").setLevel(java.util.logging.Level.OFF);
        List<Row> rows = rows();
        everyFunctionHasItsOverload();
        referenceTable(rows);
        errorsAreNamed();
        cornersAndLimits(rows);
        correlation(rows);
        Check.done("UncertainAllTest");
    }
}
