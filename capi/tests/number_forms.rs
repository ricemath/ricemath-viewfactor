//! Boundary checks and generated coverage for C numeric input forms.
use core::ptr::null_mut;
use ricemath_viewfactor_capi::*;

fn empty_detail() -> RmViewfactorErrorDetail {
    RmViewfactorErrorDetail {
        code: 0,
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

#[test]
fn rounded_forms_refuse_inexact_integers_and_zero_denominators() {
    let mut out = -1.0;
    let mut detail = empty_detail();
    // SAFETY: separate aligned writable locals.
    let code = unsafe {
        rm_viewfactor_reciprocity_i64(1, 9_007_199_254_740_993, 1, &raw mut out, &raw mut detail)
    };
    assert_eq!(code, 1 + 2 * 256);
    assert_eq!(detail.code, code);
    assert_eq!(out, -1.0);
    for value in [
        RmRatio {
            num: 9_007_199_254_740_993,
            den: 1,
        },
        RmRatio { num: 1, den: 0 },
        RmRatio {
            num: i64::MIN,
            den: -1,
        },
    ] {
        // SAFETY: separate aligned writable locals.
        let code = unsafe {
            rm_viewfactor_reciprocity_ratio(
                RmRatio { num: 1, den: 1 },
                value,
                RmRatio { num: 1, den: 1 },
                &raw mut out,
                &raw mut detail,
            )
        };
        assert_eq!(code, 1 + 2 * 256);
        assert_eq!(detail.code, code);
        assert_eq!(out, -1.0);
    }
}

#[test]
fn null_output_precedes_conversion_and_detail_is_cleared_on_success() {
    let mut detail = empty_detail();
    // SAFETY: null output is allowed and detail is an aligned writable local.
    let code =
        unsafe { rm_viewfactor_reciprocity_i64(1, i64::MAX, 1, null_mut(), &raw mut detail) };
    assert_eq!(code, 3 + 4 * 256);
    let mut out = -1.0;
    // SAFETY: separate aligned writable locals.
    let code = unsafe { rm_viewfactor_reciprocity_i64(1, 1, 4, &raw mut out, &raw mut detail) };
    assert_eq!(code, 0);
    assert_eq!(out, 0.25);
    assert_eq!(detail, empty_detail());
}

#[test]
fn float_out_of_range_is_an_error_without_writing_output() {
    let mut out = -1.0_f32;
    // SAFETY: output is an aligned writable local; null detail is allowed.
    let code = unsafe {
        rm_viewfactor_parallel_rectangles_f32(f32::INFINITY, 1.0, 1.0, &raw mut out, null_mut())
    };
    assert_eq!(rm_viewfactor_error_kind(code), RM_VIEWFACTOR_INVALID_INPUT);
    assert_eq!(out, -1.0);
}

#[test]
fn representable_large_integers_and_signed_ratios_succeed() {
    let mut out = -1.0;
    // SAFETY: output is an aligned writable local; null detail is allowed.
    let code = unsafe {
        rm_viewfactor_reciprocity_i64(
            1,
            9_007_199_254_740_994,
            9_007_199_254_740_994,
            &raw mut out,
            null_mut(),
        )
    };
    assert_eq!(code, 0);
    assert_eq!(out, 1.0);
    // SAFETY: output is an aligned writable local; null detail is allowed.
    let code = unsafe {
        rm_viewfactor_reciprocity_ratio(
            RmRatio { num: -1, den: -4 },
            RmRatio { num: 1, den: 1 },
            RmRatio { num: 1, den: 1 },
            &raw mut out,
            null_mut(),
        )
    };
    assert_eq!(code, 0);
    assert_eq!(out, 0.25);
}

#[test]
fn every_indexed_form_is_generated_or_has_a_reason() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap();
    let output = std::process::Command::new("python3")
        .args(["-I", "tools/gen_capi_number_forms.py", "--check"])
        .current_dir(root)
        .output()
        .expect("number forms generator");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let header = std::fs::read_to_string(root.join("capi/include/ricemath_viewfactor.h")).unwrap();
    let source = std::fs::read_to_string(root.join("capi/src/number_forms_generated.rs")).unwrap();
    for line in source
        .lines()
        .filter(|line| line.starts_with("pub unsafe extern"))
    {
        let name = line.split("fn ").nth(1).unwrap().split('(').next().unwrap();
        assert!(
            header.contains(&format!("{name}(")),
            "missing declaration {name}"
        );
    }
}
