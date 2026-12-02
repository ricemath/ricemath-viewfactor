package viewfactor_test

import (
	"errors"
	"fmt"

	viewfactor "github.com/ricemath/ricemath-viewfactor-rust/go"
)

func ExampleCylinderEndToEnd() {
	// docs:start
	// Radius and height use the same length unit.
	f, err := viewfactor.CylinderEndToEnd(1e-8, 1.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("cylinder end to end: %.10g\n", f)
	// docs:end

	// Output:
	// cylinder end to end: 1e-16
}

func ExampleCoaxialDisks() {
	f, err := viewfactor.CoaxialDisks(0.0001, 0.0001, 1.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("coaxial disks: %.10g\n", f)
	// Output:
	// coaxial disks: 9.9999998e-09
}

func ExampleParallelRectanglesOffset() {
	r := viewfactor.Rect[float64]{X0: 0, X1: 1, Y0: 0, Y1: 1}
	f, err := viewfactor.ParallelRectanglesOffset(r, r, 0.01)
	if err != nil {
		panic(err)
	}
	fmt.Printf("parallel rectangles with offset: %.10g\n", f)
	// Output:
	// parallel rectangles with offset: 0.9804166029
}

func ExampleReciprocity() {
	f, err := viewfactor.Reciprocity(0.0, 1e-6, 1e-6)
	if err != nil {
		panic(err)
	}
	fmt.Printf("reciprocity: %.10g\n", f)
	// Output:
	// reciprocity: 0
}

func Example_errors() {
	// docs:start
	_, err := viewfactor.Reciprocity(0.1, 1.0, 1e-6)
	fmt.Printf("is no value: %t\n", errors.Is(err, viewfactor.ErrNoValue))
	var detail *viewfactor.NoValueError
	if errors.As(err, &detail) {
		fmt.Printf("reason: %s\n", detail.Reason)
	}
	// docs:end

	// Output:
	// is no value: true
	// reason: the reciprocity result is greater than 1
}
