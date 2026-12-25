//! The public functions of the ctypes package, with the same names, parameter names and f64 and
//! f32 forms. Each one calls the core with the GIL released (`allow_threads`); slice inputs come
//! through the buffer protocol; a core error raises the class that the ctypes layer raises.

use pyo3::buffer::{Element, PyBuffer};
use pyo3::exceptions::{PyOverflowError, PyTypeError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyFloat, PyList, PySlice};
use ricemath_viewfactor::{Float, Rect};

use crate::raise;

/// Run pure math (no Python callback) with the GIL released. pyo3 0.30 names the
/// `allow_threads` of earlier versions `Python::detach`.
fn allow_threads<R: Send>(py: Python<'_>, f: impl FnOnce() -> R + Send) -> R {
    py.detach(f)
}

/// A float type of the public functions: `f64` (no suffix) or `f32` (suffix `_f32`).
trait Real: Element + Float + Copy + Send + Sync + 'static {
    /// The value of a Python float, rounded as `ctypes` rounds it for this C type.
    fn of_python(obj: &Bound<'_, PyAny>) -> PyResult<Self>;
    /// The value of a C `float` item.
    fn of_f32(v: f32) -> Self;
    /// The value of one native-endian item of raw bytes.
    fn of_bytes(b: &[u8]) -> Option<Self>;
    /// The Python float of the value.
    fn as_python(self) -> f64;
}

impl Real for f64 {
    fn of_python(obj: &Bound<'_, PyAny>) -> PyResult<Self> {
        obj.extract()
    }
    fn of_f32(v: f32) -> Self {
        f64::from(v)
    }
    fn of_bytes(b: &[u8]) -> Option<Self> {
        b.try_into().ok().map(f64::from_ne_bytes)
    }
    fn as_python(self) -> f64 {
        self
    }
}

impl Real for f32 {
    fn of_python(obj: &Bound<'_, PyAny>) -> PyResult<Self> {
        obj.extract()
    }
    fn of_f32(v: f32) -> Self {
        v
    }
    fn of_bytes(b: &[u8]) -> Option<Self> {
        b.try_into().ok().map(f32::from_ne_bytes)
    }
    fn as_python(self) -> f64 {
        f64::from(self)
    }
}

/// Read a slice input through the buffer protocol: a buffer of `T`, of the other float type or
/// of raw native-endian bytes (`bytes`, `bytearray`). Another object is read item by item as a
/// sequence of floats, as the ctypes layer reads it; a wrong item type raises `TypeError`.
fn values<T: Real>(obj: &Bound<'_, PyAny>) -> PyResult<Vec<T>> {
    let py = obj.py();
    if let Ok(buffer) = PyBuffer::<T>::get(obj) {
        return buffer.to_vec(py);
    }
    if let Ok(buffer) = PyBuffer::<f64>::get(obj) {
        let items = buffer.to_vec(py)?.into_iter();
        return items.map(|v| T::of_python(&PyFloat::new(py, v))).collect();
    }
    if let Ok(buffer) = PyBuffer::<f32>::get(obj) {
        return Ok(buffer.to_vec(py)?.into_iter().map(T::of_f32).collect());
    }
    if let Ok(buffer) = PyBuffer::<u8>::get(obj) {
        let bytes = buffer.to_vec(py)?;
        let size = size_of::<T>();
        if bytes.len() % size != 0 {
            return Err(PyTypeError::new_err(format!(
                "raw bytes length must be a multiple of {size}"
            )));
        }
        return bytes
            .chunks_exact(size)
            .map(|b| T::of_bytes(b).ok_or_else(|| PyTypeError::new_err("bad item size")))
            .collect();
    }
    obj.try_iter()?.map(|item| T::of_python(&item?)).collect()
}

/// Read a rectangle (an object with the fields `x0`, `x1`, `y0` and `y1`, as `Rect`).
fn rect<T: Real>(obj: &Bound<'_, PyAny>) -> PyResult<Rect<T>> {
    let field = |name: &str| -> PyResult<T> { T::of_python(&obj.getattr(name)?) };
    Ok(Rect {
        x0: field("x0")?,
        x1: field("x1")?,
        y0: field("y0")?,
        y1: field("y1")?,
    })
}

