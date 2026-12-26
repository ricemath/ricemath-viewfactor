//! `WebAssembly` module with a plain C ABI: one numbered call export for `f64`, one for `f32`.
//! The host writes the argument list into the memory of the module, calls, and reads the results.
use core::cell::RefCell;
use core::ffi::{CStr, c_char};
use ricemath_viewfactor::{
    Error, Float, Rect, cones as cn, cylinder_enclosure as cyl, disk_pairs as dp,
    element_views as ev, offset_rectangles as off,
    polygon::{PolygonOptions, polygon_view_factor, polygon_work_len},
    rectangle_pairs as rp, relations as rel, sphere_views as sv, strips_2d as st, tubes_2d as tb,
    uncertain::{Propagated, UncertainError},
};
use ricemath_viewfactor_capi::{RmViewfactorErrorDetail, fault_of};

/// Status for a call that the module refuses before the core runs.
pub const RM_VIEWFACTOR_WASM_BAD_CALL: i32 = 100;
const MAX_VALUES: usize = 16_777_216;

/// The function names. The index is the function number: the C export order of the C library
/// first, then the core functions that have no C export yet.
pub const FUNCTION_NAMES: [&CStr; 51] = [
    c"reciprocity",
    c"parallel_rectangles",
    c"perpendicular_rectangles",
    c"coaxial_disks",
    c"disk_to_coaxial_annulus",
    c"cylinder_end_to_end",
    c"cylinder_end_to_side",
    c"cylinder_side_to_end",
    c"cylinder_side_to_self",
    c"sphere_to_coaxial_disk",
    c"sphere_to_rectangle_corner",
    c"concentric_spheres",
    c"crossed_strings",
    c"parallel_strips",
    c"strips_common_edge",
    c"parallel_strips_offset",
    c"parallel_cylinders",
    c"concentric_cylinders",
    c"plane_to_tube_row",
    c"strip_to_cylinder",
    c"element_to_parallel_rectangle",
    c"element_to_perpendicular_rectangle",
    c"element_to_coaxial_disk",
    c"element_to_sphere",
    c"parallel_rectangles_offset",
    c"summation_remainder",
    c"coaxial_cylinders_outer_to_inner",
    c"coaxial_cylinders_inner_to_outer",
    c"coaxial_cylinders_outer_to_self",
    c"coaxial_cylinders_outer_to_end",
    c"annulus_to_coaxial_disk",
    c"annulus_to_coaxial_annulus",
    c"element_to_parallel_rectangle_offset",
    c"element_to_perpendicular_rectangle_offset",
    c"element_to_parallel_disk_offset",
    c"element_to_parallel_annulus_offset",
    c"perpendicular_rectangles_offset",
    c"two_surface_exchange",
    c"reradiating_exchange",
    c"shielded_plates_exchange",
    c"gray_enclosure_heat_flows",
    c"sphere_to_parallel_rectangle_offset",
    c"sphere_to_coaxial_annulus",
    c"sphere_to_triangle",
    c"parallel_cylinders_unequal",
    c"cone_lateral_to_base",
    c"cone_lateral_to_lateral",
    c"frustum_end_to_lateral",
    c"frustum_lateral_to_end",
    c"frustum_lateral_to_lateral",
    c"polygon_view_factor",
];

/// The reason that a call failed.
#[derive(Clone, Copy, Debug)]
pub enum Fault {
    /// The module refused the call: wrong count, unknown number, or a list that is too long.
    BadCall(&'static str),
    /// A core function returned an error.
    Core(ricemath_viewfactor_capi::Fault),
}

const RECT_PAIR: [&str; 8] = ["x0", "x1", "y0", "y1", "x0", "x1", "y0", "y1"];

// Argument names of the functions that this part calls; `None` is a number of a later part.
fn arg_names(function: u32) -> Option<&'static [&'static str]> {
    Some(match function {
        3 | 49 => &["r1", "r2", "h"],
        50 => &["a", "b", "work", "options"],
        4 => &["r1", "r_inner", "r_outer", "h"],
        5..=9 | 22 => &["r", "h"],
        1 | 20 | 21 => &["a", "b", "c"],
        16 | 23 => &["r", "d"],
        24 => &["x0", "x1", "y0", "y1", "x0", "x1", "y0", "y1", "z"],
        26..=29 => &["r_inner", "r_outer", "l"],
        30 => &["r_inner", "r_outer", "r2", "h"],
        31 => &["r1_inner", "r1_outer", "r2_inner", "r2_outer", "h"],
        32 => &["x0", "x1", "y0", "y1", "c"],
        33 => &["d", "y0", "y1", "z0", "z1"],
        34 => &["r", "h", "e"],
        35 => &["r_inner", "r_outer", "h", "e"],
        36 => &RECT_PAIR,
        0 => &["f12", "a1", "a2"],
        2 => &["w", "h", "l"],
        13 => &["w", "h"],
        10 => &["a", "b", "h"],
        11 | 17 => &["r_inner", "r_outer"],
        12 => &["crossed", "uncrossed", "w1"],
        14 => &["w1", "w2", "angle"],
        15 => &["w1", "w2", "s", "h"],
        18 => &["d", "s"],
        19 => &["r", "b1", "b2", "c"],
        25 => &["known"],
        37 | 38 => &["e1", "e2", "a1", "a2", "f12"],
        39 => &["e1", "e2", "e_shield", "shields"],
        40 => &["n", "f", "area", "emissivity", "eb"],
        41 => &["x0", "x1", "y0", "y1", "h"],
        42 => &["r_inner", "r_outer", "h"],
        43 => &["p0", "p0", "p0", "p1", "p1", "p1", "p2", "p2", "p2"],
        44 => &["r1", "r2", "d"],
        45 | 46 => &["half_angle"],
        47 | 48 => &["r_end", "r_other", "h"],
        _ => return None,
    })
}

