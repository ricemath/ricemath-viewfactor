//! Guide page for numbers with an uncertainty: the Rust example output is the output on the page.
use ricemath_viewfactor::parallel_rectangles;
use ricemath_viewfactor::rectangle_pairs::parallel_rectangles_u;
use ricemath_viewfactor::uncertain::Measured;

#[test]
fn scratch() {
    let m = |v, u| Measured::new(v, u).unwrap();
    let r = parallel_rectangles_u(m(1.0_f64, 0.01), m(1.0, 0.01), Measured::exact(1.0)).unwrap();
    println!("PLAIN {:.6}", parallel_rectangles(1.0_f64, 1.0, 1.0).unwrap());
    println!("UNC {:.6} +/- {:.6}", r.value, r.std_dev);
    let w = parallel_rectangles_u(m(1.0_f64, 0.6), m(1.0, 0.01), Measured::exact(1.0)).unwrap();
    println!("W {:.6} +/- {:.6} {:?}", w.value, w.std_dev, w.warning.map(|x| x.to_string()));
}
