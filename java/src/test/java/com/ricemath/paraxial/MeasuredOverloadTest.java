package com.ricemath.paraxial;
import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.lang.reflect.Modifier;
import java.util.ArrayList;
import java.util.List;
import java.util.regex.Matcher;
import java.util.regex.Pattern;
/**
 * Checks the overloads of the plain methods that take Measured arguments: the plain calls stay unambiguous, each
 * function in scope has an overload, exact inputs give the plain bits, the reference table agrees, and the
 * warnings and errors name the reason.
 */
public final class MeasuredOverloadTest {
    private MeasuredOverloadTest() {
    }
    private static String camel(String snake) {
        String[] p = snake.split("_");
        StringBuilder b = new StringBuilder(p[0]);
        for (int i = 1; i < p.length; i++) {
            b.append(Character.toUpperCase(p[i].charAt(0))).append(p[i].substring(1));
        }
        return b.toString();
    }
    private static Method overload(String name) {
        Method found = null;
        for (Method m : Paraxial.class.getDeclaredMethods()) {
            if (Modifier.isPublic(m.getModifiers()) && m.getName().equals(camel(name))
                    && m.getReturnType() == Propagated.class) {
                found = m;
            }
        }
        return found;
    }
    private static Propagated call(Method m, double[] values, double[] devs, int[] extra) throws Exception {
        Object[] args = new Object[m.getParameterCount()];
        for (int i = 0; i < args.length; i++) {
            Class<?> c = m.getParameterTypes()[i];
            args[i] = c == Measured.class ? new Measured(values[i], devs[i]) : (Object) extra[i - measuredCount(m)];
        }
        try {
            return (Propagated) m.invoke(null, args);
        } catch (InvocationTargetException e) {
            if (e.getCause() instanceof RuntimeException r) {
                throw r;
            }
            throw e;
        }
    }
    private static int measuredCount(Method m) {
        int n = 0;
        for (Class<?> c : m.getParameterTypes()) {
            n += c == Measured.class ? 1 : 0;
        }
        return n;
    }
    private static int[] extraOf(String name) {
        return name.equals("matrix_power") ? new int[] {3} : new int[] {1, 2};
    }
    private static boolean raw(double a, double b) {
        return Double.doubleToRawLongBits(a) == Double.doubleToRawLongBits(b);
    }
    /**
     * Runs the test.
     *
     * @param args not used
     * @throws Exception when a call fails in a way the test does not expect
     */
    public static void main(String[] args) throws Exception {
        Support t = new Support("MeasuredOverloadTest");
        plainCalls(t);
        List<String> scope = new ArrayList<>();
        Matcher rows = Pattern.compile("(?m)^\\| `\\w+::(\\w+)` \\| In scope").matcher(Support.read("docs/uncertainty-scope.md"));
        while (rows.find()) {
            scope.add(rows.group(1));
        }
        t.check(scope.size() > 40, "scope rows: " + scope.size());
        for (String name : scope) {
            Method m = overload(name);
            t.check(m != null, "no overload of " + name);
            if (m == null) {
                continue;
            }
            Method p = null;
            for (Method q : ParaxialUncertain.class.getDeclaredMethods()) {
                if (q.getName().equals(camel(name) + "Propagate")) {
                    p = q;
                }
            }
            int measured = 0;
            for (Class<?> c : m.getParameterTypes()) {
                t.check(c == Measured.class || c == int.class, name + ": argument type " + c);
                measured += c == Measured.class ? 1 : 0;
            }
            int ints = m.getParameterCount() - measured;
            t.check(p != null && ints == p.getParameterCount() - 3, name + ": number of exact integer inputs");
        }
        exact(t, scope);
        reference(t);
        warnings(t);
        System.exit(t.finish());
    }
    private static void plainCalls(Support t) {
        // These calls have no cast: a compile error here means that an overload became ambiguous.
        t.check(raw(Paraxial.rayleighRange(1.0e-3, 633e-9, 1.0), Paraxial.rayleighRange(1.0e-3, 633e-9, 1.0)), "double");
        float f = Paraxial.rayleighRange(1.0e-3f, 633e-9f, 1.0f);
        t.check(f > 0.0f, "float");
        t.check(Paraxial.propagation(0.5).a() == 1.0 && Paraxial.propagation(0.5f).a() == 1.0f, "propagation");
        t.check(Paraxial.thinLens(0.1).c() < 0.0 && Paraxial.thinLens(0.1f).c() < 0.0f, "thin lens");
        t.check(Paraxial.curvedInterface(2.0, 1.0, 1.5).d() > 0.0 && Paraxial.curvedInterface(2.0f, 1.0f, 1.5f).d() > 0.0f,
                "curved interface");
        t.check(Paraxial.beamRadius(1e-3, 0.5, 0.3) > 0.0 && Paraxial.beamRadius(1e-3f, 0.5f, 0.3f) > 0.0f, "beam radius");
        t.check(Paraxial.gouyPhase(0.5, 0.3) > 0.0 && Paraxial.gouyPhase(0.5f, 0.3f) > 0.0f, "gouy phase");
        t.check(Paraxial.gParameter(1.0, 2.0) < 1.0 && Paraxial.gParameter(1.0f, 2.0f) < 1.0f, "g parameter");
        t.check(Paraxial.thinLensImage(0.1, 0.3).distance() > 0.0 && Paraxial.thinLensImage(0.1f, 0.3f).distance() > 0.0f,
                "thin lens image");
        t.check(Paraxial.determinant(Paraxial.propagation(0.5)) > 0.0, "determinant");
    }
    private static void exact(Support t, List<String> scope) throws Exception {
        // Exact inputs: stdDev 0 and no warning, and the value has the bits of the plain call.
        double[] v = {1.0e-3, 633e-9, 1.0};
        Method m = overload("rayleigh_range");
        Propagated r = call(m, v, new double[3], new int[0]);
        t.check(raw(r.value(), Paraxial.rayleighRange(v[0], v[1], v[2])) && r.stdDev() == 0.0, "rayleigh_range exact");
        Propagated q = call(overload("beam_radius"), new double[] {1e-3, 0.5, 0.3}, new double[3], new int[0]);
        t.check(raw(q.value(), Paraxial.beamRadius(1e-3, 0.5, 0.3)) && q.stdDev() == 0.0, "beam_radius exact");
        Propagated p = call(overload("propagation"), new double[] {0.5}, new double[1], new int[0]);
        Paraxial.RayMatrix pm = Paraxial.propagation(0.5);
        t.check(raw(p.value(0), pm.a()) && raw(p.value(1), pm.b()) && raw(p.value(2), pm.c()) && raw(p.value(3), pm.d()),
                "propagation exact");
        Propagated s = call(overload("thin_lens_image"), new double[] {0.1, 0.3}, new double[2], new int[0]);
        Paraxial.Image image = Paraxial.thinLensImage(0.1, 0.3);
        t.check(raw(s.value(0), image.distance()) && raw(s.value(1), image.magnification()) && s.stdDev(0) == 0.0,
                "thin_lens_image exact");
        for (String name : scope) {
            double[] sample = Calls.SAMPLES.get(name);
            Method o = overload(name);
            if (sample == null || o == null) {
                continue;
            }
            try {
                Propagated e = call(o, sample, new double[sample.length], extraOf(name));
                for (int i = 0; i < e.values().length; i++) {
                    t.check(e.isAvailable(i) && e.stdDev(i) == 0.0, name + ": exact std dev " + i);
                }
            } catch (ParaxialException e) {
                t.check(e.field() != null, name + ": error names a field: " + e.getMessage());
            }
        }
    }
    private static void reference(Support t) throws Exception {
        int used = 0;
        for (String line : Support.read("tests/data/uncertain_reference.tsv").split("\n")) {
            if (line.isEmpty() || line.startsWith("#")) {
                continue;
            }
            String[] c = line.split("\t", -1);
            Method m = overload(c[0]);
            t.check(m != null, "reference row without overload: " + c[0]);
            if (m == null) {
                continue;
            }
            double[] x = Support.numbers(c[2]);
            double[] want = Support.numbers(c[3]);
            double[] u = new double[x.length];
            for (int i = 0; i < x.length; i++) {
                u[i] = 1e-4 * Math.abs(x[i]);
            }
            Propagated r = call(m, x, u, extraOf(c[0]));
            int out = r.outputs().indexOf(c[1].replace("spot_", "mirror_"));
            t.check(out >= 0, line + ": output name");
            if (out < 0) {
                continue;
            }
            double scale = 0.0;
            for (double w : want) {
                scale = Math.max(scale, Math.abs(w));
            }
            double variance = 0.0;
            for (int i = 0; i < want.length; i++) {
                double g = r.gradient()[out][i];
                double bound = 1e-9 * (want[i] == 0.0 ? scale : Math.abs(want[i]));
                t.check(Math.abs(g - want[i]) <= bound, c[0] + " " + c[1] + " input " + i + ": " + g + " against " + want[i]);
                variance += want[i] * want[i] * u[i] * u[i];
            }
            t.check(Math.abs(r.stdDev(out) - Math.sqrt(variance)) <= 1e-6 * Math.sqrt(variance),
                    c[0] + " " + c[1] + ": std dev " + r.stdDev(out));
            used++;
        }
        t.check(used >= 42, "reference rows replayed: " + used);
    }
    private static void warnings(Support t) throws Exception {
        // Near a limit: the full result and a warning that names the input.
        Propagated near = call(overload("rayleigh_range"), new double[] {1e-3, 633e-9, 1.0},
                new double[] {6e-4, 0, 0}, new int[0]);
        t.check(near.stdDev() > 0.0 && near.warnings().size() == 1 && near.warnings().get(0).contains("near_limit")
                && near.warnings().get(0).contains("waist_radius"), "near_limit: " + near.warnings());
        Propagated corner = call(overload("cavity_waist"), new double[] {1.0, 0.002, 0.002, 1e-6},
                new double[] {0, 0.003, 0, 0}, new int[0]);
        t.check(corner.warnings().stream().anyMatch(w -> w.contains("near_limit")), "corner: " + corner.warnings());
        // A nominal value outside the range is an error, as in the plain call.
        ParaxialException plain = null;
        try {
            Paraxial.rayleighRange(-1.0, 633e-9, 1.0);
        } catch (ParaxialException e) {
            plain = e;
        }
        ParaxialException got = null;
        try {
            call(overload("rayleigh_range"), new double[] {-1.0, 633e-9, 1.0}, new double[3], new int[0]);
        } catch (ParaxialException e) {
            got = e;
        }
        t.check(plain != null && got != null && got.kind() == plain.kind() && got.field().equals(plain.field()),
                "outside the range: " + got);
        // A jump in a function with one output is an error that names the reason and the input.
        ParaxialException jump = null;
        try {
            call(overload("round_trip_gouy"), new double[] {0.6, 0.01, -0.5, 0.4}, new double[] {0, 0.01, 0, 0},
                    new int[0]).value();
        } catch (ParaxialException e) {
            jump = e;
        }
        t.check(jump != null && jump.getMessage() != null && !jump.getMessage().isEmpty(), "jump gives an error: " + jump);
        if (jump != null) {
            t.check(jump.getMessage().contains("b") || jump.field() != null, "jump names the input: " + jump.getMessage());
        }
    }
}
