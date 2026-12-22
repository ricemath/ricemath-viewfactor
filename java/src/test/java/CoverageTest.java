import com.ricemath.viewfactor.Rect;
import com.ricemath.viewfactor.RectF32;
import com.ricemath.viewfactor.ViewFactor;
import java.lang.reflect.Method;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/**
 * Lists the functions of the C header. Each one needs a Java method, or an entry in the list of
 * functions without a Java method in java/README.md. Each Java method needs a section in the page.
 */
public final class CoverageTest {
    private CoverageTest() {
    }

    public static void main(String[] args) throws Exception {
        String header = Files.readString(Path.of("capi/include/ricemath_viewfactor.h"));
        String page = Files.readString(Path.of("java/README.md"));
        Matcher m = Pattern.compile("(?m)^(?:int32_t|const char \\*)\\s*rm_viewfactor_(\\w+)\\(").matcher(header);
        int count = 0;
        while (m.find()) {
            count++;
            String c = m.group(1);
            boolean single = c.endsWith("_f32");
            String base = single ? c.substring(0, c.length() - 4) : c;
            String name = ReplayTest.camel(base);
            boolean found = false;
            for (Method method : ViewFactor.class.getMethods()) {
                if (method.getName().equals(name) && method.getParameterCount() > 0) {
                    Class<?> first = method.getParameterTypes()[0];
                    boolean isSingle = first == float.class || first == float[].class || first == RectF32.class;
                    found |= isSingle == single || (first != double.class && first != double[].class
                            && first != Rect.class && first != float.class && first != float[].class
                            && first != RectF32.class);
                } else if (method.getName().equals(name)) {
                    found = true;
                }
            }
            boolean listed = page.contains("- `rm_viewfactor_" + c + "`:");
            Check.ok(found || listed, "rm_viewfactor_" + c + " has no Java method and no entry in the exception list");
        }
        Check.ok(count >= 100, "functions found in the header: " + count);
        for (Method method : ViewFactor.class.getMethods()) {
            if (method.getDeclaringClass() == ViewFactor.class) {
                Check.ok(page.contains("### " + method.getName() + "\n"),
                        "java/README.md has no section for " + method.getName());
            }
        }
        Check.done("CoverageTest (" + count + " header functions)");
    }
}