/// Read three point coordinates; another length raises `ValueError` as in the ctypes layer.
fn point<T: Real>(obj: &Bound<'_, PyAny>) -> PyResult<[T; 3]> {
    match values::<T>(obj)?.as_slice() {
        &[x, y, z] => Ok([x, y, z]),
        _ => Err(PyValueError::new_err("points must have three coordinates")),
    }
}

/// Copy a solved buffer into a caller sequence (`target[:] = values`), as the ctypes layer does.
fn copy_back<T: Real>(target: &Bound<'_, PyAny>, solved: &[T]) -> PyResult<()> {
    let py = target.py();
    let list = PyList::new(py, solved.iter().map(|v| v.as_python()))?;
    target.set_item(PySlice::full(py), list)
}

/// The rectangle pairs: parallel with a gap `z`, or perpendicular (no `z`).
fn rectangle_pair<T: Real>(
    r1: &Bound<'_, PyAny>,
    r2: &Bound<'_, PyAny>,
    z: Option<T>,
) -> PyResult<T> {
    let py = r1.py();
    let (a, b) = (rect::<T>(r1)?, rect::<T>(r2)?);
    allow_threads(py, || match z {
        Some(z) => ricemath_viewfactor::parallel_rectangles_offset(a, b, z),
        None => ricemath_viewfactor::offset_rectangles::perpendicular_rectangles_offset(a, b),
    })
    .map_err(|e| raise(py, &e, &["r1", "r2", "z"]))
}

/// Last view factor by the summation rule.
fn summation<T: Real>(known: &Bound<'_, PyAny>) -> PyResult<T> {
    let py = known.py();
    let known = values::<T>(known)?;
    allow_threads(py, || ricemath_viewfactor::summation_remainder(&known))
        .map_err(|e| raise(py, &e, &["known", "known_len", "out"]))
}

/// The shield count as `u32`; out of range raises the `OverflowError` of the ctypes layer.
fn shield_count(py: Python<'_>, shields: &Bound<'_, PyAny>) -> PyResult<u32> {
    shields.extract::<u32>().map_err(|e| {
        if e.is_instance_of::<PyOverflowError>(py) {
            PyOverflowError::new_err("shields must fit uint32")
        } else {
            e
        }
    })
}

/// Exchange between gray plates with radiation shields.
fn shielded<T: Real>(py: Python<'_>, e: [T; 3], shields: u32) -> PyResult<T> {
    let [e1, e2, e_shield] = e;
    allow_threads(py, || {
        ricemath_viewfactor::relations::shielded_plates_exchange(e1, e2, e_shield, shields)
    })
    .map_err(|e| raise(py, &e, &["e1", "e2", "e_shield", "shields"]))
}

/// View factor of a sphere to a triangle.
fn triangle<T: Real>(
    p0: &Bound<'_, PyAny>,
    p1: &Bound<'_, PyAny>,
    p2: &Bound<'_, PyAny>,
) -> PyResult<T> {
    let py = p0.py();
    let (p0, p1, p2) = (point::<T>(p0)?, point::<T>(p1)?, point::<T>(p2)?);
    allow_threads(py, || {
        ricemath_viewfactor::sphere_views::sphere_to_triangle(p0, p1, p2)
    })
    .map_err(|e| raise(py, &e, &["p0", "p1", "p2"]))
}

/// The C input names of `gray_enclosure_heat_flows` (positions as in the C interface).
const ENCLOSURE_INPUTS: [&str; 13] = [
    "n",
    "f",
    "f_len",
    "area",
    "area_len",
    "emissivity",
    "emissivity_len",
    "eb",
    "eb_len",
    "work",
    "work_len",
    "q",
    "q_len",
];

