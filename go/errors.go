package paraxial

import "errors"

// ErrInvalidInput identifies inputs outside a function's domain.
var ErrInvalidInput = errors.New("invalid input")

// ErrNoValue identifies valid inputs for which no finite value exists.
var ErrNoValue = errors.New("no value")

// InvalidInputError names an invalid argument and explains why it is invalid.
type InvalidInputError struct {
	Name, Reason string
}

// Error returns the Rust error's display text.
func (e *InvalidInputError) Error() string {
	return "invalid input " + e.Name + ": " + e.Reason
}

// Is matches the invalid-input sentinel.
func (e *InvalidInputError) Is(target error) bool {
	return target == ErrInvalidInput
}

// NoValueError explains why valid inputs give no finite result.
type NoValueError struct {
	Reason string
}

// Error returns the Rust error's display text.
func (e *NoValueError) Error() string {
	return "no value: " + e.Reason
}

// Is matches the no-value sentinel.
func (e *NoValueError) Is(target error) bool {
	return target == ErrNoValue
}
