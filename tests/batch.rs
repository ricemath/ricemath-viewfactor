//! Batch functions: each lane has the bits or the error of the scalar function.

use ricemath_viewfactor::relations::two_surface_exchange;
use ricemath_viewfactor::{
    BatchError, Error, Float, batch_kernel, concentric_spheres, concentric_spheres_batch,
    reciprocity, reciprocity_batch, two_surface_exchange_batch,
};

type Lane<T> = Result<T, Error>;

fn same<T: Float>(got: &[Lane<T>], want: &[Lane<T>]) {
    assert_eq!(got.len(), want.len());
    for (i, (g, w)) in got.iter().zip(want).enumerate() {
        match (g, w) {
            (Ok(x), Ok(y)) => assert_eq!(x.to_f64().to_bits(), y.to_f64().to_bits(), "lane {i}"),
            _ => assert_eq!(g, w, "lane {i}"),
        }
    }
}

/// The fixture rows of one function, as columns of arguments (`-` fields are skipped).
fn fixture<T: Float>(function: &str, n: usize) -> Vec<Vec<T>> {
    let text = if T::MANTISSA_DIGITS == 53 {
        include_str!("fixtures/values.tsv")
    } else {
        include_str!("fixtures/values_f32.tsv")
    };
    let mut cols = vec![Vec::new(); n];
    for line in text.lines().filter(|l| !l.starts_with('#')) {
        let f: Vec<&str> = line.split('\t').collect();
        if f[0] != function {
            continue;
        }
        let a = f[1..].iter().take(9).filter(|x| **x != "-");
        for (c, v) in cols.iter_mut().zip(a) {
            c.push(T::from_f64(v.parse().unwrap()));
        }
    }
    assert!(cols[0].len() > 1, "no rows for {function}");
    cols
}

/// The `two_surface_exchange` rows of the gray exchange data file: e1 e2 a1 a2 f12.
fn exchange_rows<T: Float>() -> Vec<Vec<T>> {
    let text = if T::MANTISSA_DIGITS == 53 {
        include_str!("data/gray_exchange.tsv")
    } else {
        include_str!("data/gray_exchange_f32.tsv")
    };
    let mut cols = vec![Vec::new(); 5];
    for line in text
        .lines()
        .filter(|l| l.starts_with("two_surface_exchange\t"))
    {
        for (c, f) in cols.iter_mut().zip(line.split('\t').skip(1)) {
            c.push(T::from_f64(f.parse().unwrap()));
        }
    }
    assert!(cols[0].len() > 1, "no exchange rows");
    cols
}

fn unset<T: Float>(n: usize) -> Vec<Lane<T>> {
    vec![Err(Error::NoValue { reason: "unset" }); n]
}

fn fixture_rows<T: Float>() {
    let c = fixture::<T>("concentric_spheres", 2);
    let mut out = unset::<T>(c[0].len());
    concentric_spheres_batch(&c[0], &c[1], &mut out).unwrap();
    let want: Vec<_> = c[0]
        .iter()
        .zip(&c[1])
        .map(|(a, b)| concentric_spheres(*a, *b))
        .collect();
    same(&out, &want);

    let c = fixture::<T>("reciprocity", 3);
    let mut out = unset::<T>(c[0].len());
    reciprocity_batch(&c[0], &c[1], &c[2], &mut out).unwrap();
    let want: Vec<_> = (0..c[0].len())
        .map(|i| reciprocity(c[0][i], c[1][i], c[2][i]))
        .collect();
    same(&out, &want);

    let c = exchange_rows::<T>();
    let mut out = unset::<T>(c[0].len());
    let r = [&c[0][..], &c[1], &c[2], &c[3], &c[4]];
    two_surface_exchange_batch(r, &mut out).unwrap();
    let want: Vec<_> = (0..c[0].len())
        .map(|i| two_surface_exchange(c[0][i], c[1][i], c[2][i], c[3][i], c[4][i]))
        .collect();
    same(&out, &want);
}

#[test]
fn fixture_rows_f64() {
    fixture_rows::<f64>();
}

#[test]
fn fixture_rows_f32() {
    fixture_rows::<f32>();
}

fn lane_counts<T: Float>() {
    for n in [0_usize, 1, 63, 64, 65, 200] {
        let mut inner = Vec::new();
        let mut outer = Vec::new();
        for i in 0..n {
            let k = T::from_f64(1.0 + f64::from(u32::try_from(i).unwrap()));
            inner.push(k);
            outer.push(k + T::from_f64(1.0));
        }
        // One lane has a NaN, one an infinity, one an invalid input.
        if n > 2 {
            inner[n - 1] = T::from_f64(f64::NAN);
            inner[n / 2] = T::from_f64(f64::INFINITY);
            outer[1] = T::from_f64(-1.0);
        }
        let mut out = unset::<T>(n);
        concentric_spheres_batch(&inner, &outer, &mut out).unwrap();
        let want: Vec<_> = inner
            .iter()
            .zip(&outer)
            .map(|(a, b)| concentric_spheres(*a, *b))
            .collect();
        same(&out, &want);
        if n > 2 {
            assert!(out[1].is_err() && out[n / 2].is_err() && out[n - 1].is_err());
            assert!(out[0].is_ok());
        }
        let ones = vec![T::from_f64(0.5); n];
        let mut out = unset::<T>(n);
        reciprocity_batch(&ones, &inner, &outer, &mut out).unwrap();
        let want: Vec<_> = (0..n)
            .map(|i| reciprocity(ones[i], inner[i], outer[i]))
            .collect();
        same(&out, &want);
        let mut out = unset::<T>(n);
        two_surface_exchange_batch([&ones, &ones, &inner, &outer, &ones], &mut out).unwrap();
        let want: Vec<_> = (0..n)
            .map(|i| two_surface_exchange(ones[i], ones[i], inner[i], outer[i], ones[i]))
            .collect();
        same(&out, &want);
    }
}

