//! Validation report for every crate-root function, replayed for both float types.
mod common;

use ricemath_viewfactor::{
    Float, Rect, coaxial_disks, concentric_cylinders, concentric_spheres, crossed_strings,
    cylinder_end_to_end, cylinder_end_to_side, cylinder_side_to_end, cylinder_side_to_self,
    disk_to_coaxial_annulus, element_to_coaxial_disk, element_to_parallel_rectangle,
    element_to_perpendicular_rectangle, element_to_sphere, parallel_cylinders, parallel_rectangles,
    parallel_rectangles_offset, parallel_strips, parallel_strips_offset, perpendicular_rectangles,
    plane_to_tube_row, reciprocity, sphere_to_coaxial_disk, sphere_to_rectangle_corner,
    strip_to_cylinder, strips_common_edge, summation_remainder,
};

fn rect<T: Float>(v: &[T]) -> Rect<T> {
    Rect {
        x0: v[0],
        x1: v[1],
        y0: v[2],
        y1: v[3],
    }
}

fn reports<T: Float>() -> [(&'static str, common::Report); 26] {
    macro_rules! entry {
        ($name:ident, $f:expr) => {
            (
                stringify!($name),
                common::replay::<T, _>(stringify!($name), $f),
            )
        };
    }
    [
        entry!(reciprocity, |a| reciprocity(a[0], a[1], a[2])),
        entry!(summation_remainder, |a| summation_remainder(a)),
        entry!(parallel_rectangles, |a| parallel_rectangles(
            a[0], a[1], a[2]
        )),
        entry!(perpendicular_rectangles, |a| perpendicular_rectangles(
            a[0], a[1], a[2]
        )),
        entry!(coaxial_disks, |a| coaxial_disks(a[0], a[1], a[2])),
        entry!(disk_to_coaxial_annulus, |a| disk_to_coaxial_annulus(
            a[0], a[1], a[2], a[3]
        )),
        entry!(cylinder_end_to_end, |a| cylinder_end_to_end(a[0], a[1])),
        entry!(cylinder_end_to_side, |a| cylinder_end_to_side(a[0], a[1])),
        entry!(cylinder_side_to_end, |a| cylinder_side_to_end(a[0], a[1])),
        entry!(cylinder_side_to_self, |a| cylinder_side_to_self(a[0], a[1])),
        entry!(sphere_to_coaxial_disk, |a| sphere_to_coaxial_disk(
            a[0], a[1]
        )),
        entry!(sphere_to_rectangle_corner, |a| sphere_to_rectangle_corner(
            a[0], a[1], a[2]
        )),
        entry!(concentric_spheres, |a| concentric_spheres(a[0], a[1])),
        entry!(crossed_strings, |a| crossed_strings(a[0], a[1], a[2])),
        entry!(parallel_strips, |a| parallel_strips(a[0], a[1])),
        entry!(strips_common_edge, |a| strips_common_edge(a[0], a[1], a[2])),
        entry!(parallel_strips_offset, |a| parallel_strips_offset(
            a[0], a[1], a[2], a[3]
        )),
        entry!(parallel_cylinders, |a| parallel_cylinders(a[0], a[1])),
        entry!(concentric_cylinders, |a| concentric_cylinders(a[0], a[1])),
        entry!(plane_to_tube_row, |a| plane_to_tube_row(a[0], a[1])),
        entry!(strip_to_cylinder, |a| strip_to_cylinder(
            a[0], a[1], a[2], a[3]
        )),
        entry!(element_to_parallel_rectangle, |a| {
            element_to_parallel_rectangle(a[0], a[1], a[2])
        }),
        entry!(element_to_perpendicular_rectangle, |a| {
            element_to_perpendicular_rectangle(a[0], a[1], a[2])
        }),
        entry!(element_to_coaxial_disk, |a| element_to_coaxial_disk(
            a[0], a[1]
        )),
        entry!(element_to_sphere, |a| element_to_sphere(a[0], a[1])),
        entry!(parallel_rectangles_offset, |a| parallel_rectangles_offset(
            rect(&a[0..4]),
            rect(&a[4..8]),
            a[8]
        )),
    ]
}

fn report_text() -> String {
    let mut lines = Vec::new();
    for (kind, reports) in [("f64", reports::<f64>()), ("f32", reports::<f32>())] {
        for (function, r) in reports {
            lines.push(format!(
                "    {{\"function\": \"{function}\", \"type\": \"{kind}\", \"rows\": {}, \"error_rows\": {}, \"x_rows\": {}, \"worst\": {:.3}}}",
                r.rows, r.error_rows, r.x_rows, r.worst
            ));
        }
    }
    format!("{{\n  \"functions\": [\n{}\n  ]\n}}\n", lines.join(",\n"))
}

/// Given the fixtures, replay every root export and compare the generated report byte for byte.
#[test]
fn validation_report_matches() {
    let text = report_text();
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/validation-report.json");
    if std::env::var("VIEWF_WRITE_REPORT").as_deref() == Ok("1") {
        std::fs::write(path, text).unwrap();
    } else {
        assert_eq!(std::fs::read_to_string(path).unwrap(), text);
    }
}

fn check_reports<T: Float>() {
    let table = common::Table::read::<T>();
    let fc = table.col("function");
    let ec = table.col("error");
    let xc = table.col("x");
    let kc = table.col("k");
    let reports = reports::<T>();
    let mut order = Vec::new();
    for row in &table.rows {
        if order.last() != Some(&row[fc].as_str()) {
            order.push(row[fc].as_str());
        }
    }
    assert_eq!(
        order,
        reports.iter().map(|(name, _)| *name).collect::<Vec<_>>()
    );
    for (function, r) in &reports {
        let rows: Vec<_> = table
            .rows
            .iter()
            .filter(|row| row[fc] == *function)
            .collect();
        assert_eq!(r.rows, rows.len(), "{function}");
        assert_eq!(
            r.error_rows,
            rows.iter().filter(|row| row[ec] != "-").count(),
            "{function}"
        );
        assert_eq!(
            r.x_rows,
            rows.iter().filter(|row| row[xc] != "-").count(),
            "{function}"
        );
        assert!(r.worst.is_finite(), "{function}: {r:?}");
        for row in rows.iter().filter(|row| row[ec] == "-") {
            assert!(r.worst <= common::num(&row[kc]), "{function}: {r:?}");
        }
    }
    assert_eq!(reports.iter().map(|(_, r)| r.rows).sum::<usize>(), 1063);
}

/// Given both fixture files, all 52 reports cover their rows and stay within their bounds.
#[test]
fn validation_report_counts_and_bounds() {
    check_reports::<f64>();
    check_reports::<f32>();
}
