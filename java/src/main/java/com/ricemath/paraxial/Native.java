package com.ricemath.paraxial;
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
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import java.util.Objects;
import java.util.concurrent.ConcurrentHashMap;
/** Loads the C library and calls its functions. Nothing is kept after a call. */
@SuppressWarnings("restricted")
final class Native {
    static final String PROPERTY = "ricemath.paraxial.lib";
    static final String ENVIRONMENT = "RICEMATH_PARAXIAL_LIB";
    private static final long DETAIL_SIZE = 208;
    private static final Map<String, MethodHandle> HANDLES = new ConcurrentHashMap<>();
    private static SymbolLookup lookup;
    private Native() {
    }
    /** Gives the file name of the C library on this system. */
    static String fileName() {
        String os = System.getProperty("os.name", "").toLowerCase(Locale.ROOT);
        if (os.startsWith("windows")) {
            return "ricemath_paraxial_capi.dll";
        }
        return os.contains("mac") || os.contains("darwin") ? "libricemath_paraxial_capi.dylib" : "libricemath_paraxial_capi.so";
    }
    static String platform() {
        String os = System.getProperty("os.name", "").toLowerCase(Locale.ROOT);
        String arch = System.getProperty("os.arch", "").toLowerCase(Locale.ROOT);
        String name = os.startsWith("windows") ? "windows"
                : os.contains("mac") || os.contains("darwin") ? "macos"
                : os.contains("linux") ? "linux" : os.replace(' ', '-');
        String architecture = switch (arch) {
            case "amd64", "x86_64" -> "x86_64";
            case "arm64", "aarch64" -> "aarch64";
            default -> arch;
        };
        return name + "-" + architecture;
    }
    private static SymbolLookup tryPath(String path, String origin, List<String> failures) {
        try {
            return SymbolLookup.libraryLookup(Path.of(path), Arena.global());
        } catch (IllegalArgumentException e) {
            failures.add(origin + " " + path + " cannot be loaded");
            return null;
        }
    }
    private static SymbolLookup fromJar(List<String> failures) {
        String resource = "/native/" + platform() + "/" + fileName();
        Path directory = null;
        Arena arena = null;
        try (InputStream in = Native.class.getResourceAsStream(resource)) {
            if (in == null) {
                failures.add("the jar has no " + resource);
                return null;
            }
            // createTempDirectory is owner-only on POSIX and inherits the user's ACL on Windows.
            directory = Files.createTempDirectory("ricemath-paraxial-");
            Path file = directory.resolve(fileName());
            Files.copy(in, file);
            arena = Arena.ofShared();
            SymbolLookup loaded = SymbolLookup.libraryLookup(file, arena);
            Arena libraryArena = arena;
            Path folder = directory;
            Runtime.getRuntime().addShutdownHook(new Thread(() -> {
                // Unload first so that Windows permits deletion of the DLL.
                libraryArena.close();
                removeExtraction(folder);
            }, "ricemath-paraxial-cleanup"));
            return loaded;
        } catch (IOException | IllegalArgumentException e) {
            if (arena != null) {
                arena.close();
            }
            if (directory != null) {
                removeExtraction(directory);
            }
            failures.add("the library in the jar cannot be loaded: " + e.getMessage());
            return null;
        }
    }
    private static void removeExtraction(Path directory) {
        try {
            Files.deleteIfExists(directory.resolve(fileName()));
            Files.deleteIfExists(directory);
        } catch (IOException e) {
            directory.toFile().deleteOnExit();
            directory.resolve(fileName()).toFile().deleteOnExit();
        }
    }
    private static synchronized SymbolLookup lookup() {
        if (lookup != null) {
            return lookup;
        }
        List<String> failures = new ArrayList<>();
        SymbolLookup found = null;
        String property = System.getProperty(PROPERTY);
        if (property != null && !property.isEmpty()) {
            found = tryPath(property, "system property " + PROPERTY, failures);
        }
        String environment = System.getenv(ENVIRONMENT);
        if (found == null && environment != null && !environment.isEmpty()) {
            found = tryPath(environment, "environment variable " + ENVIRONMENT, failures);
        }
        if (found == null) {
            found = fromJar(failures);
        }
        if (found == null) {
            try {
                found = SymbolLookup.libraryLookup(fileName(), Arena.global());
            } catch (IllegalArgumentException e) {
                failures.add("the system library path has no " + fileName());
            }
        }
        if (found == null) {
            throw ParaxialException.load("cannot load the C library. Set the system property " + PROPERTY
                    + " or the environment variable " + ENVIRONMENT + " to the file " + fileName() + ". "
                    + String.join("; ", failures));
        }
        lookup = found;
        return found;
    }
    private static MemoryLayout layoutOf(Object arg) {
        if (arg instanceof Double) {
            return ValueLayout.JAVA_DOUBLE;
        } else if (arg instanceof Float) {
            return ValueLayout.JAVA_FLOAT;
        } else if (arg instanceof Integer) {
            return ValueLayout.JAVA_INT;
        } else if (arg instanceof Long) {
            return ValueLayout.JAVA_LONG;
        }
        return ValueLayout.ADDRESS;
    }
    private static MethodHandle create(String name, Object[] args) {
        MemoryLayout[] layouts = new MemoryLayout[args.length];
        for (int i = 0; i < args.length; i++) {
            layouts[i] = layoutOf(args[i]);
        }
        MemorySegment symbol = lookup().find(name).orElseThrow(
                () -> ParaxialException.load("the C library has no symbol " + name));
        return Linker.nativeLinker().downcallHandle(symbol, FunctionDescriptor.of(ValueLayout.JAVA_INT, layouts));
    }
    private static int invokeInt(String name, Object[] args) {
        MethodHandle handle = HANDLES.computeIfAbsent(name, n -> create(n, args));
        try {
            return (int) handle.invokeWithArguments(args);
        } catch (RuntimeException | Error e) {
            throw e;
        } catch (Throwable t) {
            throw new IllegalStateException(t);
        }
    }
    /** Calls a function of the C library. The detail pointer goes last. Throws when the status is not zero. */
    static void call(Arena arena, String name, Object... args) {
        Object[] all = java.util.Arrays.copyOf(args, args.length + 1);
        MemorySegment detail = arena.allocate(DETAIL_SIZE, 8);
        all[args.length] = detail;
        int status = invokeInt(name, all);
        if (status != 0) {
            ParaxialException e = error(status, detail);
            if (e.kind() == ParaxialException.Kind.INVALID_INPUT && e.field().equals("std_dev")) {
                e = retag(e, ParaxialException.Kind.INVALID_STD_DEV);
            } else if (e.kind() == ParaxialException.Kind.NO_VALUE && name.endsWith("_propagate")) {
                e = retag(e, ParaxialException.Kind.NO_OUTPUT);
            }
            throw e;
        }
    }
    private static ParaxialException retag(ParaxialException e, ParaxialException.Kind kind) {
        return new ParaxialException(kind, e.position(), 0, 0, 0, 0, 0, 0, e.field(), e.reason());
    }
    private static String text(MemorySegment detail, long offset, long size) {
        return detail.asSlice(offset, size).getString(0);
    }
    private static ParaxialException error(int status, MemorySegment d) {
        int number = invokeInt("rm_paraxial_error_kind", new Object[] {status});
        ParaxialException.Kind kind = switch (number) {
            case 1 -> ParaxialException.Kind.INVALID_INPUT;
            case 2 -> ParaxialException.Kind.NO_VALUE;
            case 3 -> ParaxialException.Kind.NULL_POINTER;
            case 4 -> ParaxialException.Kind.PANIC;
            default -> ParaxialException.Kind.UNKNOWN_ERROR;
        };
        int position = (status >> 8) - 1;
        return new ParaxialException(kind, position, d.get(ValueLayout.JAVA_INT, 4),
                d.get(ValueLayout.JAVA_LONG, 8), d.get(ValueLayout.JAVA_LONG, 16), d.get(ValueLayout.JAVA_LONG, 24),
                d.get(ValueLayout.JAVA_DOUBLE, 32), d.get(ValueLayout.JAVA_DOUBLE, 40),
                text(d, 48, 32), text(d, 80, 128));
    }
    static String version() {
        try {
            MemorySegment symbol = lookup().find("rm_paraxial_version").orElseThrow(
                    () -> ParaxialException.load("the C library has no symbol rm_paraxial_version"));
            MethodHandle handle = Linker.nativeLinker().downcallHandle(symbol,
                    FunctionDescriptor.of(ValueLayout.ADDRESS));
            MemorySegment text = (MemorySegment) handle.invokeExact();
            return Objects.requireNonNull(text).reinterpret(256).getString(0);
        } catch (RuntimeException | Error e) {
            throw e;
        } catch (Throwable t) {
            throw new IllegalStateException(t);
        }
    }
}
