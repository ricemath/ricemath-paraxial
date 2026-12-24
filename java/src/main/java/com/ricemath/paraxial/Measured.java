package com.ricemath.paraxial;
/**
 * A number with the standard uncertainty of its value, in the unit of the value.
 *
 * @param value the value
 * @param stdDev the standard deviation: finite and not negative
 */
public record Measured(double value, double stdDev) {
    /** Checks the standard deviation. */
    public Measured {
        if (Double.isNaN(stdDev) || Double.isInfinite(stdDev) || stdDev < 0) {
            throw new ParaxialException(ParaxialException.Kind.INVALID_STD_DEV, -1, 0, 0, 0, 0, 0, 0, "std_dev",
                    "std_dev must be finite and not negative");
        }
    }
    /**
     * Gives a value with no uncertainty.
     *
     * @param x the value
     * @return the value with a standard deviation of 0
     */
    public static Measured exact(double x) {
        return new Measured(x, 0.0);
    }
}
