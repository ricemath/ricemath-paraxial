package com.ricemath.paraxial;
import java.lang.reflect.Method;
import java.lang.reflect.Modifier;
import java.util.ArrayList;
import java.util.HashSet;
import java.util.List;
import java.util.Set;
import java.util.logging.Handler;
import java.util.logging.Level;
import java.util.logging.LogRecord;
import java.util.regex.Matcher;
import java.util.regex.Pattern;
/** Checks Measured, Propagated and the Propagate methods. */
public final class UncertainTest {
    private UncertainTest() {
    }
    private static String camel(String snake) {
        String[] p = snake.split("_");
        StringBuilder b = new StringBuilder(p[0]);
        for (int i = 1; i < p.length; i++) {
            b.append(Character.toUpperCase(p[i].charAt(0))).append(p[i].substring(1));
        }
        return b.toString();
    }
    private static ParaxialException.Kind kindOf(Runnable r) {
        try {
            r.run();
        } catch (ParaxialException e) {
            return e.kind();
        }
        return null;
    }
    /**
     * Runs the test.
     *
     * @param args not used
     */
    public static void main(String[] args) {
        Support t = new Support("UncertainTest");
        double[] bad = {-1.0, Double.POSITIVE_INFINITY, Double.NaN};
        for (double s : bad) {
            t.check(kindOf(() -> new Measured(1.0, s)) == ParaxialException.Kind.INVALID_STD_DEV, "refuse " + s);
        }
        try {
            new Measured(1.0, -1.0);
        } catch (ParaxialException e) {
            t.check(e.getMessage().contains("std_dev"), "the message names std_dev");
        }
        t.check(Measured.exact(2.5).stdDev() == 0.0 && Measured.exact(2.5).value() == 2.5, "exact");
        // Every function of the scope document has a Propagate method.
        Matcher rows = Pattern.compile("(?m)^\\| `\\w+::(\\w+)` \\| In scope").matcher(Support.read("docs/uncertainty-scope.md"));
        Set<String> methods = new HashSet<>();
        for (Method m : ParaxialUncertain.class.getDeclaredMethods()) {
            if (Modifier.isPublic(m.getModifiers())) {
                methods.add(m.getName());
            }
        }
        int scope = 0;
        while (rows.find()) {
            scope++;
            t.check(methods.contains(camel(rows.group(1)) + "Propagate"), "no method for " + rows.group(1));
        }
        t.check(scope > 40 && methods.size() >= scope, "scope rows: " + scope + ", methods: " + methods.size());
        // Exact inputs give the plain value, bit for bit.
        double[] v = {1.0e-3, 633e-9, 1.0};
        double[] zero = {0, 0, 0};
        Propagated exact = ParaxialUncertain.rayleighRangePropagate(v, zero, null);
        t.check(Double.doubleToRawLongBits(exact.value()) == Double.doubleToRawLongBits(Paraxial.rayleighRange(v[0], v[1], v[2])),
                "exact value bits");
        t.check(exact.stdDev() == 0.0 && exact.warnings().isEmpty(), "exact std dev");
        RayMatrixHolder.check(t);
        // Correlation changes the standard deviation, and the gradient agrees with it.
        double[] u = {1.0e-5, 2.0e-9, 0.01};
        double[][] r = {{1, 0.5, -0.25}, {0.5, 1, 0.1}, {-0.25, 0.1, 1}};
        double[][] identity = {{1, 0, 0}, {0, 1, 0}, {0, 0, 1}};
        Propagated withR = ParaxialUncertain.rayleighRangePropagate(v, u, r);
        Propagated none = ParaxialUncertain.rayleighRangePropagate(v, u, null);
        Propagated withI = ParaxialUncertain.rayleighRangePropagate(v, u, identity);
        t.check(Math.abs(withR.stdDev() * withR.stdDev() - variance(withR.gradient()[0], u, r)) <= 1e-12 * withR.stdDev() * withR.stdDev(),
                "correlated variance");
        t.check(Math.abs(none.stdDev() * none.stdDev() - variance(none.gradient()[0], u, identity)) <= 1e-12 * none.stdDev() * none.stdDev(),
                "identity variance");
        t.check(Double.doubleToRawLongBits(none.stdDev()) == Double.doubleToRawLongBits(withI.stdDev()), "null is the identity");
        t.check(withR.stdDev() != none.stdDev(), "correlation changes the result");
        // Near limit: one result, one warning, one log record.
        List<LogRecord> logged = new ArrayList<>();
        java.util.logging.Logger jul = java.util.logging.Logger.getLogger("com.ricemath.paraxial");
        Handler handler = new Handler() {
            @Override
            public void publish(LogRecord record) {
                logged.add(record);
            }
            @Override
            public void flush() {
            }
            @Override
            public void close() {
            }
        };
        jul.addHandler(handler);
        Propagated near = ParaxialUncertain.rayleighRangePropagate(v, new double[] {6e-4, 0, 0}, null);
        jul.removeHandler(handler);
        t.check(near.warnings().size() == 1 && near.warnings().get(0).contains("near_limit")
                && near.warnings().get(0).contains("waist_radius"), "near_limit warning: " + near.warnings());
        t.check(near.toString().contains("near_limit") && near.toString().contains("waist_radius"), "toString shows the warning");
        t.check(near.stdDev() > 0.0, "the full result is given");
        t.check(logged.size() == 1 && logged.get(0).getLevel() == Level.WARNING, "one WARNING: " + logged.size());
        // C errors become exceptions of the binding.
        t.check(kindOf(() -> ParaxialUncertain.rayleighRangePropagate(v, new double[] {-1, 0, 0}, null))
                == ParaxialException.Kind.INVALID_STD_DEV, "negative std dev");
        t.check(kindOf(() -> ParaxialUncertain.rayleighRangePropagate(new double[] {-1, 1, 1}, zero, null))
                == ParaxialException.Kind.INVALID_INPUT, "input out of range");
        t.check(kindOf(() -> ParaxialUncertain.rayleighRangePropagate(v, new double[] {1, 0}, null))
                == ParaxialException.Kind.INVALID_INPUT, "wrong length");
        try {
            ParaxialUncertain.rayleighRangePropagate(v, new double[] {Double.NaN, 0, 0}, null);
            t.check(false, "NaN std dev is refused");
        } catch (ParaxialException e) {
            t.check(e.getMessage().contains("std_dev"), "the message names std_dev: " + e.getMessage());
        }
        // An unavailable output is not silent; the others can be read.
        Propagated partial = new Propagated(List.of("a", "b"), List.of("x", "y"), new double[] {Double.NaN, 3.0},
                new double[] {Double.NaN, 0.5}, new double[][] {{0, 0}, {1, 1}}, new int[] {2 + 256 * 2, 0});
        t.check(!partial.isAvailable(0) && partial.isAvailable(1) && partial.isAvailable("b"), "availability");
        t.check(kindOf(() -> partial.value(0)) == ParaxialException.Kind.UNAVAILABLE_OUTPUT, "reading throws");
        t.check(partial.value(1) == 3.0 && partial.stdDev(1) == 0.5, "other output readable");
        t.check(partial.warnings().get(0).contains("y"), "warning names the input");
        System.exit(t.finish());
    }
    private static double variance(double[] g, double[] u, double[][] r) {
        double s = 0;
        for (int i = 0; i < g.length; i++) {
            for (int j = 0; j < g.length; j++) {
                s += g[i] * g[j] * u[i] * u[j] * r[i][j];
            }
        }
        return s;
    }
    /** Checks a function with a record result and one with two outputs. */
    private static final class RayMatrixHolder {
        static void check(Support t) {
            Propagated m = ParaxialUncertain.thinLensPropagate(new double[] {0.5}, new double[] {0}, null);
            Paraxial.RayMatrix plain = Paraxial.thinLens(0.5);
            t.check(m.outputs().size() == 4 && m.value(0) == plain.a() && m.value(2) == plain.c() && m.value(3) == plain.d(),
                    "thin lens matrix");
            Propagated p = ParaxialUncertain.propagationPropagate(new double[] {2.0}, new double[] {0.1}, new double[][] {{1}});
            t.check(p.gradient().length == 4 && p.gradient()[0].length == 1 && p.stdDev(1) > 0.0, "gradient shape");
        }
    }
}
