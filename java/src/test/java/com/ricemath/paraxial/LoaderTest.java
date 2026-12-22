package com.ricemath.paraxial;

import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.List;
import java.util.concurrent.TimeUnit;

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
        for (boolean missing : new boolean[] {false, true}) {
            Path directory = Files.createTempDirectory("paraxial-loader-test-");
            try {
                List<String> command = new ArrayList<>(List.of(
                        Path.of(System.getProperty("java.home"), "bin", "java").toString(),
                        "--enable-native-access=ALL-UNNAMED", "-Djava.library.path=",
                        "-Djava.io.tmpdir=" + directory));
                if (missing) {
                    command.add("-Dos.arch=absent-architecture");
                }
                command.addAll(List.of("-cp", System.getProperty("java.class.path"),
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
                } else {
                    t.check(process.exitValue() == 0 && output.contains("loaded "), "jar load: " + output);
                }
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
