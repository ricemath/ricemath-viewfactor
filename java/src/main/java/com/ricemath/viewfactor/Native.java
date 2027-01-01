package com.ricemath.viewfactor;

import java.io.IOException;
import java.io.InputStream;
import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.Linker;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.SymbolLookup;
import java.lang.foreign.ValueLayout;
import java.lang.invoke.MethodHandle;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.StandardCopyOption;
import java.util.ArrayList;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import java.util.OptionalDouble;
import java.util.OptionalLong;
import java.util.concurrent.ConcurrentHashMap;

/** Loads the C library and calls its functions. Each call uses one confined arena. */
@SuppressWarnings("restricted")
final class Native {
    static final String PROPERTY = "ricemath.viewfactor.lib";
    static final String ENVIRONMENT = "RICEMATH_VIEWFACTOR_LIB";

    private static final System.Logger LOGGER = System.getLogger("com.ricemath.viewfactor");
    private static final long DETAIL_SIZE = 208;
    private static final Linker LINKER = Linker.nativeLinker();
    private static final Map<String, MethodHandle> HANDLES = new ConcurrentHashMap<>();
    private static final SymbolLookup LOOKUP = open();

    /** A pointer to the items of an array, without a length. */
    record Ptr(Object array) {
    }

    /** A pointer and a length for an array that the library writes; the array is filled on success. */
    record Out(Object array) {
    }

    private Native() {
    }

    static String fileName() {
        String os = System.getProperty("os.name", "").toLowerCase(Locale.ROOT);
        if (os.contains("win")) {
            return "ricemath_viewfactor_capi.dll";
        }
        if (os.contains("mac")) {
            return "libricemath_viewfactor_capi.dylib";
        }
        return "libricemath_viewfactor_capi.so";
    }

    /** The platform name os-arch; the property ricemath.viewfactor.platform replaces it (for tests). */
    static String platform() {
        String forced = System.getProperty("ricemath.viewfactor.platform");
        if (forced != null && !forced.isEmpty()) {
            return forced;
        }
        String os = System.getProperty("os.name", "").toLowerCase(Locale.ROOT);
        String osName = os.contains("win") ? "windows" : os.contains("mac") ? "macos" : "linux";
        String arch = System.getProperty("os.arch", "").toLowerCase(Locale.ROOT);
        String archName = arch.equals("aarch64") || arch.equals("arm64") ? "aarch64"
                : arch.equals("amd64") || arch.equals("x86_64") ? "x86_64" : arch;
        return osName + "-" + archName;
    }

    /** Copies native/os-arch/file from the jar to a private temporary folder and loads it. */
    private static SymbolLookup fromJar(String name, List<String> tried) {
        String platform = platform();
        try (InputStream in = Native.class.getResourceAsStream("/native/" + platform + "/" + name)) {
            if (in == null) {
                tried.add("the jar holds no library for the platform " + platform);
                return null;
            }
            Path folder = Files.createTempDirectory("ricemath-viewfactor-");
            Path file = folder.resolve(name);
            Files.copy(in, file, StandardCopyOption.REPLACE_EXISTING);
            Runtime.getRuntime().addShutdownHook(new Thread(() -> {
                try {
                    Files.deleteIfExists(file);
                    Files.deleteIfExists(folder);
                } catch (IOException e) {
                    // The operating system removes the temporary folder later.
                }
            }));
            return tryPath(file.toString(), name, tried);
        } catch (IOException e) {
            tried.add("the library packed in the jar (" + e.getMessage() + ")");
            return null;
        }
    }

    private static SymbolLookup tryPath(String text, String name, List<String> tried) {
        Path path = Path.of(text);
        if (Files.isDirectory(path)) {
            path = path.resolve(name);
        }
        try {
            return SymbolLookup.libraryLookup(path, Arena.global());
        } catch (IllegalArgumentException | UnsupportedOperationException e) {
            tried.add(path.toString());
            return null;
        }
    }

    private static SymbolLookup open() {
        String name = fileName();
        List<String> tried = new ArrayList<>();
        SymbolLookup found = null;
        String property = System.getProperty(PROPERTY);
        if (property != null && !property.isEmpty()) {
            found = tryPath(property, name, tried);
        }
        String variable = System.getenv(ENVIRONMENT);
        if (found == null && variable != null && !variable.isEmpty()) {
            found = tryPath(variable, name, tried);
        }
        if (found == null) {
            found = fromJar(name, tried);
        }
        if (found == null) {
            try {
                found = SymbolLookup.libraryLookup(name, Arena.global());
            } catch (IllegalArgumentException e) {
                tried.add("the system library path (" + name + ")");
            }
        }
        if (found == null) {
            throw new UnsatisfiedLinkError("Cannot load the library file " + name
                    + " for the platform " + platform() + ". Set the system property " + PROPERTY + " or the environment variable "
                    + ENVIRONMENT + " to the path of the file " + name + ". Tried: " + String.join("; ", tried));
        }
        return found;
    }

