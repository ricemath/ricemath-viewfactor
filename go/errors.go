package viewfactor

import "errors"

// ErrInvalidInput identifies an input outside its domain.
var ErrInvalidInput = errors.New("invalid input")

// ErrNoValue identifies valid inputs that together give no view factor.
var ErrNoValue = errors.New("no value")

// InvalidInputError names an invalid argument and explains why it is invalid.
type InvalidInputError struct{ Name, Reason string }

func (e *InvalidInputError) Error() string { return "invalid input " + e.Name + ": " + e.Reason }

// Is reports whether target is ErrInvalidInput.
func (e *InvalidInputError) Is(target error) bool { return target == ErrInvalidInput }

// NoValueError explains why valid inputs together give no view factor.
type NoValueError struct{ Reason string }

func (e *NoValueError) Error() string { return "no value: " + e.Reason }

// Is reports whether target is ErrNoValue.
func (e *NoValueError) Is(target error) bool { return target == ErrNoValue }
