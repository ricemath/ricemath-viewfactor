import com.ricemath.viewfactor.ViewFactor;
import com.ricemath.viewfactor.ViewFactorException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Arrays;

/** Given oracle polygons, when called through Java, then all rows meet their bounds. */
public final class PolygonTest {
    private PolygonTest() {
    }

    public static void run() throws Exception {
        int rows = 0;
        for (String line : Files.readAllLines(Path.of("tests/fixtures/polygon.tsv"))) {
            if (!line.startsWith("polygon_view_factor\t")) continue;
            String[] fields = line.split("\t");
            double[] a = Arrays.stream(fields[3].split(" ")).mapToDouble(Double::parseDouble).toArray();
            double[] b = Arrays.stream(fields[4].split(" ")).mapToDouble(Double::parseDouble).toArray();
            double expected = Double.parseDouble(fields[5]);
            double[] result = ViewFactor.polygonViewFactor(a, b, 1e-8, 1e-10, 40, 2048);
            Check.ok(Math.abs(result[0] - expected) <= Double.parseDouble(fields[2]), fields[1]);
            Check.ok(Math.abs(result[0] * result[2] - result[1] * result[3]) < 1e-10, "reciprocity");
            float[] af = new float[a.length];
            float[] bf = new float[b.length];
            for (int i = 0; i < a.length; i++) af[i] = (float) a[i];
            for (int i = 0; i < b.length; i++) bf[i] = (float) b[i];
            float[] single = ViewFactor.polygonViewFactor(af, bf, 1e-4f, 1e-5f, 40, 2048);
            // Disk oracle coordinates are f64; replay the other shapes after float rounding.
            if (!fields[1].equals("disk64")) {
                Check.ok(Math.abs(single[0] - expected) < 1e-4, "single " + fields[1]);
            }
            rows++;
        }
        Check.ok(rows == 22, "polygon replay count");
        try {
            ViewFactor.polygonViewFactor(new double[3], new double[9], 1e-8, 1e-10, 40, 2048);
            Check.ok(false, "short polygon accepted");
        } catch (ViewFactorException e) {
            Check.ok(!e.field().isEmpty(), "polygon native error details");
        }
        try {
            ViewFactor.polygonViewFactor(new double[2], new double[9], 1e-8, 1e-10, 40, 2048);
            Check.ok(false, "incomplete coordinate triple accepted");
        } catch (IllegalArgumentException e) {
            Check.ok(e.getMessage().contains("triples"), "managed shape error");
        }
        Check.done("PolygonTest (22 rows, both precisions)");
    }
}