    private static MethodHandle handle(String name, FunctionDescriptor descriptor) {
        return HANDLES.computeIfAbsent(name, key -> LINKER.downcallHandle(
                LOOKUP.find(key).orElseThrow(() -> new UnsatisfiedLinkError("The library has no function " + key)),
                descriptor));
    }

    static String version() {
        MethodHandle h = handle("rm_viewfactor_version", FunctionDescriptor.of(ValueLayout.ADDRESS));
        try {
            MemorySegment text = (MemorySegment) h.invokeWithArguments(List.of());
            return text.reinterpret(Long.MAX_VALUE).getString(0);
        } catch (RuntimeException | Error e) {
            throw e;
        } catch (Throwable e) {
            throw new IllegalStateException(e);
        }
    }

    static double callD(String name, double... a) {
        Object[] in = new Object[a.length];
        for (int i = 0; i < a.length; i++) {
            in[i] = a[i];
        }
        return (Double) invoke(name, in, 1);
    }

    static float callF(String name, float... a) {
        Object[] in = new Object[a.length];
        for (int i = 0; i < a.length; i++) {
            in[i] = a[i];
        }
        return (Float) invoke(name, in, 2);
    }

    static void require3(double[] a, String name) {
        if (a == null || a.length != 3) {
            throw new IllegalArgumentException(name + " needs exactly 3 items");
        }
    }

    static void require3(float[] a, String name) {
        if (a == null || a.length != 3) {
            throw new IllegalArgumentException(name + " needs exactly 3 items");
        }
    }

    private static MemorySegment room(Arena arena, long bytes, long align) {
        return arena.allocate(Math.max(8L, bytes), Math.max(8L, align));
    }

    private static MemorySegment copyIn(Arena arena, Object array) {
        if (array instanceof double[] v) {
            MemorySegment s = room(arena, 8L * v.length, 8);
            MemorySegment.copy(v, 0, s, ValueLayout.JAVA_DOUBLE, 0L, v.length);
            return s;
        }
        float[] v = (float[]) array;
        MemorySegment s = room(arena, 4L * v.length, 8);
        MemorySegment.copy(v, 0, s, ValueLayout.JAVA_FLOAT, 0L, v.length);
        return s;
    }

    private static int length(Object array) {
        return array instanceof double[] v ? v.length : ((float[]) array).length;
    }