// An exact whole number in `lo..=hi` that `x` holds, found without a cast.
fn whole(x: f64, hi: u16) -> Option<u16> {
    (0..=hi).find(|&k| f64::from(k).total_cmp(&x).is_eq())
}

// The size `n` of a gray enclosure call: the list is `n`, `n*n` view factors, then 3 lists of `n`.
fn enclosure_size(args: &[f64]) -> Option<usize> {
    let n = usize::from(whole(*args.first()?, 4096)?);
    (n >= 1 && args.len() == 1 + n * n + 3 * n).then_some(n)
}

// The corner counts of a polygon call: the list is `n_a`, `n_b`, `flat_tol`, `rel_tol`,
// `max_depth`, `max_leaves`, then `3 n_a` and `3 n_b` coordinates.
fn polygon_sizes(args: &[f64]) -> Option<(usize, usize)> {
    let na = usize::from(whole(*args.first()?, 4096)?);
    let nb = usize::from(whole(*args.get(1)?, 4096)?);
    (args.len() == 6 + 3 * (na + nb)).then_some((na, nb))
}

// Polygon view factor: the results are `f_ab`, `f_ba`, both areas and the error estimate.
fn polygon<T: Float>(args: &[f64], v: &[T], out: &mut Vec<f64>) -> Result<(), Error> {
    let (na, nb) = polygon_sizes(args).unwrap_or((0, 0));
    let points =
        |from: usize, n: usize| -> Vec<[T; 3]> { (0..n).map(|i| point(v, from + 3 * i)).collect() };
    let (a, b) = (points(6, na), points(6 + 3 * na, nb));
    let whole_u32 = |x: f64| whole(x, u16::MAX).map_or(u32::MAX, u32::from);
    let options = PolygonOptions {
        flat_tol: v.get(2).copied().unwrap_or_else(|| T::from_f64(0.0)),
        rel_tol: v.get(3).copied().unwrap_or_else(|| T::from_f64(0.0)),
        max_depth: args.get(4).copied().map_or(0, whole_u32),
        max_leaves: args.get(5).copied().map_or(0, whole_u32),
    };
    let mut work = vec![[T::from_f64(0.0); 3]; polygon_work_len(na, nb)];
    let r = polygon_view_factor(&a, &b, &mut work, &options)?;
    out.extend([r.f_ab, r.f_ba, r.area_a, r.area_b, r.error_estimate].map(Float::to_f64));
    Ok(())
}

fn count_ok(function: u32, names: &[&str], args: &[f64]) -> bool {
    match function {
        25 => true,
        39 => {
            args.len() == names.len() && args.get(3).is_some_and(|&s| whole(s, u16::MAX).is_some())
        }
        40 => enclosure_size(args).is_some(),
        50 => polygon_sizes(args).is_some(),
        _ => args.len() == names.len(),
    }
}

fn point<T: Float>(v: &[T], k: usize) -> [T; 3] {
    let g = |i: usize| v.get(k + i).copied().unwrap_or_else(|| T::from_f64(0.0));
    [g(0), g(1), g(2)]
}

// Gray enclosure: the results are the `n` heat flows.
fn enclosure<T: Float>(args: &[f64], v: &[T], out: &mut Vec<f64>) -> Result<(), Error> {
    let n = enclosure_size(args).unwrap_or(0);
    let part = |from: usize, len: usize| v.get(from..from + len).unwrap_or(&[]);
    let mut work = vec![T::from_f64(0.0); n * (n + 1)];
    let mut q = vec![T::from_f64(0.0); n];
    rel::gray_enclosure_heat_flows(
        n,
        part(1, n * n),
        part(1 + n * n, n),
        part(1 + n * n + n, n),
        part(1 + n * n + 2 * n, n),
        &mut work,
        &mut q,
    )?;
    out.extend(q.iter().map(|x| x.to_f64()));
    Ok(())
}

fn rect<T: Float>(v: &[T], k: usize) -> Rect<T> {
    let g = |i: usize| v.get(k + i).copied().unwrap_or_else(|| T::from_f64(0.0));
    Rect {
        x0: g(0),
        x1: g(1),
        y0: g(2),
        y1: g(3),
    }
}

// The two functions with several results: the enclosure and the polygon.
fn many_values<T: Float>(
    function: u32,
    args: &[f64],
    v: &[T],
    out: &mut Vec<f64>,
) -> Option<Result<(), Error>> {
    match function {
        40 => Some(enclosure(args, v, out)),
        50 => Some(polygon(args, v, out)),
        _ => None,
    }
}

