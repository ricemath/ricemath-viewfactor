//! Correlated propagation exports: one `_propagate` function for every in-scope plain function.
//!
//! Argument order: `value`, `std_dev`, optional `corr` (row-major N x N, null is the identity), the
//! non-real parameters of the plain call, `out_value`, `out_std_dev`, `out_note`, optional `out_grad`
//! (N values, null skips it), optional `detail`. Results are staged: an output is written only on code 0.
use crate::{
    Fault, RM_VIEWFACTOR_DETAIL_INDEX, RM_VIEWFACTOR_INVALID_INPUT, RM_VIEWFACTOR_NO_VALUE,
    RM_VIEWFACTOR_UNKNOWN_ERROR, RmViewfactorErrorDetail, fault_of, null_code,
};
use ricemath_viewfactor::Float;
use ricemath_viewfactor::uncertain::{Propagated, UncertainError, WarningKind};

/// Raw pointers of one call.
pub(crate) struct Io<T> {
    pub(crate) value: *const T,
    pub(crate) std_dev: *const T,
    pub(crate) corr: *const T,
    pub(crate) out_value: *mut T,
    pub(crate) out_std_dev: *mut T,
    pub(crate) out_note: *mut i32,
    pub(crate) out_grad: *mut T,
    pub(crate) detail: *mut RmViewfactorErrorDetail,
}

pub(crate) fn fail(
    code: i32,
    field: &'static str,
    reason: &'static str,
    index: Option<usize>,
) -> RmViewfactorErrorDetail {
    let mut d = Fault {
        code,
        field,
        reason,
    }
    .detail();
    if let Some(i) = index {
        d.set |= RM_VIEWFACTOR_DETAIL_INDEX;
        d.index = i as u64;
    }
    d
}

pub(crate) fn position_kind(kind: i32, k: usize) -> i32 {
    // The code of kind `kind` at argument position `k` has the same layout as a null-pointer code.
    null_code(k) - crate::RM_VIEWFACTOR_NULL_POINTER + kind
}

