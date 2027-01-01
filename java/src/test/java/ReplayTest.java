import com.ricemath.viewfactor.ErrorKind;
import com.ricemath.viewfactor.MeasuredResult;
import com.ricemath.viewfactor.Rect;
import com.ricemath.viewfactor.RectF32;
import com.ricemath.viewfactor.ViewFactor;
import com.ricemath.viewfactor.ViewFactorException;
import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.Locale;

/** Replays the rows of the oracle fixtures of the repository through the Java methods. */
public final class ReplayTest {
    private ReplayTest() {
    }

    public static void main(String[] args) throws Exception {
        PolygonTest.run();
        int rows = replay("tests/fixtures/values.tsv", false);
        rows += replay("tests/fixtures/values_f32.tsv", true);
        Check.ok(rows > 1000, "rows replayed: " + rows);
        Check.done("ReplayTest (" + rows + " rows)");
    }

    static String camel(String snake) {
        String[] p = snake.split("_");
        StringBuilder b = new StringBuilder(p[0]);
        for (int i = 1; i < p.length; i++) {
            b.append(Character.toUpperCase(p[i].charAt(0))).append(p[i].substring(1));
        }
        return b.toString();
    }

    static double num(String s) {
        String t = s.toLowerCase(Locale.ROOT);
        return switch (t) {
            case "inf", "+inf", "infinity" -> Double.POSITIVE_INFINITY;
            case "-inf", "-infinity" -> Double.NEGATIVE_INFINITY;
            case "nan" -> Double.NaN;
            default -> Double.parseDouble(t);
        };
    }

    static Method find(String name, boolean single) {
        for (Method m : ViewFactor.class.getMethods()) {
            if (!m.getName().equals(name) || m.getParameterCount() == 0) {
                continue;
            }
            Class<?> first = m.getParameterTypes()[0];
            if (m.getReturnType() == MeasuredResult.class) {
                continue;
            }
            boolean isSingle = first == float.class || first == float[].class || first == RectF32.class;
            if (isSingle == single) {
                return m;
            }
        }
        return null;
    }

    static Object[] arguments(Method m, List<Double> v, boolean single) {
        Class<?>[] types = m.getParameterTypes();
        if (types[0] == double[].class) {
            double[] a = new double[v.size()];
            for (int i = 0; i < a.length; i++) {
                a[i] = v.get(i);
            }
            return new Object[] {a};
        }
        if (types[0] == float[].class) {
            float[] a = new float[v.size()];
            for (int i = 0; i < a.length; i++) {
                a[i] = (float) (double) v.get(i);
            }
            return new Object[] {a};
        }
        if (types[0] == Rect.class) {
            return new Object[] {new Rect(v.get(0), v.get(1), v.get(2), v.get(3)),
                new Rect(v.get(4), v.get(5), v.get(6), v.get(7)), v.get(8)};
        }
        if (types[0] == RectF32.class) {
            return new Object[] {new RectF32(f(v, 0), f(v, 1), f(v, 2), f(v, 3)),
                new RectF32(f(v, 4), f(v, 5), f(v, 6), f(v, 7)), f(v, 8)};
        }
        Object[] a = new Object[v.size()];
        for (int i = 0; i < a.length; i++) {
            a[i] = single ? (Object) f(v, i) : (Object) v.get(i);
        }
        return a;
    }

    static float f(List<Double> v, int i) {
        return (float) (double) v.get(i);
    }

    static int replay(String file, boolean single) throws Exception {
        double eps = single ? Math.scalb(1.0, -23) : Math.scalb(1.0, -52);
        List<String> header = null;
        int rows = 0;
        for (String line : Files.readAllLines(Path.of(file))) {
            if (line.isEmpty() || line.startsWith("#")) {
                continue;
            }
            String[] cells = line.split("\t", -1);
            if (header == null) {
                header = List.of(cells);
                continue;
            }
            String function = cells[header.indexOf("function")];
            String error = cells[header.indexOf("error")];
            List<Double> values = new ArrayList<>();
            for (int i = 1; i <= 9; i++) {
                String cell = cells[header.indexOf("a" + i)];
                if (!cell.equals("-")) {
                    values.add(num(cell));
                }
            }
            Method m = find(camel(function), single);
            if (m == null) {
                Check.ok(false, file + ": no Java method for " + function);
                continue;
            }
            rows++;
            String where = file + " " + function + " " + values;
            Object result = null;
            ViewFactorException thrown = null;
            try {
                result = m.invoke(null, arguments(m, values, single));
            } catch (InvocationTargetException e) {
                if (e.getCause() instanceof ViewFactorException v) {
                    thrown = v;
                } else {
                    throw e;
                }
            }
            if (!error.equals("-")) {
                boolean good = thrown != null;
                if (good && error.equals("NoValue")) {
                    good = thrown.kind() == ErrorKind.NO_VALUE;
                } else if (good && error.startsWith("InvalidInput:")) {
                    good = thrown.kind() == ErrorKind.INVALID_INPUT
                            && thrown.field().equals(error.substring("InvalidInput:".length()));
                }
                Check.ok(good, where + ": expected " + error + ", got " + thrown);
                continue;
            }
            Check.ok(thrown == null, where + ": unexpected " + thrown);
            if (thrown != null) {
                continue;
            }
            double y = ((Number) result).doubleValue();
            double o = num(cells[header.indexOf("o")]);
            double scale = num(cells[header.indexOf("scale")]);
            double bound = num(cells[header.indexOf("k")]) * eps * scale;
            Check.ok(Math.abs(y - o) <= bound && !Double.isNaN(y),
                    where + ": got " + y + " oracle " + o + " bound " + bound);
            String x = cells[header.indexOf("x")];
            if (!x.equals("-")) {
                double xv = num(x);
                Check.ok(Math.abs(y - xv) <= bound + Math.abs(xv - o), where + ": route X disagreement");
            }
        }
        return rows;
    }
}
