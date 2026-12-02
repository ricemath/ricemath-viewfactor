//! Generated solid-angle references (O/X) and geometric properties (P).
use ricemath_viewfactor::sphere_views::{
    sphere_to_coaxial_annulus as annulus, sphere_to_coaxial_disk as disk,
    sphere_to_parallel_rectangle_offset as rectangle, sphere_to_rectangle_corner as corner,
    sphere_to_triangle as triangle,
};
use ricemath_viewfactor::{Error, Float};

#[test]
fn geometric_properties() -> Result<(), Error> {
    for (a, b, h) in [(1.0, 2.0, 1.0), (0.1, 0.3, 2.0), (4.0, 0.2, 1.5)] {
        let f = rectangle(-a, a, -b, b, h)?;
        assert!((f - 4.0 * corner(a, b, h)?).abs() < 1e-14);
        let mut tiles = 0.0;
        for (x0, x1) in [(-a, 0.0), (0.0, a)] {
            for (y0, y1) in [(-b, 0.0), (0.0, b)] {
                tiles += rectangle(x0, x1, y0, y1, h)?;
            }
        }
        assert!((f - tiles).abs() < 1e-14);
        assert!((annulus(0.0, a, h)? - disk(a, h)?).abs() < 1e-14);
    }
    for (x0, x1, y0, y1, h) in [(-1., 2., -2., 3., 1.), (1., 3., 2., 4., 0.2)] {
        let (p, q, r, s) = ([x0,y0,h], [x1,y0,h], [x1,y1,h], [x0,y1,h]);
        let f = rectangle(x0,x1,y0,y1,h)?;
        assert!((f - triangle(p,q,r)? - triangle(p,r,s)?).abs() < 1e-14);
        let c = core::array::from_fn(|i| (p[i]+q[i]+r[i])/3.0);
        assert!((triangle(p,q,r)? - triangle(p,q,c)? - triangle(q,r,c)? - triangle(r,p,c)?).abs() < 1e-14);
        assert!((triangle(p,q,r)? - triangle(r,q,p)?).abs() < 1e-14);
        assert!((f - rectangle(-x1,-x0,y0,y1,h)?).abs() < 1e-14);
        for scale in [1e-30, 1e30] {
            assert!((triangle(p.map(|v|v*scale),q.map(|v|v*scale),r.map(|v|v*scale))? - triangle(p,q,r)?).abs() < 1e-14);
        }
    }
    Ok(())
}
