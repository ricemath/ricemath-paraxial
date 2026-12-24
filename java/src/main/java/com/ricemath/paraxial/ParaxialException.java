package com.ricemath.paraxial;
import java.util.OptionalDouble;
import java.util.OptionalLong;
/**
 * The error of a call to the library. It holds the error kind and the fields of the error detail of the C library.
 * A status code of the C library is never given to the caller as a number.
 */
public final class ParaxialException extends RuntimeException {
    private static final long serialVersionUID = 1L;
    /** The kind of an error. */
    public enum Kind {
        /** An input is not valid: not finite, out of range or of a wrong length. */
        INVALID_INPUT,
        /** The inputs are valid but the result has no value. */
        NO_VALUE,
        /** A pointer was null. */
        NULL_POINTER,
        /** The library stopped a panic at the C boundary. */
        PANIC,
        /** The library gave an error that this binding does not know. */
        UNKNOWN_ERROR,
        /** The C library could not be loaded or a symbol is missing. */
        LIBRARY_NOT_FOUND,
        /** A standard deviation is negative, infinite or NaN. */
        INVALID_STD_DEV,
        /** A jump leaves no output of a call with uncertainty. */
        NO_OUTPUT,
        /** The caller read an output that is unavailable. */
        UNAVAILABLE_OUTPUT
    }
    /** The value that the accessor of the same name gives. */
    private final Kind kind;
    /** The value that the accessor of the same name gives. */
    private final int position;
    /** The value that the accessor of the same name gives. */
    private final String field;
    /** The value that the accessor of the same name gives. */
    private final String reason;
    /** The value that the accessor of the same name gives. */
    private final long expected;
    /** The value that the accessor of the same name gives. */
    private final long found;
    /** The value that the accessor of the same name gives. */
    private final long index;
    /** The value that the accessor of the same name gives. */
    private final double expectedValue;
    /** The value that the accessor of the same name gives. */
    private final double foundValue;
    /** The value that the accessor of the same name gives. */
    private final int set;
    ParaxialException(Kind kind, int position, int set, long expected, long found, long index,
            double expectedValue, double foundValue, String field, String reason) {
        super(kind + (field.isEmpty() ? "" : " " + field) + (reason.isEmpty() ? "" : ": " + reason));
        this.kind = kind;
        this.position = position;
        this.set = set;
        this.expected = expected;
        this.found = found;
        this.index = index;
        this.expectedValue = expectedValue;
        this.foundValue = foundValue;
        this.field = field;
        this.reason = reason;
    }
    static ParaxialException load(String message) {
        return new ParaxialException(Kind.LIBRARY_NOT_FOUND, -1, 0, 0, 0, 0, 0, 0, "", message);
    }
    /**
     * Gives the error kind.
     * @return the kind
     */
    public Kind kind() {
        return kind;
    }
    /**
     * Gives the zero-based position of the argument that the C function rejected.
     * @return the position, or -1 when the C library names none
     */
    public int position() {
        return position;
    }
    /**
     * Gives the name of the core field.
     * @return the field name, or an empty text
     */
    public String field() {
        return field;
    }
    /**
     * Gives the explanation.
     * @return the reason text, or an empty text
     */
    public String reason() {
        return reason;
    }
    /**
     * Gives the expected integer.
     * @return the number, or empty when the library gave none
     */
    public OptionalLong expected() {
        return (set & 1) != 0 ? OptionalLong.of(expected) : OptionalLong.empty();
    }
    /**
     * Gives the found integer.
     * @return the number, or empty when the library gave none
     */
    public OptionalLong found() {
        return (set & 2) != 0 ? OptionalLong.of(found) : OptionalLong.empty();
    }
    /**
     * Gives the index.
     * @return the index, or empty when the library gave none
     */
    public OptionalLong index() {
        return (set & 4) != 0 ? OptionalLong.of(index) : OptionalLong.empty();
    }
    /**
     * Gives the expected floating value.
     * @return the number, or empty when the library gave none
     */
    public OptionalDouble expectedValue() {
        return (set & 8) != 0 ? OptionalDouble.of(expectedValue) : OptionalDouble.empty();
    }
    /**
     * Gives the found floating value.
     * @return the number, or empty when the library gave none
     */
    public OptionalDouble foundValue() {
        return (set & 16) != 0 ? OptionalDouble.of(foundValue) : OptionalDouble.empty();
    }
}
