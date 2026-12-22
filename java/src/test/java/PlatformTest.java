import com.ricemath.viewfactor.ViewFactor;

/** A platform that the jar does not hold gives an error that names the platform and the property. */
public final class PlatformTest {
    private PlatformTest() {
    }

    public static void main(String[] args) {
        System.setProperty("ricemath.viewfactor.platform", "plan9-riscv");
        try {
            ViewFactor.parallelRectangles(1.0, 1.0, 1.0);
        } catch (UnsatisfiedLinkError e) {
            String m = String.valueOf(e.getMessage());
            Check.ok(m.contains("plan9-riscv"), "platform named: " + m);
            Check.ok(m.contains("ricemath.viewfactor.lib"), "property named: " + m);
            Check.done("PlatformTest");
            return;
        }
        throw new AssertionError("no error");
    }
}
