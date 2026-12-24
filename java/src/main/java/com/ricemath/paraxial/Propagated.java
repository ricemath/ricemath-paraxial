package com.ricemath.paraxial;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.LinkedHashSet;
import java.util.List;
import java.util.Set;
/**
 * The result of a Propagate method: each output with its standard deviation, the gradient and the notes of the C
 * library. The gradient has one row for each output and one column for each input.
 *
 * @param outputs the names of the outputs
 * @param inputs the names of the inputs
 * @param values the value of each output
 * @param stdDevs the standard deviation of each output
 * @param gradient the partial derivatives, output by input
 * @param notes the note of each output: 0, or kind + 256 * (input position + 1)
 */
public record Propagated(List<String> outputs, List<String> inputs, double[] values, double[] stdDevs,
        double[][] gradient, int[] notes) {
    private static final int NEAR_LIMIT = 1;
    private static final int UNAVAILABLE = 2;
    /**
     * Tells if an output has a value.
     *
     * @param i the position of the output
     * @return false when the output is unavailable
     */
    public boolean isAvailable(int i) {
        return (notes[i] & 255) != UNAVAILABLE;
    }
    /**
     * Tells if an output has a value.
     *
     * @param name the name of the output
     * @return false when the output is unavailable
     */
    public boolean isAvailable(String name) {
        return isAvailable(index(name));
    }
    /**
     * Tells if the first output has a value.
     *
     * @return false when the output is unavailable
     */
    public boolean isAvailable() {
        return isAvailable(0);
    }
    /**
     * Gives the value of an output.
     *
     * @param i the position of the output
     * @return the value
     * @throws ParaxialException with the kind UNAVAILABLE_OUTPUT when the output is unavailable
     */
    public double value(int i) {
        check(i);
        return values[i];
    }
    /**
     * Gives the standard deviation of an output.
     *
     * @param i the position of the output
     * @return the standard deviation
     * @throws ParaxialException with the kind UNAVAILABLE_OUTPUT when the output is unavailable
     */
    public double stdDev(int i) {
        check(i);
        return stdDevs[i];
    }
    /**
     * Gives the value of the first output.
     *
     * @return the value
     */
    public double value() {
        return value(0);
    }
    /**
     * Gives the standard deviation of the first output.
     *
     * @return the standard deviation
     */
    public double stdDev() {
        return stdDev(0);
    }
    /**
     * Gives an output as a Measured.
     *
     * @param i the position of the output
     * @return the value with its standard deviation
     */
    public Measured measured(int i) {
        return new Measured(value(i), stdDev(i));
    }
    /**
     * Gives the warnings of the call, each one with the kind and the input.
     *
     * @return the warnings, without repeats
     */
    public List<String> warnings() {
        Set<String> found = new LinkedHashSet<>();
        for (int i = 0; i < notes.length; i++) {
            int kind = notes[i] & 255;
            int input = (notes[i] >> 8) - 1;
            if (kind != 0) {
                String where = input >= 0 && input < inputs.size() ? "input " + inputs.get(input) : "an input";
                found.add(kind == NEAR_LIMIT ? "near_limit: " + where
                        : "unavailable: output " + outputs.get(i) + ", jump at " + where);
            }
        }
        return new ArrayList<>(found);
    }
    private int index(String name) {
        int i = outputs.indexOf(name);
        if (i < 0) {
            throw new ParaxialException(ParaxialException.Kind.INVALID_INPUT, -1, 0, 0, 0, 0, 0, 0, name,
                    "no such output");
        }
        return i;
    }
    private void check(int i) {
        if (!isAvailable(i)) {
            throw new ParaxialException(ParaxialException.Kind.UNAVAILABLE_OUTPUT, -1, 0, 0, 0, 0, 0, 0,
                    outputs.get(i), "the output is unavailable: " + String.join("; ", warnings()));
        }
    }
    @Override
    public String toString() {
        StringBuilder b = new StringBuilder("Propagated[");
        for (int i = 0; i < values.length; i++) {
            b.append(i == 0 ? "" : ", ").append(outputs.get(i)).append('=');
            b.append(isAvailable(i) ? values[i] + " +/- " + stdDevs[i] : "unavailable");
        }
        return b.append(", warnings=").append(warnings()).append(']').toString();
    }
    @Override
    public boolean equals(Object other) {
        return other instanceof Propagated p && outputs.equals(p.outputs) && inputs.equals(p.inputs)
                && Arrays.equals(values, p.values) && Arrays.equals(stdDevs, p.stdDevs)
                && Arrays.deepEquals(gradient, p.gradient) && Arrays.equals(notes, p.notes);
    }
    @Override
    public int hashCode() {
        return 31 * (31 * outputs.hashCode() + Arrays.hashCode(values)) + Arrays.hashCode(notes);
    }
}