/// Solve the gray enclosure and copy the workspace and the heat flows back.
/// `inputs` holds `f`, `area`, `emissivity`, `eb`, `work` and `q`.
fn enclosure<T: Real>(n: usize, inputs: [&Bound<'_, PyAny>; 6]) -> PyResult<()> {
    let [f, area, emissivity, eb, work, q] = inputs;
    let py = f.py();
    let (f, area) = (values::<T>(f)?, values::<T>(area)?);
    let (emissivity, eb) = (values::<T>(emissivity)?, values::<T>(eb)?);
    let (mut w, mut flows) = (values::<T>(work)?, values::<T>(q)?);
    allow_threads(py, || {
        ricemath_viewfactor::relations::gray_enclosure_heat_flows(
            n,
            &f,
            &area,
            &emissivity,
            &eb,
            &mut w,
            &mut flows,
        )
    })
    .map_err(|e| raise(py, &e, &ENCLOSURE_INPUTS))?;
    copy_back(work, &w)?;
    copy_back(q, &flows)
}

/// The scalar functions: f64 name, f32 name, core function, parameter names.
macro_rules! scalars {
    ($(($f64:ident, $f32:ident, $core:path, $($arg:ident),+));+ $(;)?) => {
        $(
            scalars!(@one $f64, f64, $core, $($arg),+);
            scalars!(@one $f32, f32, $core, $($arg),+);
        )+
        /// Add the public functions to the module.
        pub(crate) fn add_functions(m: &Bound<'_, PyModule>) -> PyResult<()> {
            $(
                m.add_function(wrap_pyfunction!($f64, m)?)?;
                m.add_function(wrap_pyfunction!($f32, m)?)?;
            )+
            add_special(m)
        }
    };
    (@one $name:ident, $t:ty, $core:path, $($arg:ident),+) => {
        #[doc = concat!("`", stringify!($core), "` in `", stringify!($t), "`.")]
        #[pyfunction]
        fn $name(py: Python<'_>, $($arg: $t),+) -> PyResult<$t> {
            allow_threads(py, || $core($($arg),+))
                .map_err(|e| raise(py, &e, &[$(stringify!($arg)),+]))
        }
    };
}

#[rustfmt::skip]
scalars!(
    (coaxial_disks, coaxial_disks_f32, ricemath_viewfactor::disk_pairs::coaxial_disks, r1, r2, h);
    (disk_to_coaxial_annulus, disk_to_coaxial_annulus_f32, ricemath_viewfactor::disk_pairs::disk_to_coaxial_annulus, r1, r_inner, r_outer, h);
    (annulus_to_coaxial_disk, annulus_to_coaxial_disk_f32, ricemath_viewfactor::disk_pairs::annulus_to_coaxial_disk, r_inner, r_outer, r2, h);
    (annulus_to_coaxial_annulus, annulus_to_coaxial_annulus_f32, ricemath_viewfactor::disk_pairs::annulus_to_coaxial_annulus, r1_inner, r1_outer, r2_inner, r2_outer, h);
    (cylinder_end_to_end, cylinder_end_to_end_f32, ricemath_viewfactor::cylinder_enclosure::cylinder_end_to_end, r, h);
    (cylinder_end_to_side, cylinder_end_to_side_f32, ricemath_viewfactor::cylinder_enclosure::cylinder_end_to_side, r, h);
    (cylinder_side_to_end, cylinder_side_to_end_f32, ricemath_viewfactor::cylinder_enclosure::cylinder_side_to_end, r, h);
    (cylinder_side_to_self, cylinder_side_to_self_f32, ricemath_viewfactor::cylinder_enclosure::cylinder_side_to_self, r, h);
    (coaxial_cylinders_outer_to_inner, coaxial_cylinders_outer_to_inner_f32, ricemath_viewfactor::cylinder_enclosure::coaxial_cylinders_outer_to_inner, r_inner, r_outer, l);
    (coaxial_cylinders_inner_to_outer, coaxial_cylinders_inner_to_outer_f32, ricemath_viewfactor::cylinder_enclosure::coaxial_cylinders_inner_to_outer, r_inner, r_outer, l);
    (coaxial_cylinders_outer_to_self, coaxial_cylinders_outer_to_self_f32, ricemath_viewfactor::cylinder_enclosure::coaxial_cylinders_outer_to_self, r_inner, r_outer, l);
    (coaxial_cylinders_outer_to_end, coaxial_cylinders_outer_to_end_f32, ricemath_viewfactor::cylinder_enclosure::coaxial_cylinders_outer_to_end, r_inner, r_outer, l);
    (element_to_parallel_rectangle, element_to_parallel_rectangle_f32, ricemath_viewfactor::element_views::element_to_parallel_rectangle, a, b, c);
    (element_to_perpendicular_rectangle, element_to_perpendicular_rectangle_f32, ricemath_viewfactor::element_views::element_to_perpendicular_rectangle, a, b, c);
    (element_to_coaxial_disk, element_to_coaxial_disk_f32, ricemath_viewfactor::element_views::element_to_coaxial_disk, r, h);
    (element_to_sphere, element_to_sphere_f32, ricemath_viewfactor::element_views::element_to_sphere, r, d);
    (element_to_parallel_rectangle_offset, element_to_parallel_rectangle_offset_f32, ricemath_viewfactor::element_views::element_to_parallel_rectangle_offset, x0, x1, y0, y1, c);
    (element_to_perpendicular_rectangle_offset, element_to_perpendicular_rectangle_offset_f32, ricemath_viewfactor::element_views::element_to_perpendicular_rectangle_offset, d, y0, y1, z0, z1);
    (element_to_parallel_disk_offset, element_to_parallel_disk_offset_f32, ricemath_viewfactor::element_views::element_to_parallel_disk_offset, r, h, e);
    (element_to_parallel_annulus_offset, element_to_parallel_annulus_offset_f32, ricemath_viewfactor::element_views::element_to_parallel_annulus_offset, r_inner, r_outer, h, e);
    (parallel_rectangles, parallel_rectangles_f32, ricemath_viewfactor::rectangle_pairs::parallel_rectangles, a, b, c);
    (perpendicular_rectangles, perpendicular_rectangles_f32, ricemath_viewfactor::rectangle_pairs::perpendicular_rectangles, w, h, l);
    (reciprocity, reciprocity_f32, ricemath_viewfactor::relations::reciprocity, f12, a1, a2);
    (two_surface_exchange, two_surface_exchange_f32, ricemath_viewfactor::relations::two_surface_exchange, e1, e2, a1, a2, f12);
    (reradiating_exchange, reradiating_exchange_f32, ricemath_viewfactor::relations::reradiating_exchange, e1, e2, a1, a2, f12);
    (sphere_to_coaxial_disk, sphere_to_coaxial_disk_f32, ricemath_viewfactor::sphere_views::sphere_to_coaxial_disk, r, h);
    (sphere_to_rectangle_corner, sphere_to_rectangle_corner_f32, ricemath_viewfactor::sphere_views::sphere_to_rectangle_corner, a, b, h);
    (concentric_spheres, concentric_spheres_f32, ricemath_viewfactor::sphere_views::concentric_spheres, r_inner, r_outer);
    (sphere_to_parallel_rectangle_offset, sphere_to_parallel_rectangle_offset_f32, ricemath_viewfactor::sphere_views::sphere_to_parallel_rectangle_offset, x0, x1, y0, y1, h);
    (sphere_to_coaxial_annulus, sphere_to_coaxial_annulus_f32, ricemath_viewfactor::sphere_views::sphere_to_coaxial_annulus, r_inner, r_outer, h);
    (crossed_strings, crossed_strings_f32, ricemath_viewfactor::strips_2d::crossed_strings, crossed, uncrossed, w1);
    (parallel_strips, parallel_strips_f32, ricemath_viewfactor::strips_2d::parallel_strips, w, h);
    (strips_common_edge, strips_common_edge_f32, ricemath_viewfactor::strips_2d::strips_common_edge, w1, w2, angle);
    (parallel_strips_offset, parallel_strips_offset_f32, ricemath_viewfactor::strips_2d::parallel_strips_offset, w1, w2, s, h);
    (parallel_cylinders, parallel_cylinders_f32, ricemath_viewfactor::tubes_2d::parallel_cylinders, r, d);
    (concentric_cylinders, concentric_cylinders_f32, ricemath_viewfactor::tubes_2d::concentric_cylinders, r_inner, r_outer);
    (plane_to_tube_row, plane_to_tube_row_f32, ricemath_viewfactor::tubes_2d::plane_to_tube_row, d, s);
    (strip_to_cylinder, strip_to_cylinder_f32, ricemath_viewfactor::tubes_2d::strip_to_cylinder, r, b1, b2, c);
    (parallel_cylinders_unequal, parallel_cylinders_unequal_f32, ricemath_viewfactor::tubes_2d::parallel_cylinders_unequal, r1, r2, d);
    (cone_lateral_to_base, cone_lateral_to_base_f32, ricemath_viewfactor::cones::cone_lateral_to_base, half_angle);
    (cone_lateral_to_lateral, cone_lateral_to_lateral_f32, ricemath_viewfactor::cones::cone_lateral_to_lateral, half_angle);
    (frustum_end_to_lateral, frustum_end_to_lateral_f32, ricemath_viewfactor::cones::frustum_end_to_lateral, r_end, r_other, h);
    (frustum_lateral_to_end, frustum_lateral_to_end_f32, ricemath_viewfactor::cones::frustum_lateral_to_end, r_end, r_other, h);
    (frustum_lateral_to_lateral, frustum_lateral_to_lateral_f32, ricemath_viewfactor::cones::frustum_lateral_to_lateral, r1, r2, h);
);

/// The forms with rectangles, slices, points or a count, in one float type.
macro_rules! special {
    ($t:ty, $po:ident, $pe:ident, $sr:ident, $sp:ident, $st:ident, $ge:ident) => {
        /// View factor of parallel rectangles with an offset.
        #[pyfunction]
        fn $po(r1: &Bound<'_, PyAny>, r2: &Bound<'_, PyAny>, z: $t) -> PyResult<$t> {
            rectangle_pair::<$t>(r1, r2, Some(z))
        }
        /// View factor of perpendicular rectangles with an offset.
        #[pyfunction]
        fn $pe(r1: &Bound<'_, PyAny>, r2: &Bound<'_, PyAny>) -> PyResult<$t> {
            rectangle_pair::<$t>(r1, r2, None)
        }
        /// Last view factor by the summation rule (`known` through the buffer protocol).
        #[pyfunction]
        fn $sr(known: &Bound<'_, PyAny>) -> PyResult<$t> {
            summation::<$t>(known)
        }
        /// Exchange between gray plates with radiation shields.
        #[pyfunction]
        fn $sp(
            py: Python<'_>,
            e1: $t,
            e2: $t,
            e_shield: $t,
            shields: &Bound<'_, PyAny>,
        ) -> PyResult<$t> {
            shielded::<$t>(py, [e1, e2, e_shield], shield_count(py, shields)?)
        }
        /// View factor of a sphere to a triangle (three points of three coordinates).
        #[pyfunction]
        fn $st(
            p0: &Bound<'_, PyAny>,
            p1: &Bound<'_, PyAny>,
            p2: &Bound<'_, PyAny>,
        ) -> PyResult<$t> {
            triangle::<$t>(p0, p1, p2)
        }
        /// Gray enclosure heat flows; `work` and `q` get the solved values.
        #[pyfunction]
        fn $ge(
            n: usize,
            f: &Bound<'_, PyAny>,
            area: &Bound<'_, PyAny>,
            emissivity: &Bound<'_, PyAny>,
            eb: &Bound<'_, PyAny>,
            work: &Bound<'_, PyAny>,
            q: &Bound<'_, PyAny>,
        ) -> PyResult<()> {
            enclosure::<$t>(n, [f, area, emissivity, eb, work, q])
        }
    };
}

special!(
    f64,
    parallel_rectangles_offset,
    perpendicular_rectangles_offset,
    summation_remainder,
    shielded_plates_exchange,
    sphere_to_triangle,
    gray_enclosure_heat_flows
);
special!(
    f32,
    parallel_rectangles_offset_f32,
    perpendicular_rectangles_offset_f32,
    summation_remainder_f32,
    shielded_plates_exchange_f32,
    sphere_to_triangle_f32,
    gray_enclosure_heat_flows_f32
);

/// The C input names of `polygon_view_factor` (positions as in the C interface).
const POLYGON_INPUTS: [&str; 10] = [
    "a",
    "a_len",
    "b",
    "b_len",
    "work",
    "work_len",
    "flat_tol",
    "rel_tol",
    "max_depth",
    "max_leaves",
];

/// The points of a polygon: a sequence of three-coordinate points.
fn polygon_points<T: Real>(obj: &Bound<'_, PyAny>) -> PyResult<Vec<[T; 3]>> {
    obj.try_iter()?.map(|p| point::<T>(&p?)).collect()
}

/// The view factor between two flat polygons: `(f_ab, f_ba, area_a, area_b, error_estimate)`.
fn polygon<T: Real>(
    a: &Bound<'_, PyAny>,
    b: &Bound<'_, PyAny>,
    options: [Option<T>; 2],
    limits: [u32; 2],
) -> PyResult<(T, T, T, T, T)> {
    let py = a.py();
    let (a, b) = (polygon_points::<T>(a)?, polygon_points::<T>(b)?);
    let mut o = ricemath_viewfactor::polygon::PolygonOptions::<T>::default();
    o.flat_tol = options[0].unwrap_or(o.flat_tol);
    o.rel_tol = options[1].unwrap_or(o.rel_tol);
    (o.max_depth, o.max_leaves) = (limits[0], limits[1]);
    allow_threads(py, || {
        let mut work = vec![
            [T::from_f64(0.0); 3];
            ricemath_viewfactor::polygon::polygon_work_len(a.len(), b.len())
        ];
        ricemath_viewfactor::polygon::polygon_view_factor(&a, &b, &mut work, &o)
    })
    .map(|r| (r.f_ab, r.f_ba, r.area_a, r.area_b, r.error_estimate))
    .map_err(|e| raise(py, &e, &POLYGON_INPUTS))
}

macro_rules! polygon_fn {
    ($t:ty, $name:ident) => {
        /// View factor between two flat polygons by contour integration.
        #[pyfunction]
        #[pyo3(signature = (a, b, flat_tol=None, rel_tol=None, max_depth=40, max_leaves=2048))]
        fn $name(
            a: &Bound<'_, PyAny>,
            b: &Bound<'_, PyAny>,
            flat_tol: Option<$t>,
            rel_tol: Option<$t>,
            max_depth: u32,
            max_leaves: u32,
        ) -> PyResult<($t, $t, $t, $t, $t)> {
            polygon::<$t>(a, b, [flat_tol, rel_tol], [max_depth, max_leaves])
        }
    };
}
polygon_fn!(f64, polygon_view_factor);
polygon_fn!(f32, polygon_view_factor_f32);

/// Add the forms of `special!` to the module.
fn add_special(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(parallel_rectangles_offset, m)?)?;
    m.add_function(wrap_pyfunction!(parallel_rectangles_offset_f32, m)?)?;
    m.add_function(wrap_pyfunction!(perpendicular_rectangles_offset, m)?)?;
    m.add_function(wrap_pyfunction!(perpendicular_rectangles_offset_f32, m)?)?;
    m.add_function(wrap_pyfunction!(summation_remainder, m)?)?;
    m.add_function(wrap_pyfunction!(summation_remainder_f32, m)?)?;
    m.add_function(wrap_pyfunction!(shielded_plates_exchange, m)?)?;
    m.add_function(wrap_pyfunction!(shielded_plates_exchange_f32, m)?)?;
    m.add_function(wrap_pyfunction!(sphere_to_triangle, m)?)?;
    m.add_function(wrap_pyfunction!(sphere_to_triangle_f32, m)?)?;
    m.add_function(wrap_pyfunction!(gray_enclosure_heat_flows, m)?)?;
    m.add_function(wrap_pyfunction!(gray_enclosure_heat_flows_f32, m)?)?;
    m.add_function(wrap_pyfunction!(polygon_view_factor, m)?)?;
    m.add_function(wrap_pyfunction!(polygon_view_factor_f32, m)?)
}
