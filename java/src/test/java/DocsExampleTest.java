import com.ricemath.viewfactor.ViewFactor;
import java.io.ByteArrayOutputStream;
import java.io.PrintStream;
import java.lang.reflect.Method;
import java.net.URL;
import java.net.URLClassLoader;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.List;
import java.util.regex.Matcher;
import java.util.regex.Pattern;
import javax.tools.JavaCompiler;
import javax.tools.ToolProvider;

/** Compiles and runs the two README examples and compares their output with the README. */
public final class DocsExampleTest {
    private DocsExampleTest() {
    }

    private static String run(Path dir, String source, String cls) throws Exception {
        Path file = dir.resolve(cls + ".java");
        Files.writeString(file, source);
        JavaCompiler javac = ToolProvider.getSystemJavaCompiler();
        String cp = System.getProperty("java.class.path");
        if (javac.run(null, null, null, "-cp", cp, "-d", dir.toString(), file.toString()) != 0) {
            throw new IllegalStateException("README example " + cls + " does not compile");
        }
        PrintStream old = System.out;
        ByteArrayOutputStream buf = new ByteArrayOutputStream();
        System.setOut(new PrintStream(buf, true));
        try (URLClassLoader loader = new URLClassLoader(new URL[] {dir.toUri().toURL()},
                DocsExampleTest.class.getClassLoader())) {
            Method main = loader.loadClass(cls).getMethod("main", String[].class);
            main.invoke(null, (Object) new String[0]);
        } finally {
            System.setOut(old);
        }
        return buf.toString();
    }

    public static void main(String[] args) throws Exception {
        String readme = Files.readString(Path.of("java/README.md"));
        Matcher m = Pattern.compile("```java\\n(.*?)```\\n\\n```text\\n(.*?)```", Pattern.DOTALL).matcher(readme);
        Path dir = Files.createTempDirectory("readme-example");
        List<String> classes = List.of("Example", "Uncertain");
        int n = 0;
        while (m.find()) {
            String out = run(dir, m.group(1), classes.get(n));
            if (!out.equals(m.group(2))) {
                throw new AssertionError("output differs for " + classes.get(n) + ":\n" + out);
            }
            n++;
        }
        if (n != 2) {
            throw new AssertionError("expected 2 README examples, found " + n);
        }
        double plain = ViewFactor.parallelRectangles(1.0, 1.0, 1.0);
        if (!Double.toString(plain).startsWith("0.1998")) {
            throw new AssertionError("plain value");
        }
        System.out.println("DocsExampleTest ok");
    }
}