/// Call one function. The arguments are rounded to `T`; the results are pushed as `f64`.
///
/// # Errors
/// [`Fault::BadCall`] for a wrong count, an unknown number or too many values;
/// [`Fault::Core`] for an error of the core function.
pub fn call<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    if args.len() > MAX_VALUES {
        return Err(Fault::BadCall("too many values"));
    }
    let names = arg_names(function).ok_or(Fault::BadCall("unknown function number"))?;
    if !count_ok(function, names, args) {
        return Err(Fault::BadCall("wrong argument count"));
    }
    let v: Vec<T> = args.iter().map(|&x| T::from_f64(x)).collect();
    let a = |k: usize| v.get(k).copied().unwrap_or_else(|| T::from_f64(0.0));
    if let Some(done) = many_values(function, args, &v, out) {
        return done.map_err(|e| Fault::Core(fault_of(&e, names)));
    }
    let r = match function {
        0 => rel::reciprocity(a(0), a(1), a(2)),
        1 => rp::parallel_rectangles(a(0), a(1), a(2)),
        2 => rp::perpendicular_rectangles(a(0), a(1), a(2)),
        9 => sv::sphere_to_coaxial_disk(a(0), a(1)),
        10 => sv::sphere_to_rectangle_corner(a(0), a(1), a(2)),
        11 => sv::concentric_spheres(a(0), a(1)),
        12 => st::crossed_strings(a(0), a(1), a(2)),
        13 => st::parallel_strips(a(0), a(1)),
        14 => st::strips_common_edge(a(0), a(1), a(2)),
        15 => st::parallel_strips_offset(a(0), a(1), a(2), a(3)),
        16 => tb::parallel_cylinders(a(0), a(1)),
        17 => tb::concentric_cylinders(a(0), a(1)),
        18 => tb::plane_to_tube_row(a(0), a(1)),
        19 => tb::strip_to_cylinder(a(0), a(1), a(2), a(3)),
        25 => rel::summation_remainder(&v),
        37 => rel::two_surface_exchange(a(0), a(1), a(2), a(3), a(4)),
        38 => rel::reradiating_exchange(a(0), a(1), a(2), a(3), a(4)),
        39 => rel::shielded_plates_exchange(
            a(0),
            a(1),
            a(2),
            args.get(3)
                .and_then(|&s| whole(s, u16::MAX))
                .map_or(0, u32::from),
        ),
        41 => sv::sphere_to_parallel_rectangle_offset(a(0), a(1), a(2), a(3), a(4)),
        42 => sv::sphere_to_coaxial_annulus(a(0), a(1), a(2)),
        43 => sv::sphere_to_triangle(point(&v, 0), point(&v, 3), point(&v, 6)),
        44 => tb::parallel_cylinders_unequal(a(0), a(1), a(2)),
        3 => dp::coaxial_disks(a(0), a(1), a(2)),
        4 => dp::disk_to_coaxial_annulus(a(0), a(1), a(2), a(3)),
        5 => cyl::cylinder_end_to_end(a(0), a(1)),
        6 => cyl::cylinder_end_to_side(a(0), a(1)),
        7 => cyl::cylinder_side_to_end(a(0), a(1)),
        8 => cyl::cylinder_side_to_self(a(0), a(1)),
        20 => ev::element_to_parallel_rectangle(a(0), a(1), a(2)),
        21 => ev::element_to_perpendicular_rectangle(a(0), a(1), a(2)),
        22 => ev::element_to_coaxial_disk(a(0), a(1)),
        23 => ev::element_to_sphere(a(0), a(1)),
        24 => off::parallel_rectangles_offset(rect(&v, 0), rect(&v, 4), a(8)),
        26 => cyl::coaxial_cylinders_outer_to_inner(a(0), a(1), a(2)),
        27 => cyl::coaxial_cylinders_inner_to_outer(a(0), a(1), a(2)),
        28 => cyl::coaxial_cylinders_outer_to_self(a(0), a(1), a(2)),
        29 => cyl::coaxial_cylinders_outer_to_end(a(0), a(1), a(2)),
        30 => dp::annulus_to_coaxial_disk(a(0), a(1), a(2), a(3)),
        31 => dp::annulus_to_coaxial_annulus(a(0), a(1), a(2), a(3), a(4)),
        32 => ev::element_to_parallel_rectangle_offset(a(0), a(1), a(2), a(3), a(4)),
        33 => ev::element_to_perpendicular_rectangle_offset(a(0), a(1), a(2), a(3), a(4)),
        34 => ev::element_to_parallel_disk_offset(a(0), a(1), a(2)),
        35 => ev::element_to_parallel_annulus_offset(a(0), a(1), a(2), a(3)),
        36 => off::perpendicular_rectangles_offset(rect(&v, 0), rect(&v, 4)),
        45 => cn::cone_lateral_to_base(a(0)),
        46 => cn::cone_lateral_to_lateral(a(0)),
        47 => cn::frustum_end_to_lateral(a(0), a(1), a(2)),
        48 => cn::frustum_lateral_to_end(a(0), a(1), a(2)),
        49 => cn::frustum_lateral_to_lateral(a(0), a(1), a(2)),
        _ => return Err(Fault::BadCall("unknown function number")),
    };
    match r {
        Ok(x) => {
            out.push(x.to_f64());
            Ok(())
        }
        Err(e) => Err(Fault::Core(fault_of(&e, names))),
    }
}

/// Status for a standard deviation that is negative, infinite or NaN.
pub const RM_VIEWFACTOR_WASM_BAD_STD_DEV: i32 = 101;
/// Status for a result that has no correct standard deviation at this point.
pub const RM_VIEWFACTOR_WASM_UNAVAILABLE: i32 = 102;

