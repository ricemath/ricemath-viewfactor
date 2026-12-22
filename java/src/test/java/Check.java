/** Counts the failures of one test program. */
final class Check {
    private static int failures;

    private Check() {
    }

    static synchronized void ok(boolean condition, String message) {
        if (!condition) {
            failures++;
            System.err.println("FAIL: " + message);
        }
    }

    static void done(String name) {
        if (failures > 0) {
            System.err.println(name + ": " + failures + " failures");
            System.exit(1);
        }
        System.out.println(name + ": ok");
    }
}