#[test]
fn lane_counts_f64() {
    lane_counts::<f64>();
}

#[test]
fn lane_counts_f32() {
    lane_counts::<f32>();
}

#[test]
fn length_errors_write_nothing() {
    let a = [1.0_f64, 1.0];
    let b = [2.0_f64, 2.0, 2.0];
    let mut out = unset::<f64>(2);
    let before = out.clone();
    let e = concentric_spheres_batch(&a, &b, &mut out).unwrap_err();
    assert_eq!(
        e,
        BatchError::LengthMismatch {
            name: "r_outer",
            expected: 2,
            found: 3
        }
    );
    assert_eq!(out, before);
    let mut short = unset::<f64>(1);
    let e = concentric_spheres_batch(&a, &a, &mut short).unwrap_err();
    assert_eq!(
        e,
        BatchError::LengthMismatch {
            name: "out",
            expected: 2,
            found: 1
        }
    );
    assert_eq!(short, unset::<f64>(1));
    let e = reciprocity_batch(&a, &a, &b, &mut out).unwrap_err();
    assert_eq!(
        e,
        BatchError::LengthMismatch {
            name: "a2",
            expected: 2,
            found: 3
        }
    );
    assert_eq!(out, before);
    let e = two_surface_exchange_batch([&a, &a, &a, &a, &b], &mut out).unwrap_err();
    assert_eq!(
        e,
        BatchError::LengthMismatch {
            name: "f12",
            expected: 2,
            found: 3
        }
    );
    assert_eq!(out, before);
    assert!(e.to_string().contains("f12"));
}

#[test]
fn kernel_name() {
    // The forced-scalar test changes the kernel for a moment, so only the set of names is fixed.
    #[cfg(not(feature = "simd"))]
    assert_eq!(batch_kernel(), "scalar");
    #[cfg(feature = "simd")]
    assert!(["scalar", "avx2"].contains(&batch_kernel()));
}

/// Edge lanes (zero, one, huge, tiny, NaN, infinity) in each of the three functions.
fn edge_lanes<T: Float>() {
    let v: Vec<T> = [
        0.0,
        1.0,
        0.5,
        1e300,
        1e-300,
        f64::NAN,
        f64::INFINITY,
        -1.0,
        1e-40,
        3.0,
        2.0,
        1.0 + 2.3e-16,
    ]
    .iter()
    .map(|x| T::from_f64(*x))
    .collect();
    let n = v.len();
    for s in 0..n {
        let rot = |k: usize| -> Vec<T> { (0..n).map(|i| v[(i + s * k) % n]).collect() };
        let (a, b, c, d, e) = (rot(1), rot(2), rot(3), rot(5), rot(7));
        let mut out = unset::<T>(n);
        concentric_spheres_batch(&a, &b, &mut out).unwrap();
        let want: Vec<_> = (0..n).map(|i| concentric_spheres(a[i], b[i])).collect();
        same(&out, &want);
        reciprocity_batch(&a, &b, &c, &mut out).unwrap();
        let want: Vec<_> = (0..n).map(|i| reciprocity(a[i], b[i], c[i])).collect();
        same(&out, &want);
        two_surface_exchange_batch([&a, &b, &c, &d, &e], &mut out).unwrap();
        let want: Vec<_> = (0..n)
            .map(|i| two_surface_exchange(a[i], b[i], c[i], d[i], e[i]))
            .collect();
        same(&out, &want);
    }
}

#[test]
fn edge_lanes_f64() {
    edge_lanes::<f64>();
}

#[test]
fn edge_lanes_f32() {
    edge_lanes::<f32>();
}

/// With the feature, the forced scalar kernel passes the same cases (other tests use SIMD).
#[cfg(feature = "simd")]
#[test]
fn forced_scalar_kernel() {
    ricemath_viewfactor::batch::force_scalar_kernel(true);
    assert_eq!(batch_kernel(), "scalar");
    fixture_rows::<f64>();
    fixture_rows::<f32>();
    lane_counts::<f64>();
    lane_counts::<f32>();
    edge_lanes::<f64>();
    edge_lanes::<f32>();
    ricemath_viewfactor::batch::force_scalar_kernel(false);
}
