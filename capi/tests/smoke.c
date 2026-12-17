#include "ricemath_viewfactor.h"
#include <math.h>
#include <stdio.h>
#include <string.h>
#include <stddef.h>
#include <stdint.h>
static int checks = 0, failed = 0;
static void check(const char *name, int condition)
{
    ++checks;
    if (!condition) { printf("FAIL: %s\n", name); failed = 1; }
}
static int in_range(double value) { return value >= 0 && value <= 1; }
#define CHECK check
#define RUN(name, ...) ( \
    CHECK(#name " code", F(name)(__VA_ARGS__, &out, NULL) == 0), \
    CHECK(#name " range", in_range((double)out)))
#define BOTH(T, S, RECT, EPS, HALF, TENTH, ANGLE) do { \
    T out = -7; T parallel = 0; T perpendicular = 0; \
    const T known[] = {HALF, (HALF) / 2}; \
    const RECT rect = {0, 1, 0, 1}; \
    CHECK(#T " size", sizeof(RECT) == 4 * sizeof(T)); \
    CHECK(#T " x0", offsetof(RECT, x0) == 0); \
    CHECK(#T " x1", offsetof(RECT, x1) == sizeof(T)); \
    CHECK(#T " y0", offsetof(RECT, y0) == 2 * sizeof(T)); \
    CHECK(#T " y1", offsetof(RECT, y1) == 3 * sizeof(T)); \
    CHECK(#T " field size", sizeof(rect.y1) == sizeof(T)); \
    CHECK(#T " sum code", S(summation_remainder)(known, 2, &out, NULL) == 0); \
    CHECK(#T " sum", out == (HALF) / 2); \
    CHECK(#T " empty code", S(summation_remainder)(known, 0, &out, NULL) == 0); \
    CHECK(#T " empty", out == 1); \
    CHECK(#T " reciprocal code", S(reciprocity)(HALF, 1, 1, &out, NULL) == 0); \
    CHECK(#T " reciprocal", out == (HALF)); \
    CHECK(#T " spheres code", S(concentric_spheres)(1, 2, &out, NULL) == 0); \
    CHECK(#T " outer to inner sphere", out == (HALF) / 2); \
    CHECK(#T " inner to outer code", S(reciprocity)(out, 4, 1, &out, NULL) == 0); \
    CHECK(#T " inner to outer sphere", out == 1); \
    CHECK(#T " parallel", S(parallel_rectangles)(1, 1, 1, &parallel, NULL) == 0); \
    CHECK(#T " perpendicular", S(perpendicular_rectangles)(1, 1, 1, &perpendicular, NULL) == 0); \
    CHECK(#T " cube", fabs((double)parallel + 4 * (double)perpendicular - 1) < (EPS)); \
    RUN(parallel_rectangles_offset, &rect, &rect, 1); \
    CHECK(#T " offset agrees", fabs((double)out - (double)parallel) < (EPS)); \
    RUN(coaxial_disks, 1, 1, 1); \
    RUN(disk_to_coaxial_annulus, 1, 0, 1, 1); \
    RUN(cylinder_end_to_end, 1, 1); RUN(cylinder_end_to_side, 1, 1); \
    RUN(cylinder_side_to_end, 1, 1); RUN(cylinder_side_to_self, 1, 1); \
    RUN(sphere_to_coaxial_disk, 1, 1); RUN(sphere_to_rectangle_corner, 1, 1, 1); \
    RUN(crossed_strings, 2, 1, 1); \
    RUN(parallel_strips, 1, 1); \
    RUN(strips_common_edge, 1, 1, ANGLE); \
    RUN(parallel_strips_offset, 1, 1, 0, 1); \
    RUN(parallel_cylinders, 1, 2); RUN(concentric_cylinders, 1, 2); \
    RUN(plane_to_tube_row, 1, 1); \
    RUN(strip_to_cylinder, 1, 0, 1, 2); \
    RUN(element_to_parallel_rectangle, 1, 1, 1); RUN(element_to_perpendicular_rectangle, 1, 1, 1); \
    RUN(element_to_coaxial_disk, 1, 1); RUN(element_to_sphere, 1, 2); \
    RUN(coaxial_cylinders_outer_to_inner, 1, 2, 3); RUN(coaxial_cylinders_inner_to_outer, 1, 2, 3); RUN(coaxial_cylinders_outer_to_self, 1, 2, 3); RUN(coaxial_cylinders_outer_to_end, 1, 2, 3); \
    RUN(annulus_to_coaxial_disk, 1, 2, 1, 1); RUN(annulus_to_coaxial_annulus, 1, 2, 1, 2, 1); RUN(element_to_parallel_rectangle_offset, 0, 1, 0, 1, 1); RUN(element_to_perpendicular_rectangle_offset, 1, 0, 1, 0, 1); \
    RUN(element_to_parallel_disk_offset, 1, 1, 0); RUN(element_to_parallel_annulus_offset, 1, 2, 1, 0); RUN(perpendicular_rectangles_offset, &rect, &rect); \
    RUN(two_surface_exchange, HALF, HALF, 1, 1, 1); \
    RUN(reradiating_exchange, HALF, HALF, 1, 1, HALF); \
    RUN(shielded_plates_exchange, HALF, HALF, HALF, 2); \
    RUN(sphere_to_parallel_rectangle_offset, 0, 1, 0, 1, 1); \
    RUN(sphere_to_coaxial_annulus, 1, 2, 1); \
    RUN(parallel_cylinders_unequal, 1, 2, 4); \
    RUN(cone_lateral_to_base, HALF); \
    RUN(cone_lateral_to_lateral, HALF); \
    RUN(frustum_end_to_lateral, 1, 2, 1); \
    RUN(frustum_lateral_to_end, 1, 2, 1); \
    RUN(frustum_lateral_to_lateral, 1, 2, 1); \
    const T p0[] = {0, 0, 1}; const T p1[] = {1, 0, 1}; const T p2[] = {0, 1, 1}; \
    RUN(sphere_to_triangle, p0, p1, p2); \
    const T matrix[] = {1}; const T area[] = {1}; const T power[] = {10}; T work[2]; T q[1]; \
    CHECK(#T " enclosure", S(gray_enclosure_heat_flows)(1, matrix, 1, area, 1, area, 1, power, 1, work, 2, q, 1, NULL) == 0); \
    CHECK(#T " enclosure flow", q[0] == 0); \
    out = -7; \
    CHECK(#T " invalid", S(parallel_rectangles)(-1, 1, 1, &out, NULL) == 257); \
    CHECK(#T " marker", out == -7); \
    CHECK(#T " no value", S(reciprocity)(TENTH, 1000000, 1, &out, NULL) == 2); \
    CHECK(#T " no value marker", out == -7); \
    CHECK(#T " null out", S(parallel_rectangles)(1, 1, 1, NULL, NULL) == 1027); \
    CHECK(#T " null known", S(summation_remainder)(NULL, 0, &out, NULL) == 259); \
} while (0)
#define D(name) rm_viewfactor_ ## name
#define F(name) D(name)
static void error_details(void)
{
    rm_viewfactor_error_detail detail;
    const unsigned char *bytes = (const unsigned char *)&detail;
    double out = -7;
    CHECK("detail size", sizeof(detail) == 208);
    CHECK("detail code offset", offsetof(rm_viewfactor_error_detail, code) == 0);
    CHECK("detail set offset", offsetof(rm_viewfactor_error_detail, set) == 4);
    CHECK("detail expected offset", offsetof(rm_viewfactor_error_detail, expected) == 8);
    CHECK("detail found offset", offsetof(rm_viewfactor_error_detail, found) == 16);
    CHECK("detail index offset", offsetof(rm_viewfactor_error_detail, index) == 24);
    CHECK("detail expected value offset", offsetof(rm_viewfactor_error_detail, expected_value) == 32);
    CHECK("detail found value offset", offsetof(rm_viewfactor_error_detail, found_value) == 40);
    CHECK("detail field offset", offsetof(rm_viewfactor_error_detail, field) == 48);
    CHECK("detail reason offset", offsetof(rm_viewfactor_error_detail, reason) == 80);
    CHECK("detail invalid code", rm_viewfactor_parallel_rectangles(-1, 1, 1, &out, &detail) == 257);
    CHECK("detail invalid stored code", detail.code == 257);
    CHECK("detail invalid field", strcmp(detail.field, "a") == 0);
    CHECK("detail invalid reason", detail.reason[0] != '\0');
    CHECK("detail invalid set", detail.set == 0);
    CHECK("detail no value code", rm_viewfactor_reciprocity(0.1, 1000000, 1, &out, &detail) == 2);
    CHECK("detail no value field", detail.field[0] == '\0');
    CHECK("detail success", rm_viewfactor_parallel_rectangles(1, 1, 1, &out, &detail) == 0);
    for (size_t i = 0; i < sizeof(detail); ++i) {
        CHECK("detail cleared", bytes[i] == 0);
    }
}
int main(void)
{
    static const char *const names[] = {
        "ok", "invalid_input", "no_value", "null_pointer", "panic", "unknown_error"
    };
    error_details();
    CHECK("double size", sizeof(double) == 8);
    CHECK("float size", sizeof(float) == 4);
    BOTH(double, D, rm_viewfactor_rect, 1e-14, 0.5, 0.1, 1.5707963267948966);
#undef F
#define F(name) rm_viewfactor_ ## name ## _f32
#define S32(name) F(name)
    BOTH(float, S32, rm_viewfactor_rect_f32, 1e-6, 0.5f, 0.1f, 1.5707963267948966f);
    for (int32_t i = 0; i < 6; ++i) {
        CHECK("kind name", strcmp(rm_viewfactor_error_kind_name(i), names[i]) == 0);
    }
    CHECK("encoded kind", rm_viewfactor_error_kind(257) == 1);
    CHECK("encoded name", strcmp(rm_viewfactor_error_kind_name(257), "invalid_input") == 0);
    CHECK("unknown name", strcmp(rm_viewfactor_error_kind_name(99), "unknown") == 0);
    CHECK("version", strlen(rm_viewfactor_version()) > 0);
    printf("%d checks\n", checks);
    return failed;
}
