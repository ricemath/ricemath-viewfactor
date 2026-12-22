package com.ricemath.viewfactor;

import java.util.OptionalDouble;
import java.util.OptionalInt;
import java.util.OptionalLong;

/**
 * The library rejected a call. The error kind and the fields of the error detail say why.
 * A status code of the C library is never shown.
 */
public final class ViewFactorException extends RuntimeException {
    private static final long serialVersionUID = 1L;

    /** The error kind. */
    private final ErrorKind kind;
    /** The position of the bad input. */
    private final int position;
    /** The name of the bad input. */
    private final String field;
    /** The reason text. */
    private final String reason;
    private final transient OptionalLong expected;
    private final transient OptionalLong found;
    private final transient OptionalLong index;
    private final transient OptionalDouble expectedValue;
    private final transient OptionalDouble foundValue;

    ViewFactorException(ErrorKind kind, int position, String field, String reason, OptionalLong expected,
            OptionalLong found, OptionalLong index, OptionalDouble expectedValue, OptionalDouble foundValue) {
        super(kind + (field.isEmpty() ? "" : " in " + field) + (reason.isEmpty() ? "" : ": " + reason));
        this.kind = kind;
        this.position = position;
        this.field = field;
        this.reason = reason;
        this.expected = expected;
        this.found = found;
        this.index = index;
        this.expectedValue = expectedValue;
        this.foundValue = foundValue;
    }

    /**
     * Gives the error kind.
     *
     * @return the error kind
     */
    public ErrorKind kind() {
        return kind;
    }

    /**
     * Gives the zero-based position of the argument that the library names, when it names one.
     *
     * @return the position, or empty
     */
    public OptionalInt position() {
        return position < 0 ? OptionalInt.empty() : OptionalInt.of(position);
    }

    /**
     * Gives the name of the bad input, or an empty text.
     *
     * @return the name of the field
     */
    public String field() {
        return field;
    }

    /**
     * Gives the reason in words, or an empty text.
     *
     * @return the reason
     */
    public String reason() {
        return reason;
    }

    /**
     * Gives the expected integer value, when the library sets it.
     *
     * @return the expected value, or empty
     */
    public OptionalLong expected() {
        return expected;
    }

    /**
     * Gives the integer value that the library found, when it sets it.
     *
     * @return the found value, or empty
     */
    public OptionalLong found() {
        return found;
    }

    /**
     * Gives the index of the bad item, when the library sets it.
     *
     * @return the index, or empty
     */
    public OptionalLong index() {
        return index;
    }

    /**
     * Gives the expected floating value, when the library sets it.
     *
     * @return the expected value, or empty
     */
    public OptionalDouble expectedValue() {
        return expectedValue;
    }

    /**
     * Gives the floating value that the library found, when it sets it.
     *
     * @return the found value, or empty
     */
    public OptionalDouble foundValue() {
        return foundValue;
    }
}