    /**
     * Calls one function.
     *
     * @param name the C name
     * @param in the inputs in the order of the C signature, with a length after each slice
     * @param outKind 0 for no scalar result, 1/2 for double/float, 3/4 for five doubles/floats
     * @return the scalar result, or null
     */
    static Object invoke(String name, Object[] in, int outKind) {
        try (Arena arena = Arena.ofConfined()) {
            List<MemoryLayout> layouts = new ArrayList<>();
            List<Object> args = new ArrayList<>();
            List<Runnable> after = new ArrayList<>();
            for (Object o : in) {
                if (o == null) {
                    throw new NullPointerException("an argument of " + name + " is null");
                } else if (o instanceof Double d) {
                    layouts.add(ValueLayout.JAVA_DOUBLE);
                    args.add(d);
                } else if (o instanceof Float f) {
                    layouts.add(ValueLayout.JAVA_FLOAT);
                    args.add(f);
                } else if (o instanceof Integer i) {
                    layouts.add(ValueLayout.JAVA_INT);
                    args.add(i);
                } else if (o instanceof Long l) {
                    layouts.add(ValueLayout.JAVA_LONG);
                    args.add(l);
                } else if (o instanceof double[] || o instanceof float[]) {
                    layouts.add(ValueLayout.ADDRESS);
                    args.add(copyIn(arena, o));
                    layouts.add(ValueLayout.JAVA_LONG);
                    args.add((long) length(o));
                } else if (o instanceof Ptr p) {
                    layouts.add(ValueLayout.ADDRESS);
                    args.add(copyIn(arena, p.array()));
                } else if (o instanceof Out w) {
                    MemorySegment s = room(arena, 8L * length(w.array()), 8);
                    layouts.add(ValueLayout.ADDRESS);
                    args.add(s);
                    layouts.add(ValueLayout.JAVA_LONG);
                    args.add((long) length(w.array()));
                    after.add(() -> {
                        if (w.array() instanceof double[] v) {
                            MemorySegment.copy(s, ValueLayout.JAVA_DOUBLE, 0L, v, 0, v.length);
                        } else {
                            float[] v = (float[]) w.array();
                            MemorySegment.copy(s, ValueLayout.JAVA_FLOAT, 0L, v, 0, v.length);
                        }
                    });
                } else if (o instanceof Rect r) {
                    MemorySegment s = arena.allocate(32, 8);
                    s.set(ValueLayout.JAVA_DOUBLE, 0, r.x0());
                    s.set(ValueLayout.JAVA_DOUBLE, 8, r.x1());
                    s.set(ValueLayout.JAVA_DOUBLE, 16, r.y0());
                    s.set(ValueLayout.JAVA_DOUBLE, 24, r.y1());
                    layouts.add(ValueLayout.ADDRESS);
                    args.add(s);
                } else if (o instanceof RectF32 r) {
                    MemorySegment s = arena.allocate(16, 8);
                    s.set(ValueLayout.JAVA_FLOAT, 0, r.x0());
                    s.set(ValueLayout.JAVA_FLOAT, 4, r.x1());
                    s.set(ValueLayout.JAVA_FLOAT, 8, r.y0());
                    s.set(ValueLayout.JAVA_FLOAT, 12, r.y1());
                    layouts.add(ValueLayout.ADDRESS);
                    args.add(s);
                } else {
                    throw new IllegalArgumentException("unsupported argument type " + o.getClass());
                }
            }
            MemorySegment result = null;
            if (outKind == 1) {
                result = arena.allocate(ValueLayout.JAVA_DOUBLE);
            } else if (outKind == 2) {
                result = arena.allocate(ValueLayout.JAVA_FLOAT);
            } else if (outKind == 3 || outKind == 4) {
                result = arena.allocate(outKind == 3 ? 40 : 20, 8);
            }
            if (result != null) {
                layouts.add(ValueLayout.ADDRESS);
                args.add(result);
            }
            MemorySegment detail = arena.allocate(DETAIL_SIZE, 8);
            layouts.add(ValueLayout.ADDRESS);
            args.add(detail);
            FunctionDescriptor descriptor = FunctionDescriptor.of(ValueLayout.JAVA_INT,
                    layouts.toArray(new MemoryLayout[0]));
            int code;
            try {
                code = (Integer) handle(name, descriptor).invokeWithArguments(args);
            } catch (RuntimeException | Error e) {
                throw e;
            } catch (Throwable e) {
                throw new IllegalStateException(e);
            }
            if (code != 0) {
                throw failure(code, detail);
            }
            for (Runnable copy : after) {
                copy.run();
            }
            if (outKind == 1) {
                return result.get(ValueLayout.JAVA_DOUBLE, 0);
            }
            if (outKind == 2) {
                return result.get(ValueLayout.JAVA_FLOAT, 0);
            }
            if (outKind == 3) {
                return result.toArray(ValueLayout.JAVA_DOUBLE);
            }
            if (outKind == 4) {
                return result.toArray(ValueLayout.JAVA_FLOAT);
            }
            return null;
        }
    }

    /**
     * Calls one function of the family that ends in _propagate (double form, one real output).
     *
     * @param name the C name
     * @param names the names of the inputs, in order
     * @param value the nominal values
     * @param stdDev the standard deviations
     * @param corr the row-major correlation matrix, or null for the identity
     * @return the result, with a warning when the library reports near_limit
     */
    static MeasuredResult propagate(String name, String[] names, double[] value, double[] stdDev, double[] corr) {
        return propagate(name, names, value, stdDev, corr, -1);
    }

