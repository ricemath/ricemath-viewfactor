package viewfactor_test

import (
	"errors"
	"fmt"

	viewfactor "ricemath.com/viewfactor"
)

func ExampleCylinderEndToEndU() {
	// docs-uncertain:start plain
	f, err := viewfactor.CylinderEndToEnd(1.0, 2.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("plain: %.10g\n", f)
	// docs-uncertain:end plain

	// docs-uncertain:start uncertain
	r, err := viewfactor.CylinderEndToEndU(
		viewfactor.Measured[float64]{Value: 1.0, StdDev: 0.01},
		viewfactor.Measured[float64]{Value: 2.0, StdDev: 0.02},
	)
	if err != nil {
		panic(err)
	}
	fmt.Printf("value: %.10g\n", r.Value)
	fmt.Printf("std_dev: %.4g\n", r.StdDev)
	// docs-uncertain:end uncertain

	// Output:
	// plain: 0.1715728753
	// value: 0.1715728753
	// std_dev: 0.003431
}

func Example_uncertainWarning() {
	// docs-uncertain:start warning
	r, err := viewfactor.ConeLateralToBaseU(viewfactor.Measured[float64]{Value: 1.5, StdDev: 0.05})
	if err != nil {
		panic(err)
	}
	fmt.Println(r.Warning)
	// docs-uncertain:end warning

	// Output:
	// near_limit: half_angle
}

func Example_uncertainUnavailable() {
	// docs-uncertain:start unavailable
	_, err := viewfactor.ParallelCylindersU(
		viewfactor.Measured[float64]{Value: 1, StdDev: 0.01},
		viewfactor.Measured[float64]{Value: 2, StdDev: 0.01},
	)
	var ue *viewfactor.UnavailableError
	if errors.As(err, &ue) {
		fmt.Println(ue.Reason)
	}
	// docs-uncertain:end unavailable

	// Output:
	// the slope of the output is not finite at this point
}
