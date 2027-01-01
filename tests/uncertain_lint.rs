//! Edge cases for the iterator traversal of correlation matrices and variance sums.
use ricemath_viewfactor::cones::frustum_lateral_to_lateral_propagate;
use ricemath_viewfactor::uncertain::UncertainError;

#[test]
fn correlation_validation_stays_exact() {
    // Given matrices near valid ones, validation must reject even one representable step.
    let one_up = f64::from_bits(1.0_f64.to_bits() + 1);
    let half_up = f64::from_bits(0.5_f64.to_bits() + 1);
    for (matrix, reason) in [
        (
            [[one_up, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            "has a diagonal other than 1",
        ),
        (
            [[1.0, 0.5, 0.0], [half_up, 1.0, 0.0], [0.0, 0.0, 1.0]],
            "is not symmetric",
        ),
        (
            [[1.0, f64::NAN, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            "has an entry that is not finite",
        ),
        (
            [[1.0, 1.0, 0.0], [1.0, 1.0, 0.5], [0.0, 0.5, 1.0]],
            "is not positive semidefinite",
        ),
    ] {
        assert_eq!(
            frustum_lateral_to_lateral_propagate([1.0, 2.0, 1.5], [0.01; 3], Some(&matrix)),
            Err(UncertainError::BadCorrelation { reason }),
        );
    }
}

#[test]
fn variance_bits_keep_row_and_product_order() -> Result<(), UncertainError> {
    // Given linked inputs, the variance keeps the original i-then-j summation order.
    let x = [1.0_f64, 2.0, 1.5];
    let u = [0.001, 0.02, 0.3];
    for matrix in [
        [[1.0, -0.0, 0.0], [0.0, 1.0, 0.0], [-0.0, 0.0, 1.0]],
        [[1.0; 3]; 3], // Singular: two zero Cholesky pivots with zero columns.
        [[1.0, 0.25, -0.5], [0.25, 1.0, 0.125], [-0.5, 0.125, 1.0]],
    ] {
        let result = frustum_lateral_to_lateral_propagate(x, u, Some(&matrix))?;
        let g = result.gradient;
        let mut variance = 0.0;
        for i in 0..3 {
            for j in 0..3 {
                variance += g[i] * g[j] * u[i] * u[j] * matrix[i][j];
            }
        }
        assert_eq!(
            result.output.std_dev.to_bits(),
            libm::sqrt(variance.max(0.0)).to_bits(),
        );
    }
    let implicit = frustum_lateral_to_lateral_propagate(x, u, None)?;
    let explicit = frustum_lateral_to_lateral_propagate(
        x,
        u,
        Some(&[[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]),
    )?;
    assert_eq!(implicit, explicit);
    Ok(())
}