fn error_detail<const N: usize>(
    e: &UncertainError,
    names: &[&'static str; N],
    plain: &[&str],
) -> RmViewfactorErrorDetail {
    match e {
        UncertainError::Plain(core) => fault_of(core, plain).detail(),
        UncertainError::BadStdDev { input } => fail(
            position_kind(RM_VIEWFACTOR_INVALID_INPUT, 1),
            "std_dev",
            "std_dev is negative, infinite or NaN",
            names.iter().position(|n| n == input),
        ),
        UncertainError::BadCorrelation { reason } => fail(
            position_kind(RM_VIEWFACTOR_INVALID_INPUT, 2),
            "corr",
            reason,
            None,
        ),
        UncertainError::Unavailable(u) => fail(RM_VIEWFACTOR_NO_VALUE, "", u.reason, None),
        _ => fail(RM_VIEWFACTOR_UNKNOWN_ERROR, "", "", None),
    }
}

fn note_of<const N: usize, T>(p: &Propagated<T, N>, names: &[&'static str; N]) -> i32 {
    p.output.warning.map_or(0, |w| {
        // The only kind today is near_limit (note kind 1).
        let kind = match w.kind {
            WarningKind::NearLimit | _ => 1,
        };
        names.iter().position(|n| *n == w.input).map_or(kind, |k| {
            i32::try_from(k + 1)
                .ok()
                .and_then(|k| k.checked_mul(256))
                .map_or(kind, |k| k + kind)
        })
    })
}

pub(crate) fn write_detail(
    d: RmViewfactorErrorDetail,
    detail: *mut RmViewfactorErrorDetail,
) -> i32 {
    if !detail.is_null() {
        // SAFETY: the caller guarantees a valid aligned write, separate from other arguments.
        unsafe {
            detail.write(d);
        }
    }
    d.code
}

/// Check pointers, read the inputs, call the core, stage and write the outputs.
///
/// # Safety
/// Non-null pointers must be aligned and valid: `value`, `std_dev`, `out_grad` for N elements,
/// `corr` for N*N, the outputs for one write, `detail` for one struct, with no overlap.
pub(crate) unsafe fn go<T: Float, const N: usize>(
    io: &Io<T>,
    extra: usize,
    names: &[&'static str; N],
    plain: &[&str],
    f: impl FnOnce([T; N], [T; N], Option<&[[T; N]; N]>) -> Result<Propagated<T, N>, UncertainError>,
) -> i32 {
    let required = [
        (io.value.is_null(), 0, "value"),
        (io.std_dev.is_null(), 1, "std_dev"),
        (io.out_value.is_null(), 3 + extra, "out_value"),
        (io.out_std_dev.is_null(), 4 + extra, "out_std_dev"),
        (io.out_note.is_null(), 5 + extra, "out_note"),
    ];
    for (null, k, field) in required {
        if null {
            return write_detail(
                fail(null_code(k), field, "the pointer is null", None),
                io.detail,
            );
        }
    }
    // SAFETY: value and std_dev are non-null and valid for N elements.
    let x = unsafe { io.value.cast::<[T; N]>().read() };
    // SAFETY: std_dev is non-null and valid for N elements.
    let u = unsafe { io.std_dev.cast::<[T; N]>().read() };
    let matrix = if io.corr.is_null() {
        None
    } else {
        // SAFETY: corr is non-null and valid for N * N elements.
        Some(unsafe { io.corr.cast::<[[T; N]; N]>().read() })
    };
    #[cfg(feature = "std")]
    let Ok(result) =
        std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| f(x, u, matrix.as_ref())))
    else {
        return write_detail(
            fail(
                crate::RM_VIEWFACTOR_PANIC,
                "",
                "the library had an internal error",
                None,
            ),
            io.detail,
        );
    };
    #[cfg(not(feature = "std"))]
    let result = f(x, u, matrix.as_ref());
    match result {
        Err(e) => write_detail(error_detail(&e, names, plain), io.detail),
        Ok(p) => {
            let note = note_of(&p, names);
            // SAFETY: out_value was checked non-null; the caller guarantees one aligned write.
            unsafe { io.out_value.write(p.output.value) };
            // SAFETY: out_std_dev was checked non-null; the caller guarantees one aligned write.
            unsafe { io.out_std_dev.write(p.output.std_dev) };
            // SAFETY: out_note was checked non-null; the caller guarantees one aligned write.
            unsafe { io.out_note.write(note) };
            if !io.out_grad.is_null() {
                // SAFETY: out_grad is non-null and valid for N elements.
                unsafe { io.out_grad.cast::<[T; N]>().write(p.gradient) };
            }
            write_detail(crate::EMPTY_DETAIL, io.detail)
        }
    }
}

macro_rules! prop {
    ($f64:ident, $f32:ident, $core:path, [$($arg:literal),+]) => {
        prop!(@one $f64, f64, $core, [$($arg),+], [$($arg),+]);
        prop!(@one $f32, f32, $core, [$($arg),+], [$($arg),+]);
    };
    (@one $name:ident, $t:ty, $core:path, [$($arg:literal),+], [$($plain:literal),+]) => {
        #[doc = concat!("Correlated propagation for the plain call with inputs ", $($arg, " "),+, "(see the optional uncertainty header).")]
        ///
        /// # Safety
        /// `value`, `std_dev` and a non-null `out_grad` are valid for one element per input, a non-null `corr`
        /// for the square of that count, outputs and `detail` for one aligned write each, without overlap.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(value: *const $t, std_dev: *const $t, corr: *const $t, out_value: *mut $t, out_std_dev: *mut $t, out_note: *mut i32, out_grad: *mut $t, detail: *mut RmViewfactorErrorDetail) -> i32 {
            let names = [$($arg),+];
            let io = Io { value, std_dev, corr, out_value, out_std_dev, out_note, out_grad, detail };
            // SAFETY: the caller meets the contract of this function.
            unsafe { go(&io, 0, &names, &[$($plain),+], |x, u, c| $core(x, u, c)) }
        }
    };
}

