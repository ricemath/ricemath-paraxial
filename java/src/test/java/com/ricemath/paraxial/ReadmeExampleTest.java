package com.ricemath.paraxial;
/** Runs the two examples of java/README.md and checks that the page shows the output that they give. */
public final class ReadmeExampleTest {
    private ReadmeExampleTest() {
    }
    static String example() {
        Paraxial.RayMatrix lens = new Paraxial.RayMatrix(1.0, 0.0, -10.0, 1.0);
        Paraxial.Complex q = Paraxial.transformQ(lens, new Paraxial.Complex(0.0, 1.0));
        return String.format("transformQ: %.10g %.10g%n", q.re(), q.im());
    }
    static String errorExample() {
        StringBuilder out = new StringBuilder();
        try {
            Paraxial.propagation(Double.NaN);
        } catch (ParaxialException e) {
            out.append(String.format("kind: %s%n", e.kind()));
            out.append(String.format("field: %s; reason: %s%n", e.field(), e.reason()));
            out.append(String.format("position: %d%n", e.position()));
            out.append(String.format("error: %s%n", e.getMessage()));
        }
        return out.toString();
    }
    private static String section(String page) {
        int start = page.indexOf("## Numbers with an uncertainty");
        int end = page.indexOf("\n## ", start + 1);
        return page.substring(start, end < 0 ? page.length() : end);
    }
    private static String between(String text, String open, String close) {
        int a = text.indexOf(open) + open.length();
        return text.substring(a, text.indexOf(close, a));
    }
    /** Compiles the Java example of the uncertainty section (no other package) and gives what it prints. */
    static String uncertainExample(String page) throws Exception {
        String source = between(section(page), "```java\n", "```");
        java.nio.file.Path dir = java.nio.file.Files.createTempDirectory("readme-example");
        java.nio.file.Path file = dir.resolve("Uncertain.java");
        java.nio.file.Files.writeString(file, source);
        javax.tools.JavaCompiler compiler = javax.tools.ToolProvider.getSystemJavaCompiler();
        int status = compiler.run(null, null, null, "--release", "22", "-Xlint:all", "-Werror", "-cp",
                System.getProperty("java.class.path"), "-d", dir.toString(), file.toString());
        if (status != 0) {
            throw new IllegalStateException("the README example does not compile");
        }
        java.io.PrintStream old = System.out;
        java.io.ByteArrayOutputStream bytes = new java.io.ByteArrayOutputStream();
        try (java.net.URLClassLoader loader = new java.net.URLClassLoader(new java.net.URL[] {dir.toUri().toURL()},
                ReadmeExampleTest.class.getClassLoader())) {
            System.setOut(new java.io.PrintStream(bytes, true, "UTF-8"));
            loader.loadClass("Uncertain").getMethod("main", String[].class).invoke(null, (Object) new String[0]);
        } finally {
            System.setOut(old);
        }
        return bytes.toString("UTF-8");
    }
    /**
     * Runs the test.
     *
     * @param args {@code print} shows the output of the examples
     */
    public static void main(String[] args) throws Exception {
        if (args.length == 1 && args[0].equals("print")) {
            System.out.print(example());
            System.out.print("--\n");
            System.out.print(errorExample());
            System.out.print("--\n");
            System.out.print(uncertainExample(Support.read("java/README.md")));
            return;
        }
        Support t = new Support("ReadmeExampleTest");
        String page = Support.read("java/README.md");
        t.check(page.contains("```text\n" + example() + "```"), "README shows another output than the example gives");
        t.check(page.contains("```text\n" + errorExample() + "```"), "README shows another output than the error example gives");
        String run = uncertainExample(page);
        t.check(section(page).contains("```text\n" + run + "```"), "README shows another output than the uncertainty example gives");
        t.check(run.contains("same bits: true"), "the uncertain call gives other value bits than the plain call");
        System.exit(t.finish());
    }
}
