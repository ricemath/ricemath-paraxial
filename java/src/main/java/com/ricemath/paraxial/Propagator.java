package com.ricemath.paraxial;
import java.lang.System.Logger;
import java.lang.foreign.Arena;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;
import java.util.List;
import java.util.Set;
/** Calls the _propagate functions of the C library. It does no mathematics. */
final class Propagator {
    private static final Logger LOG = System.getLogger("com.ricemath.paraxial");
    private static final long OUT_SIZE = 24;
    /** The functions that take one pointer for each output. */
    private static final Set<String> SEPARATE = Set.of("mode_matching_distances", "mirror_spot_radii",
            "achromat_powers");
    private Propagator() {
    }
    private static ParaxialException bad(String field, String reason) {
        return new ParaxialException(ParaxialException.Kind.INVALID_INPUT, -1, 0, 0, 0, 0, 0, 0, field, reason);
    }
    static Propagated run(String function, String[] inputs, String[] outputs, double[] values, double[] stdDevs,
            double[][] correlation, int... extra) {
        int n = inputs.length;
        if (values == null || stdDevs == null || values.length != n || stdDevs.length != n) {
            throw bad("values", function + " takes " + n + " values and " + n + " standard deviations");
        }
        double[] flat = null;
        if (correlation != null) {
            flat = new double[n * n];
            if (correlation.length != n) {
                throw bad("correlation", "the matrix must be " + n + " by " + n);
            }
            for (int i = 0; i < n; i++) {
                if (correlation[i] == null || correlation[i].length != n) {
                    throw bad("correlation", "the matrix must be " + n + " by " + n);
                }
                System.arraycopy(correlation[i], 0, flat, i * n, n);
            }
        }
        int m = outputs.length;
        boolean separate = SEPARATE.contains(function);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(OUT_SIZE * m, 8);
            MemorySegment grad = arena.allocate(8L * m * n, 8);
            Object[] args = new Object[3 + extra.length + (separate ? m : 1) + 1];
            int k = 0;
            args[k++] = Codec.pack(arena, values);
            args[k++] = Codec.pack(arena, stdDevs);
            args[k++] = flat == null ? MemorySegment.NULL : Codec.pack(arena, flat);
            for (int e : extra) {
                args[k++] = e;
            }
            if (separate) {
                for (int i = 0; i < m; i++) {
                    args[k++] = out.asSlice(OUT_SIZE * i, OUT_SIZE);
                }
            } else {
                args[k++] = out;
            }
            args[k] = grad;
            Native.call(arena, "rm_paraxial_" + function + "_propagate", args);
            double[] v = new double[m];
            double[] s = new double[m];
            int[] notes = new int[m];
            double[][] g = new double[m][n];
            for (int i = 0; i < m; i++) {
                v[i] = out.get(ValueLayout.JAVA_DOUBLE, OUT_SIZE * i);
                s[i] = out.get(ValueLayout.JAVA_DOUBLE, OUT_SIZE * i + 8);
                notes[i] = out.get(ValueLayout.JAVA_INT, OUT_SIZE * i + 16);
                MemorySegment.copy(grad, ValueLayout.JAVA_DOUBLE, 8L * i * n, g[i], 0, n);
            }
            Propagated result = new Propagated(List.of(outputs), List.of(inputs), v, s, g, notes);
            List<String> warnings = result.warnings();
            if (!warnings.isEmpty()) {
                LOG.log(Logger.Level.WARNING, function + ": " + String.join("; ", warnings));
            }
            return result;
        }
    }
}
