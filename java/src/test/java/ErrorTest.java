import com.ricemath.viewfactor.ErrorKind;
import com.ricemath.viewfactor.Rect;
import com.ricemath.viewfactor.ViewFactor;
import com.ricemath.viewfactor.ViewFactorException;

/** Input that the library rejects gives a Java exception with the kind and the detail fields. */
public final class ErrorTest {
    private ErrorTest() {
    }

    public static void main(String[] args) {
        try {
            ViewFactor.parallelRectangles(-1.0, 1.0, 1.0);
            Check.ok(false, "no exception for a negative side");
        } catch (ViewFactorException e) {
            Check.ok(e.kind() == ErrorKind.INVALID_INPUT, "kind " + e.kind());
            Check.ok(e.field().equals("a"), "field " + e.field());
            Check.ok(!e.reason().isEmpty(), "reason is empty");
            Check.ok(e.position().isPresent() && e.position().getAsInt() == 0, "position " + e.position());
            Check.ok(e.getMessage().contains("INVALID_INPUT"), "message " + e.getMessage());
        }
        try {
            ViewFactor.reciprocity(0.1, 1.0, 1.0e-6);
            Check.ok(false, "no exception for a result that is not a number");
        } catch (ViewFactorException e) {
            Check.ok(e.kind() == ErrorKind.NO_VALUE, "kind " + e.kind());
        }
        try {
            ViewFactor.parallelRectanglesOffset(new Rect(0, 1, 0, 1), new Rect(0, 1, 0, 1), Double.NaN);
            Check.ok(false, "no exception for NaN");
        } catch (ViewFactorException e) {
            Check.ok(e.kind() == ErrorKind.INVALID_INPUT, "kind " + e.kind());
        }
        try {
            ViewFactor.summationRemainder(new double[] {Double.NaN});
            Check.ok(false, "no exception for a NaN item");
        } catch (ViewFactorException e) {
            Check.ok(e.kind() == ErrorKind.INVALID_INPUT, "kind " + e.kind());
        }
        try {
            ViewFactor.grayEnclosureHeatFlows(0, new double[0], new double[0], new double[0], new double[0]);
            Check.ok(false, "no exception for n = 0");
        } catch (ViewFactorException e) {
            Check.ok(e.kind() == ErrorKind.INVALID_INPUT, "kind " + e.kind());
        }
        double[] q = ViewFactor.grayEnclosureHeatFlows(1, new double[] {1.0}, new double[] {1.0},
                new double[] {1.0}, new double[] {10.0});
        Check.ok(q.length == 1 && Math.abs(q[0]) < 1.0e-12, "one black surface gives zero heat flow");
        double cube = ViewFactor.parallelRectangles(1.0, 1.0, 1.0);
        Check.ok(Math.abs(cube - 0.19982) < 1.0e-4, "unit cube opposite face " + cube);
        Check.ok(!ViewFactor.version().isEmpty(), "version");
        Check.done("ErrorTest");
    }
}
