package com.ricemath.paraxial;

import java.io.IOException;
import java.nio.charset.StandardCharsets;

/** Checks the exception: input that the C library rejects, a null record, and a library that cannot be loaded. */
public final class ErrorTest {
    private ErrorTest() {
    }

    /**
     * Runs the test. With the argument {@code probe} it only tries to load the library and prints the message.
     *
     * @param args not used, or {@code probe}
     * @throws IOException when the child process fails
     * @throws InterruptedException when the child process is interrupted
     */
    public static void main(String[] args) throws IOException, InterruptedException {
        if (args.length == 1 && args[0].equals("probe")) {
            try {
                Paraxial.version();
                System.out.println("loaded");
            } catch (ParaxialException e) {
                System.out.println(e.kind() + " " + e.getMessage());
            }
            return;
        }
        Support t = new Support("ErrorTest");
        try {
            Paraxial.propagation(Double.NaN);
            t.check(false, "NaN distance accepted");
        } catch (ParaxialException e) {
            t.check(e.kind() == ParaxialException.Kind.INVALID_INPUT, "kind " + e.kind());
            t.check(e.field().equals("distance"), "field " + e.field());
            t.check(e.position() == 0, "position " + e.position());
            t.check(!e.reason().isEmpty(), "reason");
            t.check(e.getMessage().contains("distance"), "message " + e.getMessage());
        }
        t.check(Paraxial.propagation(2.0).b() == 2.0, "the process goes on after an error");
        try {
            Paraxial.thinLensImage(0.1f, Float.NaN);
            t.check(false, "NaN f32 accepted");
        } catch (ParaxialException e) {
            t.check(e.kind() == ParaxialException.Kind.INVALID_INPUT, "f32 kind " + e.kind());
        }
        try {
            Paraxial.systemMatrix(new Paraxial.RayMatrix[65]);
            t.check(false, "null element accepted");
        } catch (NullPointerException e) {
            t.check(true, "null element");
        }
        try {
            Paraxial.RayMatrix[] many = new Paraxial.RayMatrix[65];
            java.util.Arrays.fill(many, new Paraxial.RayMatrix(1.0, 0.0, 0.0, 1.0));
            Paraxial.systemMatrix(many);
            t.check(false, "65 elements accepted");
        } catch (ParaxialException e) {
            t.check(e.kind() == ParaxialException.Kind.INVALID_INPUT, "65 elements: " + e.kind());
        }
        t.check(Paraxial.version().length() > 0, "version");
        ProcessBuilder pb = new ProcessBuilder(Path_java(), "--enable-native-access=ALL-UNNAMED",
                "-Dricemath.paraxial.lib=/no/such/dir/libricemath_paraxial_capi.so", "-cp",
                System.getProperty("java.class.path"), "com.ricemath.paraxial.ErrorTest", "probe");
        pb.environment().remove(Native.ENVIRONMENT);
        pb.environment().put("LD_LIBRARY_PATH", "/no/such/dir");
        pb.redirectErrorStream(true);
        Process p = pb.start();
        String output = new String(p.getInputStream().readAllBytes(), StandardCharsets.UTF_8);
        p.waitFor();
        t.check(output.contains("LIBRARY_NOT_FOUND") && output.contains(Native.PROPERTY)
                && output.contains(Native.fileName()), "load message: " + output);
        System.exit(t.finish());
    }

    private static String Path_java() {
        return java.nio.file.Path.of(System.getProperty("java.home"), "bin", "java").toString();
    }
}
