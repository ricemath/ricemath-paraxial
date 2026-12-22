package com.ricemath.paraxial;

import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;

/**
 * Replays the fixtures of tests/fixtures (f64 and f32) through the Java methods.
 * Each result must agree with the oracle value within k * eps * scale, as in the other bindings,
 * and with the route X value within the same bound plus its own distance from the oracle.
 * Then each function runs with sample input in both widths; the widths must agree.
 */
public final class ReplayTest {
    private ReplayTest() {
    }

    /**
     * Runs the test.
     *
     * @param args not used
     */
    public static void main(String[] args) {
        Support t = new Support("ReplayTest");
        Map<String, Integer> rows = new HashMap<>();
        for (boolean f32 : new boolean[] {false, true}) {
            replay(t, f32, rows);
        }
        for (String name : Calls.NAMES) {
            if (Calls.FIELDS.get(name).size() > 0 && rows.containsKey(name)) {
                t.check(rows.get(name) > 0, "no fixture rows of " + name);
            }
        }
        t.check(rows.size() >= 25, "fixture functions replayed: " + rows.size());
        samples(t);
        System.exit(t.finish());
    }

    private static void replay(Support t, boolean f32, Map<String, Integer> rows) {
        String file = f32 ? "tests/fixtures/values_f32.tsv" : "tests/fixtures/values.tsv";
        double eps = f32 ? Math.scalb(1.0, -23) : Math.scalb(1.0, -52);
        boolean header = true;
        for (String line : Support.read(file).split("\n")) {
            if (line.startsWith("#") || line.isEmpty()) {
                continue;
            }
            if (header) {
                header = false;
                continue;
            }
            String[] c = line.split("\t", -1);
            String name = c[0];
            rows.merge(name, 1, Integer::sum);
            List<String> fields = Calls.FIELDS.get(name);
            if (fields == null) {
                t.check(false, file + ": unknown function " + name);
                continue;
            }
            String at = file + " " + name + " " + c[1] + " args=" + c[2];
            double[] a = Support.numbers(c[2]);
            double[] y = null;
            ParaxialException error = null;
            try {
                y = Calls.call(name, a, f32);
            } catch (ParaxialException e) {
                error = e;
            }
            if (!c[3].equals("-")) {
                checkError(t, at, c[3], error);
                continue;
            }
            if (error != null) {
                t.check(false, at + " unexpected " + error.getMessage());
                continue;
            }
            int index = c[1].equals("-") ? 0 : fields.indexOf(c[1]);
            t.check(index >= 0 && index < y.length, at + " unknown variant");
            if (index < 0 || index >= y.length) {
                continue;
            }
            double o = Support.number(c[4]);
            double bound = Double.parseDouble(c[7]) * eps * Support.number(c[6]);
            double got = y[index];
            t.check(Math.abs(got - o) <= bound, at + " got " + got + " oracle " + o + " bound " + bound);
            if (!c[8].equals("-")) {
                double x = Support.numbers(c[8])[0];
                t.check(Math.abs(got - x) <= bound + Math.abs(x - o), at + " got " + got + " route X " + x);
            }
        }
    }

    private static void checkError(Support t, String at, String want, ParaxialException e) {
        if (e == null) {
            t.check(false, at + " expected error " + want);
        } else if (want.equals("NoValue")) {
            t.check(e.kind() == ParaxialException.Kind.NO_VALUE, at + " expected NoValue, got " + e.getMessage());
        } else {
            String field = want.substring(want.indexOf(':') + 1);
            t.check(e.kind() == ParaxialException.Kind.INVALID_INPUT && e.field().equals(field),
                    at + " expected " + want + ", got " + e.getMessage());
        }
    }

    private static void samples(Support t) {
        List<String> worked = new ArrayList<>();
        List<String> failed = new ArrayList<>();
        for (String name : Calls.NAMES) {
            double[] a = Calls.SAMPLES.get(name);
            double[] x64 = null;
            double[] x32 = null;
            ParaxialException e64 = null;
            ParaxialException e32 = null;
            try {
                x64 = Calls.call(name, a, false);
            } catch (ParaxialException e) {
                e64 = e;
            }
            try {
                x32 = Calls.call(name, a, true);
            } catch (ParaxialException e) {
                e32 = e;
            }
            t.check((e64 == null) == (e32 == null), name + ": the widths differ in success: " + e64 + " / " + e32);
            if (e64 != null) {
                failed.add(name + " " + e64.getMessage());
            }
            if (e64 == null && e32 == null) {
                worked.add(name);
                t.check(x64.length == x32.length, name + ": result size");
                for (int i = 0; i < x64.length; i++) {
                    double tolerance = 1e-3 * Math.max(1.0, Math.abs(x64[i]));
                    t.check(Math.abs(x64[i] - x32[i]) <= tolerance, name + ": f32 " + x32[i] + " f64 " + x64[i]);
                }
            }
        }
        t.check(worked.size() >= 40, "functions that run on the sample input: " + worked.size() + " of " + Calls.NAMES.size() + "; failed: " + failed);
    }
}
