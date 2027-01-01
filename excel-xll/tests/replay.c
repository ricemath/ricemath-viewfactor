/* Fixture replay, edge cases and C header coverage of the XLL harness. */
#include "harness.h"
#include "xll_abi.h"
#include <minwindef.h>
#include "ricemath_viewfactor.h"
#include <limits.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#define PARAM_B double
#define PARAM_BB double, double
#define PARAM_BBB PARAM_BB, double
#define PARAM_BBBB PARAM_BBB, double
#define PARAM_BBBI PARAM_BBBB
#define CALL_BBBI CALL_BBBB
#define PARAM_BBBBB PARAM_BBBB, double
#define PARAM_Q const XLOPER12 *
#define PARAM_QQ PARAM_Q, PARAM_Q
#define PARAM_QQQ PARAM_QQ, PARAM_Q
#define PARAM_QQB PARAM_QQ, double
#define PARAM_BQQQQQQ double, PARAM_QQ, PARAM_QQ, PARAM_QQ
#define CALL_B a[0]
#define CALL_BB a[0], a[1]
#define CALL_BBB CALL_BB, a[2]
#define CALL_BBBB CALL_BBB, a[3]
#define CALL_BBBBB CALL_BBBB, a[4]
#define CALL_Q &v[0]
#define CALL_QQ CALL_Q, &v[1]
#define CALL_QQQ CALL_QQ, &v[2]
#define CALL_QQB CALL_QQ, a[8]
#define CALL_BQQQQQQ a[0], &v[0], &v[1], &v[2], &v[3], &v[4], &v[5]
static const char *const function_names[] = {
    "reciprocity",
    "parallel_rectangles",
    "perpendicular_rectangles",
    "coaxial_disks",
    "disk_to_coaxial_annulus",
    "cylinder_end_to_end",
    "cylinder_end_to_side",
    "cylinder_side_to_end",
    "cylinder_side_to_self",
    "sphere_to_coaxial_disk",
    "sphere_to_rectangle_corner",
    "concentric_spheres",
    "crossed_strings",
    "parallel_strips",
    "strips_common_edge",
    "parallel_strips_offset",
    "parallel_cylinders",
    "concentric_cylinders",
    "plane_to_tube_row",
    "strip_to_cylinder",
    "element_to_parallel_rectangle",
    "element_to_perpendicular_rectangle",
    "element_to_coaxial_disk",
    "element_to_sphere",
    "parallel_rectangles_offset",
    "summation_remainder",
    "coaxial_cylinders_outer_to_inner",
    "coaxial_cylinders_inner_to_outer",
    "coaxial_cylinders_outer_to_self",
    "coaxial_cylinders_outer_to_end",
    "annulus_to_coaxial_disk",
    "annulus_to_coaxial_annulus",
    "element_to_parallel_rectangle_offset",
    "element_to_perpendicular_rectangle_offset",
    "element_to_parallel_disk_offset",
    "element_to_parallel_annulus_offset",
    "perpendicular_rectangles_offset",
    "two_surface_exchange",
    "reradiating_exchange",
    "shielded_plates_exchange",
    "gray_enclosure_heat_flows",
    "sphere_to_parallel_rectangle_offset",
    "sphere_to_coaxial_annulus",
    "sphere_to_triangle",
    "parallel_cylinders_unequal",
};
#define PARAM_ void
#define CALL_
#define UDF(name, id, shape, help) \
    static XLOPER12 *invoke_##name(HMODULE library, const double *a, const XLOPER12 *v) { \
        (void)a; (void)v; \
        typedef XLOPER12 * (__stdcall *Function)(PARAM_##shape); Function function = NULL; \
        FARPROC address = GetProcAddress(library, "xll_" #name); \
        (void)memcpy((void *)&function, (const void *)&address, sizeof(function)); \
        return function == NULL ? NULL : function(CALL_##shape); }
#include "udf_list.h"
#undef UDF
static XLOPER12 *invoke(HMODULE library, const char *name, const double *a, const XLOPER12 *v) {
    static const struct { const char *name; XLOPER12 *(*call)(HMODULE, const double *, const XLOPER12 *); } rows[] = {
#define UDF(name, id, shape, help) {#name, invoke_##name},
#include "udf_list.h"
#undef UDF
    };
    for (size_t i = 0; i < sizeof(rows)/sizeof(rows[0]); ++i) { if (strcmp(name,rows[i].name) == 0) { return rows[i].call(library,a,v); } }
    return NULL;
}
static size_t hex_list(char *source, double *out, size_t capacity) {
    if (strcmp(source, "-") == 0) { return 0; }
    size_t count = 0; char *context = NULL;
    for (const char *item = strtok_s(source, ",", &context); item != NULL; item = strtok_s(NULL, ",", &context)) {
        char *end = NULL; const uint64_t word = strtoull(item, &end, 16);
        if (*end != '\0' || strlen(item) != 16 || count == capacity) { return SIZE_MAX; }
        (void)memcpy(&out[count++], &word, sizeof(word));
    }
    return count;
}
static XLOPER12 range(XLOPER12 *cells, const double *a, size_t count) {
    for (size_t i = 0; i < count; ++i) { cells[i] = (XLOPER12){.val.num = a[i], .xltype = xltypeNum}; }
    return (XLOPER12){.val.array = {cells, 1, (int32_t)count}, .xltype = xltypeMulti};
}
static int enclosure_operands(const double *a, size_t count, XLOPER12 *v, XLOPER12 *cells) {
        if (count == 0 || !(a[0] >= 1 && a[0] <= 32)) { return 0; }
        const size_t n = (size_t)a[0];
        if (count != 1 + n * n + 3 * n) { return 0; }
        v[0] = range(cells, a + 1, n * n);
        for (size_t i = 1; i < 4; ++i) { v[i] = range(cells + n * n + (i - 1) * n, a + 1 + n * n + (i - 1) * n, n); }
    const double zeros[1056] = {0};
    v[4] = range(cells + count, zeros, n * (n + 1));
    v[5] = range(cells + count + n * (n + 1), zeros, n);
    return 1;
}
static int operands(unsigned int number, const double *a, size_t count, XLOPER12 *v, XLOPER12 *cells) {
    if (number == 25) { v[0] = range(cells, a, count); }
    if (number == 24 || number == 36 || number == 43) {
        const size_t width = number == 43 ? 3 : 4;
        if (count < width * (number == 43 ? 3U : 2U)) { return 0; }
        for (size_t i = 0; i < (number == 43 ? 3U : 2U); ++i) { v[i] = range(cells + i * width, a + i * width, width); }
        if (width == 4) { v[0].val.array.rows = 2; v[0].val.array.columns = 2; }
    }
    return number != 40 || enclosure_operands(a,count,v,cells);
}

static int same_result(const XLOPER12 *got, const double *want, size_t count, int32_t status) {
    if (got == NULL) { return 0; }
    if (status != 0) {
        const int32_t kind = rm_viewfactor_error_kind(status);
        return got->xltype == xltypeErr && got->val.err == (kind == 1 || kind == 2 ? xlerrNum : xlerrValue);
    }
    if (got->xltype == xltypeNum) { return count == 1 && bits(got->val.num) == bits(want[0]); }
    if (got->xltype != xltypeMulti || got->val.array.rows != 1 || got->val.array.columns != (int32_t)count) { return 0; }
    for (size_t i = 0; i < count; ++i) {
        const XLOPER12 *cell = &got->val.array.lparray[i];
        if (cell->xltype != xltypeNum || bits(cell->val.num) != bits(want[i])) { return 0; }
    }
    return 1;
}
static unsigned int replay_line(HMODULE library, char **f, unsigned int *skipped, unsigned int *valid) {
    const unsigned long number = strtoul(f[2], NULL, 10);
    // Cone and frustum numbers are registered UDFs; this replay table covers the original 45.
    if (number >= sizeof(function_names) / sizeof(function_names[0])) { ++*skipped; return 0; }
    double a[2048] = {0}; double want[2048] = {0}; XLOPER12 cells[4096]; XLOPER12 v[6] = {0};
    const size_t count = hex_list(f[4], a, 2048); const size_t outputs = hex_list(f[5], want, 2048);
    if (count == SIZE_MAX || outputs == SIZE_MAX || !operands((unsigned int)number, a, count, v, cells)) { return 1; }
    const XLOPER12 *got = invoke(library, function_names[number], a, v);
    if (got == NULL) { ++*skipped; return 0; }
    const int32_t status = (int32_t)strtol(f[6], NULL, 10);
    if (status == 0) { ++valid[number]; }
    return same_result(got, want, outputs, status) ? 0U : 1U;
}
void replay(HMODULE library, const char *path) {
    FILE *input = fopen(path, "r"); check(input != NULL, "missing results file");
    if (input == NULL) { return; }
    char line[131072]; unsigned int rows = 0; unsigned int total = 0; unsigned int skipped = 0;
    unsigned int differences = 0; unsigned int valid[45] = {0}; unsigned int end = UINT_MAX;
    while (fgets(line, sizeof(line), input) != NULL) {
        if (strncmp(line,"END",3) == 0) { end = (unsigned int)strtoul(line+4,NULL,10); continue; }
        char *fields[8] = {0}; char *context = NULL; size_t count = 0;
        for (char *field = strtok_s(line, "\t\r\n", &context); field != NULL && count < 8; field = strtok_s(NULL, "\t\r\n", &context)) { fields[count++] = field; }
        if (count != 8 || strcmp(fields[0], "R") != 0) { ++differences; continue; }
        ++total;
        if (strcmp(fields[1], "f64") != 0) { continue; }
        ++rows;
        if (replay_line(library, fields, &skipped, valid) != 0) {
            if (differences < 10) { (void)fprintf(stderr, "XLL replay difference: %s f%s\n", fields[3], fields[2]); }
            ++differences;
        }
    }
    check(ferror(input) == 0, "results read"); check(fclose(input) == 0, "results close");
    check(end == total, "results END count"); check(differences == 0, "fixture replay differences");
    for (size_t i = 0; i < 45; ++i) {
        if (valid[i] == 0) { (void)fprintf(stderr, "no valid replay: rm_viewfactor_%s\n", function_names[i]); ++failures; }
    }
    (void)printf("XLL replay: %u f64 rows, %u unregistered, %u differences\n", rows, skipped, differences);
}
/* Normalize a deferred number form only when its plain name is checked below. */
static void check_registered_name(char *name) {
    /* The forms of this language come with its own task. */
    char *form = strstr(name, "_ratio");
    if (form == NULL) { form = strstr(name, "_i64"); }
    if (form != NULL && (strcmp(form, "_ratio") == 0 || strcmp(form, "_i64") == 0)) {
        *form = 0;
    }
    size_t i = 0;
    while (i < registered_count && strcmp(name,registered_names[i]) != 0) { ++i; }
    if (i == registered_count) { (void)fprintf(stderr,"missing row: rm_viewfactor_%s\n",name); ++failures; }
}
void coverage(void) {
    FILE *header = fopen("capi/include/ricemath_viewfactor.h","r");
    check(header != NULL,"C header coverage"); if (header == NULL) { return; }
    char line[2048];
    while (fgets(line,sizeof(line),header) != NULL) {
        const char *prefix = "int32_t rm_viewfactor_";
        if (strncmp(line,prefix,strlen(prefix)) != 0) { continue; }
        char *name = line + strlen(prefix); char *end = strchr(name,'(');
        if (end == NULL) { continue; } *end = 0;
        if (strstr(name,"_f32") != NULL || strcmp(name,"error_kind") == 0) { continue; }
        /* Not offered in the XLL: it takes point lists, which a worksheet call does not pass; docs/excel-xll.md says so. */
        if (strcmp(name,"polygon_view_factor") == 0) { continue; }
        check_registered_name(name);
    }
    check(ferror(header) == 0,"header read"); check(fclose(header) == 0,"header close");
}
void edge_cases(HMODULE library) {
    double a[9] = {0.5,0.5,0.5,0}; XLOPER12 v[6] = {0}; XLOPER12 cells[4];
    const double invalid[] = {-1,0.5,4294967296.0};
    for (size_t i = 0; i < 3; ++i) { a[3] = invalid[i]; check(same_result(invoke(library,"shielded_plates_exchange",a,v),a,0,1),"checked shield integer"); }
    XLOPER12 invalid_cell = {.xltype=xltypeNil};
    v[0] = (XLOPER12){.val.array={&invalid_cell,1,1},.xltype=xltypeMulti};
    check(same_result(invoke(library,"summation_remainder",a,v),a,0,5),"nonnumeric slice");
    reject_coercion = 1;
    check(same_result(invoke(library,"summation_remainder",a,v),a,0,5),"failed coercion");
    reject_coercion = 0; v[0] = range(cells,a,4); v[1] = v[0]; v[0].val.array.columns = 3;
    check(same_result(invoke(library,"parallel_rectangles_offset",a,v),a,0,1),"rectangle size");
}
