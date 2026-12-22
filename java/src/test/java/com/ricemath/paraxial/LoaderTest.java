package com.ricemath.paraxial;

import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.List;
import java.util.concurrent.TimeUnit;
import java.util.jar.JarEntry;
import java.util.jar.JarOutputStream;

/** Checks bundled loading, extraction cleanup, and an absent platform in fresh processes. */
public final class LoaderTest {
    private LoaderTest() {
    }
    /**
     * Runs the loader scenarios.
     * @param args {@code probe} in a child, otherwise unused
     * @throws Exception if a child or a temporary directory cannot be used
     */
    public static void main(String[] args) throws Exception {
        if (args.length > 0) {
            try {
                System.out.println("loaded " + Paraxial.version());
            } catch (ParaxialException e) {
                System.out.println(e.getMessage());
                System.exit(2);
            }
            return;
        }
        Support t = new Support("LoaderTest");
        String os = System.getProperty("os.name");
        String arch = System.getProperty("os.arch");
        try {
            for (String system : List.of("Linux", "Mac OS X", "Darwin", "Windows 11", "FreeBSD")) {
                System.setProperty("os.name", system);
                String expected = switch (system) {
                    case "Linux" -> "linux";
                    case "Mac OS X", "Darwin" -> "macos";
                    case "Windows 11" -> "windows";
                    default -> "freebsd";
                };
                for (String architecture : List.of("amd64", "x86_64", "arm64", "aarch64")) {
                    System.setProperty("os.arch", architecture);
                    String suffix = architecture.equals("amd64") || architecture.equals("x86_64")
                            ? "x86_64" : "aarch64";
                    t.check(Native.platform().equals(expected + "-" + suffix), "platform alias");
                }
            }
        } finally {
            System.setProperty("os.name", os);
            System.setProperty("os.arch", arch);
        }
        for (int scenario = 0; scenario < 3; scenario++) {
            boolean missing = scenario == 1;
            boolean corrupt = scenario == 2;
            Path directory = Files.createTempDirectory("paraxial-loader-test-");
            try {
                List<String> command = new ArrayList<>(List.of(
                        Path.of(System.getProperty("java.home"), "bin", "java").toString(),
                        "--enable-native-access=ALL-UNNAMED", "-Djava.library.path=",
                        "-Djava.io.tmpdir=" + directory));
                if (missing) {
                    command.add("-Dos.arch=absent-architecture");
                }
                String classpath = System.getProperty("java.class.path");
                Path invalid = directory.resolve("invalid.jar");
                if (corrupt) {
                    try (JarOutputStream jar = new JarOutputStream(Files.newOutputStream(invalid))) {
                        jar.putNextEntry(new JarEntry("native/" + Native.platform() + "/" + Native.fileName()));
                        jar.write(new byte[] {0});
                        jar.closeEntry();
                    }
                    classpath = invalid + java.io.File.pathSeparator + classpath;
                }
                command.addAll(List.of("-cp", classpath,
                        LoaderTest.class.getName(), "probe"));
                ProcessBuilder builder = new ProcessBuilder(command).redirectErrorStream(true);
                for (String key : List.of(Native.ENVIRONMENT, "LD_LIBRARY_PATH", "DYLD_LIBRARY_PATH",
                        "JAVA_TOOL_OPTIONS", "_JAVA_OPTIONS", "JDK_JAVA_OPTIONS")) {
                    builder.environment().remove(key);
                }
                Process process = builder.start();
                boolean finished = process.waitFor(15, TimeUnit.SECONDS);
                if (!finished) {
                    process.destroyForcibly();
                    throw new IllegalStateException("loader child timed out");
                }
                String output = new String(process.getInputStream().readAllBytes(), StandardCharsets.UTF_8);
                if (missing) {
                    t.check(process.exitValue() == 2 && output.contains("absent-architecture")
                            && output.contains(Native.PROPERTY), "missing platform: " + output);
                } else if (corrupt) {
                    t.check(process.exitValue() == 2 && output.contains("cannot be loaded"),
                            "invalid bundled library: " + output);
                } else {
                    t.check(process.exitValue() == 0 && output.contains("loaded "), "jar load: " + output);
                }
                Files.deleteIfExists(invalid);
                try (var files = Files.list(directory)) {
                    t.check(files.findAny().isEmpty(), "extraction removed after process exit");
                }
            } finally {
                try (var files = Files.walk(directory)) {
                    for (Path file : files.sorted(java.util.Comparator.reverseOrder()).toList()) {
                        Files.delete(file);
                    }
                }
            }
        }
        System.exit(t.finish());
    }
}