/// The reason that an uncertain call failed.
#[derive(Clone, Debug)]
pub enum UncertainFault {
    /// The module refused the call before the core ran.
    BadCall(&'static str),
    /// The plain call refused the nominal values.
    Core(ricemath_viewfactor_capi::Fault),
    /// A bad standard deviation; the text is the message of the core.
    BadStdDev(String),
    /// The only output is unavailable; the text is the reason.
    Unavailable(&'static str),
}

// The first `N` values of `s`, as an array.
fn array<T: Copy, const N: usize>(s: &[T]) -> Result<[T; N], UncertainFault> {
    s.get(..N)
        .and_then(|p| <[T; N]>::try_from(p).ok())
        .ok_or(UncertainFault::BadCall("wrong argument count"))
}

type Note = Option<&'static str>;

// Push value, std_dev, warning flag and the gradient; give the name of the warned input.
fn finish<T: Float, const N: usize>(
    r: Result<Propagated<T, N>, UncertainError>,
    names: &[&str],
    out: &mut Vec<f64>,
    note: &mut Note,
) -> Result<(), UncertainFault> {
    match r {
        Ok(p) => {
            out.push(p.output.value.to_f64());
            out.push(p.output.std_dev.to_f64());
            *note = p.output.warning.map(|w| w.input);
            out.push(if note.is_some() { 1.0 } else { 0.0 });
            out.extend(p.gradient.iter().map(|g| g.to_f64()));
            Ok(())
        }
        Err(UncertainError::Plain(e)) => Err(UncertainFault::Core(fault_of(&e, names))),
        Err(UncertainError::Unavailable(u)) => Err(UncertainFault::Unavailable(u.reason)),
        Err(e) => Err(UncertainFault::BadStdDev(e.to_string())),
    }
}

/// Call the uncertain form of one function. `args` holds the values of the plain call, then one
/// standard deviation for each real input (the count of `shields` has none). The results are the
/// value, the standard deviation, a flag (1 when a `near_limit` warning follows) and the gradient;
/// `note` names the input of the warning. The inputs are independent.
///
/// # Errors
/// [`UncertainFault`] for a refused call, a core error, a bad standard deviation, or an
/// unavailable output.
pub fn call_u<T: Float>(
    function: u32,
    args: &[f64],
    out: &mut Vec<f64>,
    note: &mut Note,
) -> Result<(), UncertainFault> {
    if args.len() > MAX_VALUES {
        return Err(UncertainFault::BadCall("too many values"));
    }
    let names = arg_names(function).ok_or(UncertainFault::BadCall("unknown function number"))?;
    let reals = if function == 39 { 3 } else { names.len() };
    if matches!(function, 25 | 40 | 43 | 50) {
        return Err(UncertainFault::BadCall("no uncertain form"));
    }
    if args.len() != names.len() + reals {
        return Err(UncertainFault::BadCall("wrong argument count"));
    }
    let all: Vec<T> = args.iter().map(|&x| T::from_f64(x)).collect();
    let (v, s) = all.split_at(names.len());
    macro_rules! p {
        ($f:expr, $n:literal) => {
            finish::<T, $n>($f(array(v)?, array(s)?, None), names, out, note)
        };
    }
    match function {
        0 => p!(rel::reciprocity_propagate, 3),
        1 => p!(rp::parallel_rectangles_propagate, 3),
        2 => p!(rp::perpendicular_rectangles_propagate, 3),
        3 => p!(dp::coaxial_disks_propagate, 3),
        4 => p!(dp::disk_to_coaxial_annulus_propagate, 4),
        5 => p!(cyl::cylinder_end_to_end_propagate, 2),
        6 => p!(cyl::cylinder_end_to_side_propagate, 2),
        7 => p!(cyl::cylinder_side_to_end_propagate, 2),
        8 => p!(cyl::cylinder_side_to_self_propagate, 2),
        9 => p!(sv::sphere_to_coaxial_disk_propagate, 2),
        10 => p!(sv::sphere_to_rectangle_corner_propagate, 3),
        11 => p!(sv::concentric_spheres_propagate, 2),
        12 => p!(st::crossed_strings_propagate, 3),
        13 => p!(st::parallel_strips_propagate, 2),
        14 => p!(st::strips_common_edge_propagate, 3),
        15 => p!(st::parallel_strips_offset_propagate, 4),
        16 => p!(tb::parallel_cylinders_propagate, 2),
        17 => p!(tb::concentric_cylinders_propagate, 2),
        18 => p!(tb::plane_to_tube_row_propagate, 2),
        19 => p!(tb::strip_to_cylinder_propagate, 4),
        20 => p!(ev::element_to_parallel_rectangle_propagate, 3),
        21 => p!(ev::element_to_perpendicular_rectangle_propagate, 3),
        22 => p!(ev::element_to_coaxial_disk_propagate, 2),
        23 => p!(ev::element_to_sphere_propagate, 2),
        24 => p!(off::parallel_rectangles_offset_propagate, 9),
        36 => p!(off::perpendicular_rectangles_offset_propagate, 8),
        26 => p!(cyl::coaxial_cylinders_outer_to_inner_propagate, 3),
        27 => p!(cyl::coaxial_cylinders_inner_to_outer_propagate, 3),
        28 => p!(cyl::coaxial_cylinders_outer_to_self_propagate, 3),
        29 => p!(cyl::coaxial_cylinders_outer_to_end_propagate, 3),
        30 => p!(dp::annulus_to_coaxial_disk_propagate, 4),
        31 => p!(dp::annulus_to_coaxial_annulus_propagate, 5),
        32 => p!(ev::element_to_parallel_rectangle_offset_propagate, 5),
        33 => p!(ev::element_to_perpendicular_rectangle_offset_propagate, 5),
        34 => p!(ev::element_to_parallel_disk_offset_propagate, 3),
        35 => p!(ev::element_to_parallel_annulus_offset_propagate, 4),
        37 => p!(rel::two_surface_exchange_propagate, 5),
        38 => p!(rel::reradiating_exchange_propagate, 5),
        39 => {
            let shields = args
                .get(3)
                .and_then(|&k| whole(k, u16::MAX))
                .map_or(0, u32::from);
            let r = rel::shielded_plates_exchange_propagate(array(v)?, array(s)?, None, shields);
            finish::<T, 3>(r, names, out, note)
        }
        41 => p!(sv::sphere_to_parallel_rectangle_offset_propagate, 5),
        42 => p!(sv::sphere_to_coaxial_annulus_propagate, 3),
        44 => p!(tb::parallel_cylinders_unequal_propagate, 3),
        45 => p!(cn::cone_lateral_to_base_propagate, 1),
        46 => p!(cn::cone_lateral_to_lateral_propagate, 1),
        47 => p!(cn::frustum_end_to_lateral_propagate, 3),
        48 => p!(cn::frustum_lateral_to_end_propagate, 3),
        49 => p!(cn::frustum_lateral_to_lateral_propagate, 3),
        _ => Err(UncertainFault::BadCall("no uncertain form")),
    }
}

#[derive(Debug)]
struct State {
    text: Vec<u8>,
    args: Vec<f64>,
    result: Vec<f64>,
    detail: RmViewfactorErrorDetail,
}

fn empty_detail(code: i32) -> RmViewfactorErrorDetail {
    RmViewfactorErrorDetail {
        code,
        set: 0,
        expected: 0,
        found: 0,
        index: 0,
        expected_value: 0.0,
        found_value: 0.0,
        field: [0; 32],
        reason: [0; 128],
    }
}

std::thread_local! {
    static STATE: RefCell<State> = const {
        RefCell::new(State { text: Vec::new(), args: Vec::new(), result: Vec::new(), detail: RmViewfactorErrorDetail {
            code: 0, set: 0, expected: 0, found: 0, index: 0, expected_value: 0.0,
            found_value: 0.0, field: [0; 32], reason: [0; 128],
        } })
    };
}

fn addr<T>(p: *const T) -> u32 {
    u32::try_from(p.addr()).unwrap_or(0)
}

fn run<T: Float>(function: u32) -> i32 {
    STATE.with_borrow_mut(|s| {
        s.result.clear();
        let outcome = call::<T>(function, &s.args, &mut s.result);
        let (code, detail) = match outcome {
            Ok(()) => (0, empty_detail(0)),
            Err(Fault::BadCall(_)) => (
                RM_VIEWFACTOR_WASM_BAD_CALL,
                empty_detail(RM_VIEWFACTOR_WASM_BAD_CALL),
            ),
            Err(Fault::Core(f)) => (f.detail().code, f.detail()),
        };
        s.detail = detail;
        code
    })
}

fn run_u<T: Float>(function: u32) -> i32 {
    STATE.with_borrow_mut(|s| {
        s.result.clear();
        let mut note: Note = None;
        let outcome = call_u::<T>(function, &s.args, &mut s.result, &mut note);
        let mut text = note.unwrap_or("").to_owned();
        let (code, detail) = match outcome {
            Ok(()) => (0, empty_detail(0)),
            Err(UncertainFault::BadCall(_)) => (
                RM_VIEWFACTOR_WASM_BAD_CALL,
                empty_detail(RM_VIEWFACTOR_WASM_BAD_CALL),
            ),
            Err(UncertainFault::BadStdDev(m)) => {
                text = m;
                (
                    RM_VIEWFACTOR_WASM_BAD_STD_DEV,
                    empty_detail(RM_VIEWFACTOR_WASM_BAD_STD_DEV),
                )
            }
            Err(UncertainFault::Unavailable(r)) => {
                r.clone_into(&mut text);
                (
                    RM_VIEWFACTOR_WASM_UNAVAILABLE,
                    empty_detail(RM_VIEWFACTOR_WASM_UNAVAILABLE),
                )
            }
            Err(UncertainFault::Core(f)) => (f.detail().code, f.detail()),
        };
        s.text = text.into_bytes();
        s.text.push(0);
        s.detail = detail;
        code
    })
}

/// Uncertain call in `f64`: the argument list holds the values, then the standard deviations.
/// Returns the status. The results are the value, the standard deviation, a warning flag and
/// the gradient.
#[unsafe(no_mangle)]
pub extern "C" fn rm_viewfactor_wasm_call_u(function: u32) -> i32 {
    run_u::<f64>(function)
}

/// As `rm_viewfactor_wasm_call_u`, but each argument is rounded to `f32` first.
#[unsafe(no_mangle)]
pub extern "C" fn rm_viewfactor_wasm_call_u_f32(function: u32) -> i32 {
    run_u::<f32>(function)
}

/// Address of the NUL-terminated text of the last uncertain call: the name of the input of a
/// warning, or the message of a failure of kind bad `std_dev` or unavailable.
#[unsafe(no_mangle)]
pub extern "C" fn rm_viewfactor_wasm_text_ptr() -> u32 {
    STATE.with_borrow(|s| addr(s.text.as_ptr()))
}

/// Size the argument list to `count` values and return its address; 0 when `count` is too large.
#[unsafe(no_mangle)]
pub extern "C" fn rm_viewfactor_wasm_args(count: u32) -> u32 {
    STATE.with_borrow_mut(|s| {
        let n = usize::try_from(count).unwrap_or(usize::MAX);
        if n > MAX_VALUES {
            return 0;
        }
        s.args.clear();
        s.args.resize(n, 0.0);
        addr(s.args.as_ptr())
    })
}

/// Call function number `function` with the argument list, in `f64`. Returns the status.
#[unsafe(no_mangle)]
pub extern "C" fn rm_viewfactor_wasm_call(function: u32) -> i32 {
    run::<f64>(function)
}

/// As `rm_viewfactor_wasm_call`, but each argument is rounded to `f32` first.
#[unsafe(no_mangle)]
pub extern "C" fn rm_viewfactor_wasm_call_f32(function: u32) -> i32 {
    run::<f32>(function)
}

/// Address of the result list of the last call.
#[unsafe(no_mangle)]
pub extern "C" fn rm_viewfactor_wasm_result_ptr() -> u32 {
    STATE.with_borrow(|s| addr(s.result.as_ptr()))
}

/// Number of values in the result list of the last call.
#[unsafe(no_mangle)]
pub extern "C" fn rm_viewfactor_wasm_result_len() -> u32 {
    STATE.with_borrow(|s| u32::try_from(s.result.len()).unwrap_or(0))
}

/// Address of the detail record of the last call (the record of the C library).
#[unsafe(no_mangle)]
pub extern "C" fn rm_viewfactor_wasm_error_ptr() -> u32 {
    STATE.with_borrow(|s| addr(&raw const s.detail))
}

/// Number of functions.
#[unsafe(no_mangle)]
pub extern "C" fn rm_viewfactor_wasm_function_count() -> u32 {
    u32::try_from(FUNCTION_NAMES.len()).unwrap_or(0)
}

/// Address of the NUL-terminated name of a function, or 0 for an unknown number.
#[unsafe(no_mangle)]
pub extern "C" fn rm_viewfactor_wasm_function_name(function: u32) -> u32 {
    usize::try_from(function)
        .ok()
        .and_then(|i| FUNCTION_NAMES.get(i))
        .map_or(0, |n| addr(n.as_ptr()))
}

/// Address of the NUL-terminated name of a status.
#[unsafe(no_mangle)]
pub extern "C" fn rm_viewfactor_wasm_status_name(status: i32) -> u32 {
    if status == RM_VIEWFACTOR_WASM_BAD_CALL {
        return addr(c"bad_call".as_ptr());
    }
    if status == RM_VIEWFACTOR_WASM_BAD_STD_DEV {
        return addr(c"bad_std_dev".as_ptr());
    }
    if status == RM_VIEWFACTOR_WASM_UNAVAILABLE {
        return addr(c"unavailable".as_ptr());
    }
    addr(ricemath_viewfactor_capi::rm_viewfactor_error_kind_name(
        status,
    ))
}

/// Address of the NUL-terminated version text.
#[unsafe(no_mangle)]
pub extern "C" fn rm_viewfactor_wasm_version() -> u32 {
    addr::<c_char>(ricemath_viewfactor_capi::rm_viewfactor_version())
}

#[cfg(test)]
mod tests {
    use super::*;
    type Row = (u32, &'static [f64]);
    const CASES: [Row; 49] = [
        (0, &[0.5, 1.0, 2.0]),
        (1, &[1.0, 2.0, 3.0]),
        (2, &[1.0, 2.0, 3.0]),
        (9, &[1.0, 2.0]),
        (10, &[1.0, 2.0, 3.0]),
        (11, &[1.0, 2.0]),
        (12, &[5.0, 3.0, 2.0]),
        (13, &[1.0, 2.0]),
        (14, &[1.0, 2.0, 1.0]),
        (15, &[1.0, 2.0, 0.5, 1.0]),
        (16, &[1.0, 3.0]),
        (17, &[1.0, 2.0]),
        (18, &[1.0, 3.0]),
        (19, &[1.0, -1.0, 1.0, 3.0]),
        (25, &[0.2, 0.3]),
        (37, &[0.5, 0.6, 1.0, 2.0, 0.4]),
        (38, &[0.5, 0.6, 1.0, 2.0, 0.4]),
        (39, &[0.5, 0.6, 0.7, 2.0]),
        (41, &[0.0, 1.0, 0.0, 1.0, 1.0]),
        (42, &[0.5, 1.0, 1.0]),
        (43, &[1.0, 0.0, 1.0, 0.0, 1.0, 1.0, 0.0, 0.0, 1.0]),
        (44, &[1.0, 2.0, 4.0]),
        (45, &[0.5]),
        (46, &[0.5]),
        (47, &[1.0, 2.0, 1.0]),
        (48, &[1.0, 2.0, 1.0]),
        (49, &[1.0, 2.0, 1.0]),
        (5, &[1.0, 2.0]),
        (6, &[1.0, 2.0]),
        (7, &[1.0, 2.0]),
        (8, &[1.0, 2.0]),
        (26, &[0.5, 1.0, 2.0]),
        (27, &[0.5, 1.0, 2.0]),
        (28, &[0.5, 1.0, 2.0]),
        (29, &[0.5, 1.0, 2.0]),
        (3, &[1.0, 2.0, 1.5]),
        (4, &[1.0, 0.5, 1.5, 1.0]),
        (30, &[0.5, 1.0, 1.5, 1.0]),
        (31, &[0.5, 1.0, 0.5, 1.0, 1.0]),
        (20, &[1.0, 2.0, 3.0]),
        (21, &[1.0, 2.0, 3.0]),
        (22, &[1.0, 2.0]),
        (23, &[1.0, 3.0]),
        (32, &[0.0, 1.0, 0.0, 1.0, 1.0]),
        (33, &[1.0, 0.0, 1.0, 0.0, 1.0]),
        (34, &[1.0, 2.0, 0.5]),
        (35, &[0.5, 1.0, 2.0, 0.5]),
        (24, &[0.0, 1.0, 0.0, 1.0, 0.0, 1.0, 0.0, 1.0, 1.0]),
        (36, &[0.0, 1.0, 0.0, 1.0, 0.0, 1.0, 1.0, 2.0]),
    ];

    // The core called directly, with the argument order of the core signature.
    fn direct<T: Float>(f: u32, x: &[f64]) -> Result<T, Error> {
        let a = |k: usize| T::from_f64(x.get(k).copied().unwrap_or(0.0));
        let r = |k: usize| Rect {
            x0: a(k),
            x1: a(k + 1),
            y0: a(k + 2),
            y1: a(k + 3),
        };
        match f {
            5 => ricemath_viewfactor::cylinder_end_to_end(a(0), a(1)),
            6 => ricemath_viewfactor::cylinder_end_to_side(a(0), a(1)),
            7 => ricemath_viewfactor::cylinder_side_to_end(a(0), a(1)),
            8 => ricemath_viewfactor::cylinder_side_to_self(a(0), a(1)),
            26 => cyl::coaxial_cylinders_outer_to_inner(a(0), a(1), a(2)),
            27 => cyl::coaxial_cylinders_inner_to_outer(a(0), a(1), a(2)),
            28 => cyl::coaxial_cylinders_outer_to_self(a(0), a(1), a(2)),
            29 => cyl::coaxial_cylinders_outer_to_end(a(0), a(1), a(2)),
            3 => ricemath_viewfactor::coaxial_disks(a(0), a(1), a(2)),
            4 => ricemath_viewfactor::disk_to_coaxial_annulus(a(0), a(1), a(2), a(3)),
            30 => dp::annulus_to_coaxial_disk(a(0), a(1), a(2), a(3)),
            31 => dp::annulus_to_coaxial_annulus(a(0), a(1), a(2), a(3), a(4)),
            20 => ricemath_viewfactor::element_to_parallel_rectangle(a(0), a(1), a(2)),
            21 => ricemath_viewfactor::element_to_perpendicular_rectangle(a(0), a(1), a(2)),
            22 => ricemath_viewfactor::element_to_coaxial_disk(a(0), a(1)),
            23 => ricemath_viewfactor::element_to_sphere(a(0), a(1)),
            32 => ev::element_to_parallel_rectangle_offset(a(0), a(1), a(2), a(3), a(4)),
            33 => ev::element_to_perpendicular_rectangle_offset(a(0), a(1), a(2), a(3), a(4)),
            34 => ev::element_to_parallel_disk_offset(a(0), a(1), a(2)),
            35 => ev::element_to_parallel_annulus_offset(a(0), a(1), a(2), a(3)),
            24 => ricemath_viewfactor::parallel_rectangles_offset(r(0), r(4), a(8)),
            0 => ricemath_viewfactor::reciprocity(a(0), a(1), a(2)),
            1 => ricemath_viewfactor::parallel_rectangles(a(0), a(1), a(2)),
            2 => ricemath_viewfactor::perpendicular_rectangles(a(0), a(1), a(2)),
            9 => ricemath_viewfactor::sphere_to_coaxial_disk(a(0), a(1)),
            10 => ricemath_viewfactor::sphere_to_rectangle_corner(a(0), a(1), a(2)),
            11 => ricemath_viewfactor::concentric_spheres(a(0), a(1)),
            12 => ricemath_viewfactor::crossed_strings(a(0), a(1), a(2)),
            13 => ricemath_viewfactor::parallel_strips(a(0), a(1)),
            14 => ricemath_viewfactor::strips_common_edge(a(0), a(1), a(2)),
            15 => ricemath_viewfactor::parallel_strips_offset(a(0), a(1), a(2), a(3)),
            16 => ricemath_viewfactor::parallel_cylinders(a(0), a(1)),
            17 => ricemath_viewfactor::concentric_cylinders(a(0), a(1)),
            18 => ricemath_viewfactor::plane_to_tube_row(a(0), a(1)),
            19 => ricemath_viewfactor::strip_to_cylinder(a(0), a(1), a(2), a(3)),
            25 => ricemath_viewfactor::summation_remainder(&[a(0), a(1)]),
            37 => {
                ricemath_viewfactor::relations::two_surface_exchange(a(0), a(1), a(2), a(3), a(4))
            }
            38 => {
                ricemath_viewfactor::relations::reradiating_exchange(a(0), a(1), a(2), a(3), a(4))
            }
            39 => ricemath_viewfactor::relations::shielded_plates_exchange(a(0), a(1), a(2), 2),
            41 => sv::sphere_to_parallel_rectangle_offset(a(0), a(1), a(2), a(3), a(4)),
            42 => sv::sphere_to_coaxial_annulus(a(0), a(1), a(2)),
            43 => {
                sv::sphere_to_triangle([a(0), a(1), a(2)], [a(3), a(4), a(5)], [a(6), a(7), a(8)])
            }
            44 => tb::parallel_cylinders_unequal(a(0), a(1), a(2)),
            45 => cn::cone_lateral_to_base(a(0)),
            46 => cn::cone_lateral_to_lateral(a(0)),
            47 => cn::frustum_end_to_lateral(a(0), a(1), a(2)),
            48 => cn::frustum_lateral_to_end(a(0), a(1), a(2)),
            49 => cn::frustum_lateral_to_lateral(a(0), a(1), a(2)),
            _ => off::perpendicular_rectangles_offset(r(0), r(4)),
        }
    }

    fn load(x: &[f64]) {
        // A native address does not fit in u32, so the test sets the list directly.
        STATE.with_borrow_mut(|s| s.args = x.to_vec());
    }

    fn result() -> Vec<f64> {
        STATE.with_borrow(|s| s.result.clone())
    }

    fn no_result() {
        assert_eq!(result().len(), 0);
    }

    #[test]
    fn each_function_gives_the_core_bits() {
        for (f, x) in CASES {
            load(x);
            assert_eq!(rm_viewfactor_wasm_call(f), 0, "f64 function {f}");
            let want = direct::<f64>(f, x).map(f64::to_bits);
            assert_eq!(
                result().iter().map(|v| v.to_bits()).collect::<Vec<_>>(),
                [want.unwrap_or(0)]
            );
            assert_eq!(rm_viewfactor_wasm_call_f32(f), 0, "f32 function {f}");
            let want = direct::<f32>(f, x).map(|v| f64::from(v).to_bits());
            assert_eq!(
                result().iter().map(|v| v.to_bits()).collect::<Vec<_>>(),
                [want.unwrap_or(0)]
            );
        }
    }

    #[test]
    fn a_core_error_gives_its_c_code_and_detail() {
        load(&[-1.0, 2.0]);
        assert_eq!(rm_viewfactor_wasm_call(5), 257);
        no_result();
        STATE.with_borrow(|s| {
            assert_eq!(s.detail.code, 257);
            assert_eq!(
                s.detail.field.first().map(|c| c.to_ne_bytes()[0]),
                Some(b'r')
            );
        });
        load(&[0.5, 1.0, -2.0]);
        assert_eq!(rm_viewfactor_wasm_call(26), 769);
        load(&[1.0, 0.5, 1.5, -1.0]);
        assert_eq!(rm_viewfactor_wasm_call(4), 1025);
        load(&[1.0, 2.0, 3.0]);
        assert_eq!(rm_viewfactor_wasm_call(20), 0);
        load(&[1.0, -2.0, 3.0]);
        assert_eq!(rm_viewfactor_wasm_call(20), 513);
        load(&[1.0, 3.0, 0.5]);
        assert_eq!(rm_viewfactor_wasm_call(34), 0);
        load(&[1.0, 0.0, 1.0, 0.0, 1.0, 0.0, 1.0, 5.0]);
        let status = rm_viewfactor_wasm_call(36);
        assert!(status == 0 || status & 255 == 1);
    }

    #[test]
    fn a_core_error_of_each_new_module_gives_its_code() {
        let field = |c: u8| {
            STATE.with_borrow(|s| s.detail.field.first().map(|x| x.to_ne_bytes()[0]) == Some(c))
        };
        for (f, x, code, name) in [
            (1_u32, &[1.0, -1.0, 1.0][..], 513, b'b'),
            (0, &[2.0, 1.0, 1.0], 257, b'f'),
            (11, &[2.0, 1.0], 513, b'r'),
            (13, &[-1.0, 1.0], 257, b'w'),
            (16, &[1.0, -3.0], 513, b'd'),
        ] {
            load(x);
            assert_eq!(rm_viewfactor_wasm_call(f), code, "function {f}");
            assert!(field(name), "field of function {f}");
            no_result();
        }
        load(&[2.0, 1.0]);
        assert_eq!(rm_viewfactor_wasm_call(40), 100);
    }

    #[test]
    fn the_gray_enclosure_gives_the_core_flows() {
        let x = [2.0, 0.5, 0.5, 0.5, 0.5, 1.0, 2.0, 0.8, 0.6, 10.0, 5.0];
        load(&x);
        assert_eq!(rm_viewfactor_wasm_call(40), 0);
        let (mut work, mut q) = ([0.0_f64; 6], [0.0_f64; 2]);
        let core = ricemath_viewfactor::relations::gray_enclosure_heat_flows(
            2,
            &x[1..5],
            &x[5..7],
            &x[7..9],
            &x[9..11],
            &mut work,
            &mut q,
        );
        assert!(core.is_ok());
        assert_eq!(
            result().iter().map(|v| v.to_bits()).collect::<Vec<_>>(),
            q.iter().map(|v| v.to_bits()).collect::<Vec<_>>()
        );
        assert_eq!(rm_viewfactor_wasm_call_f32(40), 0);
        assert_eq!(result().len(), 2);
        load(&[1.0, 0.5, 1.0, 1.0, 1.0]);
        assert_eq!(rm_viewfactor_wasm_call(40) & 255, 1);
        no_result();
    }

    #[test]
    fn a_wrong_call_gives_100_and_no_result() {
        load(&[1.0, 2.0, 3.0]);
        assert_eq!(rm_viewfactor_wasm_call(1), 0);
        load(&[1.0, 2.0]);
        assert_eq!(rm_viewfactor_wasm_call(1), RM_VIEWFACTOR_WASM_BAD_CALL);
        no_result();
        load(&[0.5, 0.6, 0.7, 1.5]);
        assert_eq!(rm_viewfactor_wasm_call(39), RM_VIEWFACTOR_WASM_BAD_CALL);
        no_result();
        load(&[1.0]);
        assert_eq!(rm_viewfactor_wasm_call(5), RM_VIEWFACTOR_WASM_BAD_CALL);
        no_result();
        load(&[1.0, 2.0]);
        assert_eq!(rm_viewfactor_wasm_call(9999), RM_VIEWFACTOR_WASM_BAD_CALL);
        assert_eq!(rm_viewfactor_wasm_call_f32(0), RM_VIEWFACTOR_WASM_BAD_CALL);
        no_result();
        assert_eq!(rm_viewfactor_wasm_result_len(), 0);
        assert_eq!(rm_viewfactor_wasm_args(16_777_217), 0);
        let mut out = Vec::new();
        assert!(matches!(
            call::<f64>(5, &[1.0], &mut out),
            Err(Fault::BadCall(_))
        ));
    }

    #[test]
    fn function_names_have_the_count_of_the_c_exports() {
        let c_exports = include_str!("../../capi/src/lib.rs")
            .lines()
            .filter(|l| {
                l.starts_with("vf!(\"")
                    || (l.starts_with("pub unsafe extern \"C\" fn rm_viewfactor_")
                        && !l.contains("_f32"))
            })
            .count();
        let appended = 1; // the polygon function has no C export of this form
        assert_eq!(c_exports + appended, FUNCTION_NAMES.len());
        assert_eq!(rm_viewfactor_wasm_function_count(), 51);
        assert_eq!(rm_viewfactor_wasm_function_name(51), 0);
    }
}