prop!(
    rm_viewfactor_reciprocity_propagate,
    rm_viewfactor_reciprocity_propagate_f32,
    ricemath_viewfactor::relations::reciprocity_propagate,
    ["f12", "a1", "a2"]
);
prop!(
    rm_viewfactor_parallel_rectangles_propagate,
    rm_viewfactor_parallel_rectangles_propagate_f32,
    ricemath_viewfactor::rectangle_pairs::parallel_rectangles_propagate,
    ["a", "b", "c"]
);
prop!(
    rm_viewfactor_perpendicular_rectangles_propagate,
    rm_viewfactor_perpendicular_rectangles_propagate_f32,
    ricemath_viewfactor::rectangle_pairs::perpendicular_rectangles_propagate,
    ["w", "h", "l"]
);
prop!(
    rm_viewfactor_coaxial_disks_propagate,
    rm_viewfactor_coaxial_disks_propagate_f32,
    ricemath_viewfactor::disk_pairs::coaxial_disks_propagate,
    ["r1", "r2", "h"]
);
prop!(
    rm_viewfactor_disk_to_coaxial_annulus_propagate,
    rm_viewfactor_disk_to_coaxial_annulus_propagate_f32,
    ricemath_viewfactor::disk_pairs::disk_to_coaxial_annulus_propagate,
    ["r1", "r_inner", "r_outer", "h"]
);
prop!(
    rm_viewfactor_cylinder_end_to_end_propagate,
    rm_viewfactor_cylinder_end_to_end_propagate_f32,
    ricemath_viewfactor::cylinder_enclosure::cylinder_end_to_end_propagate,
    ["r", "h"]
);
prop!(
    rm_viewfactor_cylinder_end_to_side_propagate,
    rm_viewfactor_cylinder_end_to_side_propagate_f32,
    ricemath_viewfactor::cylinder_enclosure::cylinder_end_to_side_propagate,
    ["r", "h"]
);
prop!(
    rm_viewfactor_cylinder_side_to_end_propagate,
    rm_viewfactor_cylinder_side_to_end_propagate_f32,
    ricemath_viewfactor::cylinder_enclosure::cylinder_side_to_end_propagate,
    ["r", "h"]
);
prop!(
    rm_viewfactor_cylinder_side_to_self_propagate,
    rm_viewfactor_cylinder_side_to_self_propagate_f32,
    ricemath_viewfactor::cylinder_enclosure::cylinder_side_to_self_propagate,
    ["r", "h"]
);
prop!(
    rm_viewfactor_sphere_to_coaxial_disk_propagate,
    rm_viewfactor_sphere_to_coaxial_disk_propagate_f32,
    ricemath_viewfactor::sphere_views::sphere_to_coaxial_disk_propagate,
    ["r", "h"]
);
prop!(
    rm_viewfactor_sphere_to_rectangle_corner_propagate,
    rm_viewfactor_sphere_to_rectangle_corner_propagate_f32,
    ricemath_viewfactor::sphere_views::sphere_to_rectangle_corner_propagate,
    ["a", "b", "h"]
);
prop!(
    rm_viewfactor_concentric_spheres_propagate,
    rm_viewfactor_concentric_spheres_propagate_f32,
    ricemath_viewfactor::sphere_views::concentric_spheres_propagate,
    ["r_inner", "r_outer"]
);
prop!(
    rm_viewfactor_crossed_strings_propagate,
    rm_viewfactor_crossed_strings_propagate_f32,
    ricemath_viewfactor::strips_2d::crossed_strings_propagate,
    ["crossed", "uncrossed", "w1"]
);
prop!(
    rm_viewfactor_parallel_strips_propagate,
    rm_viewfactor_parallel_strips_propagate_f32,
    ricemath_viewfactor::strips_2d::parallel_strips_propagate,
    ["w", "h"]
);
prop!(
    rm_viewfactor_strips_common_edge_propagate,
    rm_viewfactor_strips_common_edge_propagate_f32,
    ricemath_viewfactor::strips_2d::strips_common_edge_propagate,
    ["w1", "w2", "angle"]
);
prop!(
    rm_viewfactor_parallel_strips_offset_propagate,
    rm_viewfactor_parallel_strips_offset_propagate_f32,
    ricemath_viewfactor::strips_2d::parallel_strips_offset_propagate,
    ["w1", "w2", "s", "h"]
);
prop!(
    rm_viewfactor_parallel_cylinders_propagate,
    rm_viewfactor_parallel_cylinders_propagate_f32,
    ricemath_viewfactor::tubes_2d::parallel_cylinders_propagate,
    ["r", "d"]
);
prop!(
    rm_viewfactor_concentric_cylinders_propagate,
    rm_viewfactor_concentric_cylinders_propagate_f32,
    ricemath_viewfactor::tubes_2d::concentric_cylinders_propagate,
    ["r_inner", "r_outer"]
);
prop!(
    rm_viewfactor_plane_to_tube_row_propagate,
    rm_viewfactor_plane_to_tube_row_propagate_f32,
    ricemath_viewfactor::tubes_2d::plane_to_tube_row_propagate,
    ["d", "s"]
);
prop!(
    rm_viewfactor_strip_to_cylinder_propagate,
    rm_viewfactor_strip_to_cylinder_propagate_f32,
    ricemath_viewfactor::tubes_2d::strip_to_cylinder_propagate,
    ["r", "b1", "b2", "c"]
);
prop!(
    rm_viewfactor_element_to_parallel_rectangle_propagate,
    rm_viewfactor_element_to_parallel_rectangle_propagate_f32,
    ricemath_viewfactor::element_views::element_to_parallel_rectangle_propagate,
    ["a", "b", "c"]
);
prop!(
    rm_viewfactor_element_to_perpendicular_rectangle_propagate,
    rm_viewfactor_element_to_perpendicular_rectangle_propagate_f32,
    ricemath_viewfactor::element_views::element_to_perpendicular_rectangle_propagate,
    ["a", "b", "c"]
);
prop!(
    rm_viewfactor_element_to_coaxial_disk_propagate,
    rm_viewfactor_element_to_coaxial_disk_propagate_f32,
    ricemath_viewfactor::element_views::element_to_coaxial_disk_propagate,
    ["r", "h"]
);
prop!(
    rm_viewfactor_element_to_sphere_propagate,
    rm_viewfactor_element_to_sphere_propagate_f32,
    ricemath_viewfactor::element_views::element_to_sphere_propagate,
    ["r", "d"]
);
prop!(
    rm_viewfactor_coaxial_cylinders_outer_to_inner_propagate,
    rm_viewfactor_coaxial_cylinders_outer_to_inner_propagate_f32,
    ricemath_viewfactor::cylinder_enclosure::coaxial_cylinders_outer_to_inner_propagate,
    ["r_inner", "r_outer", "l"]
);
prop!(
    rm_viewfactor_coaxial_cylinders_inner_to_outer_propagate,
    rm_viewfactor_coaxial_cylinders_inner_to_outer_propagate_f32,
    ricemath_viewfactor::cylinder_enclosure::coaxial_cylinders_inner_to_outer_propagate,
    ["r_inner", "r_outer", "l"]
);
prop!(
    rm_viewfactor_coaxial_cylinders_outer_to_self_propagate,
    rm_viewfactor_coaxial_cylinders_outer_to_self_propagate_f32,
    ricemath_viewfactor::cylinder_enclosure::coaxial_cylinders_outer_to_self_propagate,
    ["r_inner", "r_outer", "l"]
);
prop!(
    rm_viewfactor_coaxial_cylinders_outer_to_end_propagate,
    rm_viewfactor_coaxial_cylinders_outer_to_end_propagate_f32,
    ricemath_viewfactor::cylinder_enclosure::coaxial_cylinders_outer_to_end_propagate,
    ["r_inner", "r_outer", "l"]
);
prop!(
    rm_viewfactor_annulus_to_coaxial_disk_propagate,
    rm_viewfactor_annulus_to_coaxial_disk_propagate_f32,
    ricemath_viewfactor::disk_pairs::annulus_to_coaxial_disk_propagate,
    ["r_inner", "r_outer", "r2", "h"]
);
prop!(
    rm_viewfactor_annulus_to_coaxial_annulus_propagate,
    rm_viewfactor_annulus_to_coaxial_annulus_propagate_f32,
    ricemath_viewfactor::disk_pairs::annulus_to_coaxial_annulus_propagate,
    ["r1_inner", "r1_outer", "r2_inner", "r2_outer", "h"]
);
prop!(
    rm_viewfactor_element_to_parallel_rectangle_offset_propagate,
    rm_viewfactor_element_to_parallel_rectangle_offset_propagate_f32,
    ricemath_viewfactor::element_views::element_to_parallel_rectangle_offset_propagate,
    ["x0", "x1", "y0", "y1", "c"]
);
prop!(
    rm_viewfactor_element_to_perpendicular_rectangle_offset_propagate,
    rm_viewfactor_element_to_perpendicular_rectangle_offset_propagate_f32,
    ricemath_viewfactor::element_views::element_to_perpendicular_rectangle_offset_propagate,
    ["d", "y0", "y1", "z0", "z1"]
);
prop!(
    rm_viewfactor_element_to_parallel_disk_offset_propagate,
    rm_viewfactor_element_to_parallel_disk_offset_propagate_f32,
    ricemath_viewfactor::element_views::element_to_parallel_disk_offset_propagate,
    ["r", "h", "e"]
);
prop!(
    rm_viewfactor_element_to_parallel_annulus_offset_propagate,
    rm_viewfactor_element_to_parallel_annulus_offset_propagate_f32,
    ricemath_viewfactor::element_views::element_to_parallel_annulus_offset_propagate,
    ["r_inner", "r_outer", "h", "e"]
);
prop!(
    rm_viewfactor_two_surface_exchange_propagate,
    rm_viewfactor_two_surface_exchange_propagate_f32,
    ricemath_viewfactor::relations::two_surface_exchange_propagate,
    ["e1", "e2", "a1", "a2", "f12"]
);
prop!(
    rm_viewfactor_reradiating_exchange_propagate,
    rm_viewfactor_reradiating_exchange_propagate_f32,
    ricemath_viewfactor::relations::reradiating_exchange_propagate,
    ["e1", "e2", "a1", "a2", "f12"]
);
prop!(
    rm_viewfactor_sphere_to_parallel_rectangle_offset_propagate,
    rm_viewfactor_sphere_to_parallel_rectangle_offset_propagate_f32,
    ricemath_viewfactor::sphere_views::sphere_to_parallel_rectangle_offset_propagate,
    ["x0", "x1", "y0", "y1", "h"]
);
prop!(
    rm_viewfactor_sphere_to_coaxial_annulus_propagate,
    rm_viewfactor_sphere_to_coaxial_annulus_propagate_f32,
    ricemath_viewfactor::sphere_views::sphere_to_coaxial_annulus_propagate,
    ["r_inner", "r_outer", "h"]
);
prop!(
    rm_viewfactor_parallel_cylinders_unequal_propagate,
    rm_viewfactor_parallel_cylinders_unequal_propagate_f32,
    ricemath_viewfactor::tubes_2d::parallel_cylinders_unequal_propagate,
    ["r1", "r2", "d"]
);
prop!(
    rm_viewfactor_cone_lateral_to_base_propagate,
    rm_viewfactor_cone_lateral_to_base_propagate_f32,
    ricemath_viewfactor::cones::cone_lateral_to_base_propagate,
    ["half_angle"]
);
prop!(
    rm_viewfactor_cone_lateral_to_lateral_propagate,
    rm_viewfactor_cone_lateral_to_lateral_propagate_f32,
    ricemath_viewfactor::cones::cone_lateral_to_lateral_propagate,
    ["half_angle"]
);
prop!(
    rm_viewfactor_frustum_end_to_lateral_propagate,
    rm_viewfactor_frustum_end_to_lateral_propagate_f32,
    ricemath_viewfactor::cones::frustum_end_to_lateral_propagate,
    ["r_end", "r_other", "h"]
);
prop!(
    rm_viewfactor_frustum_lateral_to_end_propagate,
    rm_viewfactor_frustum_lateral_to_end_propagate_f32,
    ricemath_viewfactor::cones::frustum_lateral_to_end_propagate,
    ["r_end", "r_other", "h"]
);
prop!(
    rm_viewfactor_frustum_lateral_to_lateral_propagate,
    rm_viewfactor_frustum_lateral_to_lateral_propagate_f32,
    ricemath_viewfactor::cones::frustum_lateral_to_lateral_propagate,
    ["r1", "r2", "h"]
);
// Nine values: the corner order of the two rectangles, then z; errors keep the plain names r1, r2, z.
prop!(@one rm_viewfactor_parallel_rectangles_offset_propagate, f64, ricemath_viewfactor::offset_rectangles::parallel_rectangles_offset_propagate, ["r1_x0", "r1_x1", "r1_y0", "r1_y1", "r2_x0", "r2_x1", "r2_y0", "r2_y1", "z"], ["r1", "r2", "z"]);
prop!(@one rm_viewfactor_parallel_rectangles_offset_propagate_f32, f32, ricemath_viewfactor::offset_rectangles::parallel_rectangles_offset_propagate, ["r1_x0", "r1_x1", "r1_y0", "r1_y1", "r2_x0", "r2_x1", "r2_y0", "r2_y1", "z"], ["r1", "r2", "z"]);