    /**
     * Calls one _propagate function that also takes a count of shields after the matrix.
     *
     * @param name the C name
     * @param names the names of the inputs, in order
     * @param value the nominal values
     * @param stdDev the standard deviations
     * @param corr the row-major correlation matrix, or null for the identity
     * @param shields the count that follows the matrix, or a negative number when the function has none
     * @return the result, with a warning when the library reports near_limit
     */
    static MeasuredResult propagate(String name, String[] names, double[] value, double[] stdDev, double[] corr,
            int shields) {
        int n = names.length;
        if (value == null || stdDev == null || value.length != n || stdDev.length != n) {
            throw new IllegalArgumentException(name + " needs exactly " + n + " values and std_devs");
        }
        if (corr != null && corr.length != n * n) {
            throw new IllegalArgumentException("the correlation matrix needs " + n * n + " items");
        }
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment v = copyIn(arena, value);
            MemorySegment sd = copyIn(arena, stdDev);
            MemorySegment c = corr == null ? MemorySegment.NULL : copyIn(arena, corr);
            MemorySegment outValue = arena.allocate(ValueLayout.JAVA_DOUBLE);
            MemorySegment outStd = arena.allocate(ValueLayout.JAVA_DOUBLE);
            MemorySegment outNote = arena.allocate(ValueLayout.JAVA_INT);
            MemorySegment grad = room(arena, 8L * n, 8);
            MemorySegment detail = arena.allocate(DETAIL_SIZE, 8);
            FunctionDescriptor descriptor = shields < 0
                    ? FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.ADDRESS, ValueLayout.ADDRESS,
                            ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS,
                            ValueLayout.ADDRESS, ValueLayout.ADDRESS)
                    : FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.ADDRESS, ValueLayout.ADDRESS,
                            ValueLayout.ADDRESS, ValueLayout.JAVA_INT, ValueLayout.ADDRESS, ValueLayout.ADDRESS,
                            ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS);
            int code;
            try {
                code = (Integer) (shields < 0
                        ? handle(name, descriptor).invokeWithArguments(v, sd, c, outValue, outStd, outNote, grad,
                                detail)
                        : handle(name, descriptor).invokeWithArguments(v, sd, c, shields, outValue, outStd, outNote,
                                grad, detail));
            } catch (RuntimeException | Error e) {
                throw e;
            } catch (Throwable e) {
                throw new IllegalStateException(e);
            }
            if (code != 0) {
                throw failure(code, detail);
            }
            double[] g = new double[n];
            MemorySegment.copy(grad, ValueLayout.JAVA_DOUBLE, 0L, g, 0, n);
            List<String> warnings = new ArrayList<>();
            int note = outNote.get(ValueLayout.JAVA_INT, 0);
            if (note != 0) {
                int position = (note >> 8) - 1;
                String text = "near_limit";
                if (position >= 0 && position < n) {
                    text += ": input " + names[position] + " is within 2 standard deviations of its limit";
                } else {
                    text += ": the result is at a seam of the formula";
                }
                warnings.add(text);
                LOGGER.log(System.Logger.Level.WARNING, name + ": " + text);
            }
            return new MeasuredResult(outValue.get(ValueLayout.JAVA_DOUBLE, 0), outStd.get(ValueLayout.JAVA_DOUBLE, 0),
                    g, warnings, null);
        }
    }

    private static String text(MemorySegment detail, long offset, int size) {
        byte[] bytes = new byte[size];
        int n = 0;
        while (n < size) {
            byte b = detail.get(ValueLayout.JAVA_BYTE, offset + n);
            if (b == 0) {
                break;
            }
            bytes[n++] = b;
        }
        return new String(bytes, 0, n, StandardCharsets.UTF_8);
    }

    private static ViewFactorException failure(int code, MemorySegment detail) {
        ErrorKind kind = ErrorKind.fromCode(code & 255);
        int position = (code >> 8) - 1;
        int set = detail.get(ValueLayout.JAVA_INT, 4);
        OptionalLong expected = (set & 1) != 0 ? OptionalLong.of(detail.get(ValueLayout.JAVA_LONG, 8))
                : OptionalLong.empty();
        OptionalLong found = (set & 2) != 0 ? OptionalLong.of(detail.get(ValueLayout.JAVA_LONG, 16))
                : OptionalLong.empty();
        OptionalLong index = (set & 4) != 0 ? OptionalLong.of(detail.get(ValueLayout.JAVA_LONG, 24))
                : OptionalLong.empty();
        OptionalDouble expectedValue = (set & 8) != 0 ? OptionalDouble.of(detail.get(ValueLayout.JAVA_DOUBLE, 32))
                : OptionalDouble.empty();
        OptionalDouble foundValue = (set & 16) != 0 ? OptionalDouble.of(detail.get(ValueLayout.JAVA_DOUBLE, 40))
                : OptionalDouble.empty();
        return new ViewFactorException(kind, position, text(detail, 48, 32), text(detail, 80, 128), expected, found,
                index, expectedValue, foundValue);
    }
}
