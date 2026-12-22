import com.ricemath.viewfactor.ErrorKind;
import com.ricemath.viewfactor.ViewFactor;
import com.ricemath.viewfactor.ViewFactorException;
import java.util.ArrayList;
import java.util.List;

/** Four threads call the methods at the same time and get the same bits as one thread. */
public final class ThreadTest {
    private ThreadTest() {
    }

    public static void main(String[] args) throws Exception {
        long expected = Double.doubleToLongBits(ViewFactor.parallelRectangles(1.0, 2.0, 3.0));
        long expectedSingle = Float.floatToIntBits(ViewFactor.coaxialDisks(1.0f, 2.0f, 3.0f));
        List<Thread> threads = new ArrayList<>();
        for (int t = 0; t < 4; t++) {
            Thread thread = new Thread(() -> {
                for (int i = 0; i < 2000; i++) {
                    Check.ok(Double.doubleToLongBits(ViewFactor.parallelRectangles(1.0, 2.0, 3.0)) == expected,
                            "double result differs between threads");
                    Check.ok(Float.floatToIntBits(ViewFactor.coaxialDisks(1.0f, 2.0f, 3.0f)) == expectedSingle,
                            "float result differs between threads");
                    try {
                        ViewFactor.parallelRectangles(-1.0, 1.0, 1.0);
                        Check.ok(false, "no exception");
                    } catch (ViewFactorException e) {
                        Check.ok(e.kind() == ErrorKind.INVALID_INPUT && e.field().equals("a"),
                                "wrong error between threads");
                    }
                }
            });
            threads.add(thread);
            thread.start();
        }
        for (Thread thread : threads) {
            thread.join();
        }
        Check.done("ThreadTest");
    }
}
