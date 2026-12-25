//! Validation report for every crate-root function, replayed for both float types.
mod common;

use ricemath_viewfactor::Error;
use ricemath_viewfactor::offset_rectangles::perpendicular_rectangles_offset;
use ricemath_viewfactor::polygon::{PolygonOptions, polygon_view_factor, polygon_work_len};
use ricemath_viewfactor::relations::gray_enclosure_heat_flows;
use ricemath_viewfactor::sphere_views::sphere_to_triangle;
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

/// Column numbers of a data file of `tests/data/`: error, o, scale, k, x.
struct Cols {
    error: usize,
    o: usize,
    scale: usize,
    k: usize,
    x: usize,
}

/// Replays the rows of `function` in a `tests/data/` file. `call` gets the tab fields of a row
/// and gives the outputs; the bound is `k * eps * scale` per output, as in the test of the function.
fn replay_data<T: Float, F: Fn(&[&str]) -> Result<Vec<T>, Error>>(
    text: &str,
    function: &str,
    c: &Cols,
    call: F,
) -> common::Report {
    let list = |s: &str| -> Vec<f64> { s.split(',').map(|v| v.parse().unwrap()).collect() };
    let mut report = common::Report::default();
    for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<&str> = line.split('\t').collect();
        if f[0] != function {
            continue;
        }
        report.rows += 1;
        let got = call(&f);
        if f[c.error] != "-" {
            report.error_rows += 1;
            let ok = match f[c.error].strip_prefix("InvalidInput:") {
                Some(want) => {
                    matches!(&got, Err(Error::InvalidInput { name, .. }) if *name == want)
                }
                None => matches!(&got, Err(Error::NoValue { .. })),
            };
            assert!(ok, "{function}: {line}: {got:?}");
            continue;
        }
        let y = got.unwrap_or_else(|e| panic!("{function}: {line}: {e:?}"));
        let o = list(f[c.o]);
        let x = (f[c.x] != "-").then(|| list(f[c.x]));
        report.x_rows += usize::from(x.is_some());
        let unit = T::EPSILON.to_f64() * f[c.scale].parse::<f64>().unwrap();
        let bound = f[c.k].parse::<f64>().unwrap() * unit;
        assert_eq!(y.len(), o.len(), "{function}: {line}");
        for (i, (v, o)) in y.iter().zip(&o).enumerate() {
            let v = v.to_f64();
            let err = (v - o).abs();
            report.worst = report.worst.max(err / unit);
            assert!(err <= bound && !v.is_nan(), "{function}: {line}: got {v:e}");
            if let Some(x) = &x {
                assert!(
                    (v - x[i]).abs() <= bound + (x[i] - o).abs(),
                    "{function}: {line}"
                );
            }
        }
    }
    assert!(report.rows > 0, "{function}: no rows");
    report
}

fn data_text<T: Float>(f64_text: &'static str, f32_text: &'static str) -> &'static str {
    if T::MANTISSA_DIGITS == 53 {
        f64_text
    } else {
        f32_text
    }
}

fn numbers<T: Float>(s: &str) -> Vec<T> {
    s.split(',')
        .filter(|v| !v.is_empty())
        .map(|v| T::from_f64(v.parse().unwrap()))
        .collect()
}

/// Entries added after the first release; they read their own data files.
fn extra_reports<T: Float>() -> Vec<(&'static str, common::Report)> {
    let perp = data_text::<T>(
        include_str!("data/perp_offset.tsv"),
        include_str!("data/perp_offset_f32.tsv"),
    );
    let gray = data_text::<T>(
        include_str!("data/gray_network.tsv"),
        include_str!("data/gray_network_f32.tsv"),
    );
    let sphere = data_text::<T>(
        include_str!("data/sphere_offset.tsv"),
        include_str!("data/sphere_offset_f32.tsv"),
    );
    let wide = Cols {
        error: 10,
        o: 11,
        scale: 13,
        k: 14,
        x: 15,
    };
    let value = |s: &str| T::from_f64(if s == "-" { 0.0 } else { s.parse().unwrap() });
    let mut out = vec![
        (
            "perpendicular_rectangles_offset",
            replay_data::<T, _>(perp, "perpendicular_rectangles_offset", &wide, |f| {
                let r = |i: usize| Rect {
                    x0: value(f[i]),
                    x1: value(f[i + 1]),
                    y0: value(f[i + 2]),
                    y1: value(f[i + 3]),
                };
                perpendicular_rectangles_offset(r(1), r(5)).map(|v| vec![v])
            }),
        ),
        (
            "gray_enclosure_heat_flows",
            replay_data::<T, _>(
                gray,
                "gray_enclosure_heat_flows",
                &Cols {
                    error: 8,
                    o: 9,
                    scale: 10,
                    k: 11,
                    x: 12,
                },
                |f| {
                    let mut work = vec![T::ZERO; f[6].parse().unwrap()];
                    let mut q = vec![T::ZERO; f[7].parse().unwrap()];
                    gray_enclosure_heat_flows(
                        f[1].parse().unwrap(),
                        &numbers::<T>(f[2]),
                        &numbers::<T>(f[3]),
                        &numbers::<T>(f[4]),
                        &numbers::<T>(f[5]),
                        &mut work,
                        &mut q,
                    )?;
                    Ok(q)
                },
            ),
        ),
        (
            "sphere_to_triangle",
            replay_data::<T, _>(sphere, "sphere_to_triangle", &wide, |f| {
                let a: Vec<T> = f[1..10].iter().map(|s| value(s)).collect();
                sphere_to_triangle([a[0], a[1], a[2]], [a[3], a[4], a[5]], [a[6], a[7], a[8]])
                    .map(|v| vec![v])
            }),
        ),
    ];
    if T::MANTISSA_DIGITS == 53 {
        out.push(("polygon_view_factor", polygon_report()));
    }
    out
}

/// The polygon fixture is f64 only and its tolerance is absolute (column `tol`); `worst` is the
/// largest error in units of `eps`, because every view factor is at most 1.
fn polygon_report() -> common::Report {
    let text = include_str!("fixtures/polygon.tsv");
    let poly = |s: &str| -> Vec<[f64; 3]> {
        let v: Vec<f64> = s.split(' ').map(|x| x.parse().unwrap()).collect();
        v.chunks(3).map(|c| [c[0], c[1], c[2]]).collect()
    };
    let mut report = common::Report::default();
    for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<&str> = line.split('\t').collect();
        assert_eq!(f[0], "polygon_view_factor");
        report.rows += 1;
        let (a, b) = (poly(f[3]), poly(f[4]));
        let mut work = vec![[0.0; 3]; polygon_work_len(a.len(), b.len())];
        let r = polygon_view_factor(&a, &b, &mut work, &PolygonOptions::default()).unwrap();
        let (tol, want): (f64, f64) = (f[2].parse().unwrap(), f[5].parse().unwrap());
        let err = (r.f_ab - want).abs();
        assert!(err <= tol, "polygon {}: {} vs {want}", f[1], r.f_ab);
        report.worst = report.worst.max(err / f64::EPSILON);
    }
    report
}

fn report_text() -> String {
    let mut lines = Vec::new();
    let all = [
        (
            "f64",
            reports::<f64>()
                .into_iter()
                .chain(extra_reports::<f64>())
                .collect::<Vec<_>>(),
        ),
        (
            "f32",
            reports::<f32>()
                .into_iter()
                .chain(extra_reports::<f32>())
                .collect::<Vec<_>>(),
        ),
    ];
    for (kind, reports) in all {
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
