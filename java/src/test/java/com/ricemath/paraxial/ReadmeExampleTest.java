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

    /**
     * Runs the test.
     *
     * @param args {@code print} shows the output of the examples
     */
    public static void main(String[] args) {
        if (args.length == 1 && args[0].equals("print")) {
            System.out.print(example());
            System.out.print("--\n");
            System.out.print(errorExample());
            return;
        }
        Support t = new Support("ReadmeExampleTest");
        String page = Support.read("java/README.md");
        t.check(page.contains("```text\n" + example() + "```"), "README shows another output than the example gives");
        t.check(page.contains("```text\n" + errorExample() + "```"), "README shows another output than the error example gives");
        System.exit(t.finish());
    }
}
