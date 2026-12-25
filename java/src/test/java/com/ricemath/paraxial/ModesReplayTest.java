package com.ricemath.paraxial;
/** Replays the rows of tests/data/modes.tsv through the five mode methods. */
public final class ModesReplayTest {
    private ModesReplayTest() {
    }
    /**
     * Runs the test.
     *
     * @param args not used
     */
    public static void main(String[] args) {
        Support t = new Support("ModesReplayTest");
        int rows = 0;
        for (String line : Support.read("tests/data/modes.tsv").split("\n")) {
            if (line.isEmpty() || line.charAt(0) == '#') {
                continue;
            }
            String[] f = line.split("\t");
            double[] a = Support.numbers(f[1]);
            double wantRe = Support.number(f[2]);
            double wantIm = Support.number(f[3]);
            double bound = 256 * Math.ulp(1.0) * Support.number(f[6]);
            double re;
            double im = 0;
            switch (f[0]) {
                case "hermite_gauss_amplitude" -> {
                    Paraxial.Complex c = Paraxial.hermiteGaussAmplitude((int) a[0], (int) a[1], a[2], a[3], a[4], a[5], a[6], a[7]);
                    re = c.re();
                    im = c.im();
                }
                case "hermite_gauss_intensity" ->
                    re = Paraxial.hermiteGaussIntensity((int) a[0], (int) a[1], a[2], a[3], a[4], a[5], a[6], a[7]);
                case "laguerre_gauss_amplitude" -> {
                    Paraxial.Complex c = Paraxial.laguerreGaussAmplitude((int) a[0], (int) a[1], a[2], a[3], a[4], a[5], a[6], a[7]);
                    re = c.re();
                    im = c.im();
                }
                case "laguerre_gauss_intensity" ->
                    re = Paraxial.laguerreGaussIntensity((int) a[0], (int) a[1], a[2], a[3], a[4], a[5], a[6], a[7]);
                case "elliptical_gauss_amplitude" -> {
                    Paraxial.Complex c = Paraxial.ellipticalGaussAmplitude(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], a[8]);
                    re = c.re();
                    im = c.im();
                }
                default -> {
                    t.check(false, "unknown function " + f[0]);
                    continue;
                }
            }
            t.check(Math.abs(re - wantRe) <= bound && Math.abs(im - wantIm) <= bound, line);
            rows++;
        }
        t.check(rows >= 300, "rows replayed: " + rows);
        Paraxial.Complex d = Paraxial.hermiteGaussAmplitude(0, 0, 0.0, 0.0, 0.0, 0.001, 1e-6, 1.0);
        Paraxial.ComplexF32 s = Paraxial.hermiteGaussAmplitude(0, 0, 0f, 0f, 0f, 0.001f, 1e-6f, 1f);
        t.check(Math.abs(s.re() - d.re()) < 1e-3 * d.re() && s.im() == 0f, "the f32 form gives the f64 value");
        boolean threw = false;
        try {
            Paraxial.hermiteGaussAmplitude(0, 0, 0.0, 0.0, 0.0, -1.0, 1e-6, 1.0);
        } catch (ParaxialException e) {
            threw = true;
        }
        t.check(threw, "a negative waist is rejected");
        System.exit(t.finish());
    }
}