macro_rules! prop_shielded {
    ($name:ident, $t:ty) => {
        /// Correlated propagation for the shielded plates exchange; `shields` follows `corr`.
        ///
        /// # Safety
        /// As for the other propagation exports.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            value: *const $t,
            std_dev: *const $t,
            corr: *const $t,
            shields: u32,
            out_value: *mut $t,
            out_std_dev: *mut $t,
            out_note: *mut i32,
            out_grad: *mut $t,
            detail: *mut RmViewfactorErrorDetail,
        ) -> i32 {
            let names = ["e1", "e2", "e_shield"];
            let io = Io {
                value,
                std_dev,
                corr,
                out_value,
                out_std_dev,
                out_note,
                out_grad,
                detail,
            };
            // SAFETY: the caller meets the contract of this function.
            unsafe {
                go(
                    &io,
                    1,
                    &names,
                    &["e1", "e2", "e_shield", "shields"],
                    |x, u, c| {
                        ricemath_viewfactor::relations::shielded_plates_exchange_propagate(
                            x, u, c, shields,
                        )
                    },
                )
            }
        }
    };
}
prop_shielded!(rm_viewfactor_shielded_plates_exchange_propagate, f64);
prop_shielded!(rm_viewfactor_shielded_plates_exchange_propagate_f32, f32);
// Eight values: the corner order of the two rectangles; errors keep the plain names r1, r2.
prop!(@one rm_viewfactor_perpendicular_rectangles_offset_propagate, f64, ricemath_viewfactor::offset_rectangles::perpendicular_rectangles_offset_propagate, ["r1_x0", "r1_x1", "r1_y0", "r1_y1", "r2_x0", "r2_x1", "r2_y0", "r2_y1"], ["r1", "r2"]);
prop!(@one rm_viewfactor_perpendicular_rectangles_offset_propagate_f32, f32, ricemath_viewfactor::offset_rectangles::perpendicular_rectangles_offset_propagate, ["r1_x0", "r1_x1", "r1_y0", "r1_y1", "r2_x0", "r2_x1", "r2_y0", "r2_y1"], ["r1", "r2"]);
