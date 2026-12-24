package com.ricemath.viewfactor;

/** The kind of an error of the library. */
public enum ErrorKind {
    /** An argument is invalid. */
    INVALID_INPUT,
    /** The arguments are valid, but they give no value. */
    NO_VALUE,
    /** A required pointer is null. */
    NULL_POINTER,
    /** The computation panicked. */
    PANIC,
    /** An output of a call with measured inputs is unavailable. */
    UNAVAILABLE,
    /** An error of a kind that this version does not know. */
    UNKNOWN_ERROR;

    static ErrorKind fromCode(int kind) {
        return switch (kind) {
            case 1 -> INVALID_INPUT;
            case 2 -> NO_VALUE;
            case 3 -> NULL_POINTER;
            case 4 -> PANIC;
            default -> UNKNOWN_ERROR;
        };
    }
}
