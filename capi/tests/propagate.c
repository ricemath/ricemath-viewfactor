/* C99 test of the _propagate exports: reference replay, covariance, exact inputs, notes, errors, threads.
 * Usage: propagate <tests/data/uncertain_reference.tsv> */
#include <math.h>
#include <pthread.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "ricemath_viewfactor_propagate.h"

typedef void (*any_fn)(void);
typedef struct { const char *name; int n; any_fn plain, prop; } entry;
#define E(f, n) { #f, n, (any_fn)rm_viewfactor_##f, (any_fn)rm_viewfactor_##f##_propagate },
#define TABLE \
  E(reciprocity, 3) E(parallel_rectangles, 3) E(perpendicular_rectangles, 3) E(coaxial_disks, 3) \
  E(disk_to_coaxial_annulus, 4) E(cylinder_end_to_end, 2) E(cylinder_end_to_side, 2) \
  E(cylinder_side_to_end, 2) E(cylinder_side_to_self, 2) E(sphere_to_coaxial_disk, 2) \
  E(sphere_to_rectangle_corner, 3) E(concentric_spheres, 2) E(crossed_strings, 3) E(parallel_strips, 2) \
  E(strips_common_edge, 3) E(parallel_strips_offset, 4) E(parallel_cylinders, 2) E(concentric_cylinders, 2) \
  E(plane_to_tube_row, 2) E(strip_to_cylinder, 4) E(element_to_parallel_rectangle, 3) \
  E(element_to_perpendicular_rectangle, 3) E(element_to_coaxial_disk, 2) E(element_to_sphere, 2) \
  E(coaxial_cylinders_outer_to_inner, 3) E(coaxial_cylinders_inner_to_outer, 3) \
  E(coaxial_cylinders_outer_to_self, 3) E(coaxial_cylinders_outer_to_end, 3) E(annulus_to_coaxial_disk, 4) \
  E(annulus_to_coaxial_annulus, 5) E(element_to_parallel_rectangle_offset, 5) \
  E(element_to_perpendicular_rectangle_offset, 5) E(element_to_parallel_disk_offset, 3) \
  E(element_to_parallel_annulus_offset, 4) E(two_surface_exchange, 5) E(reradiating_exchange, 5) \
  E(sphere_to_parallel_rectangle_offset, 5) E(sphere_to_coaxial_annulus, 3) E(parallel_cylinders_unequal, 3) \
  E(cone_lateral_to_base, 1) E(cone_lateral_to_lateral, 1) E(frustum_end_to_lateral, 3) \
  E(frustum_lateral_to_end, 3) E(frustum_lateral_to_lateral, 3)
static const entry entries[] = { TABLE };
#define COUNT ((int)(sizeof entries / sizeof entries[0]))

typedef rm_viewfactor_error_detail detail_t;
typedef int32_t (*prop_fn)(const double *, const double *, const double *, double *, double *, int32_t *, double *, detail_t *);
typedef int32_t (*p1)(double, double *, detail_t *);
typedef int32_t (*p2)(double, double, double *, detail_t *);
typedef int32_t (*p3)(double, double, double, double *, detail_t *);
typedef int32_t (*p4)(double, double, double, double, double *, detail_t *);
typedef int32_t (*p5)(double, double, double, double, double, double *, detail_t *);

static int plain(const entry *e, const double *x, double *out) {
  switch (e->n) {
    case 1: return ((p1)e->plain)(x[0], out, NULL);
    case 2: return ((p2)e->plain)(x[0], x[1], out, NULL);
    case 3: return ((p3)e->plain)(x[0], x[1], x[2], out, NULL);
    case 4: return ((p4)e->plain)(x[0], x[1], x[2], x[3], out, NULL);
    default: return ((p5)e->plain)(x[0], x[1], x[2], x[3], x[4], out, NULL);
  }
}

static int failures;
static pthread_mutex_t lock = PTHREAD_MUTEX_INITIALIZER;
#define CHECK(cond, ...) do { if (!(cond)) { pthread_mutex_lock(&lock); failures++; \
  fprintf(stderr, "FAIL %s:%d: ", __FILE__, __LINE__); fprintf(stderr, __VA_ARGS__); fputc('\n', stderr); \
  pthread_mutex_unlock(&lock); } } while (0)

static int close_to(double a, double b) { return fabs(a - b) <= 1e-9 * fabs(b) + 1e-15; }
static int same_bits(double a, double b) { return memcmp(&a, &b, sizeof a) == 0; }

static int parse_list(char *text, double *v, int max) {
  int n = 0;
  for (char *p = text; *p && n < max;) {
    char *end;
    v[n++] = strtod(p, &end);
    p = *end == ',' ? end + 1 : end;
  }
  return n;
}

static const entry *find(const char *name) {
  for (int i = 0; i < COUNT; i++) if (strcmp(entries[i].name, name) == 0) return &entries[i];
  return NULL;
}

/* One reference row: nominal bits equal the plain call, std_dev and the full gradient agree. */
static void row(const char *name, double *x, double *u, int n, const double *g_ref, double s_ref) {
  const entry *e = find(name);
  double v = 0, s = 0, g[9], expected = 0;
  int32_t note = -1;
  int code;
  if (e) {
    CHECK(e->n == n, "%s: %d inputs, table has %d", name, n, e->n);
    code = ((prop_fn)e->prop)(x, u, NULL, &v, &s, &note, g, NULL);
    CHECK(plain(e, x, &expected) == 0 && same_bits(v, expected), "%s: nominal bits differ", name);
  } else if (strcmp(name, "parallel_rectangles_offset") == 0) {
    rm_viewfactor_rect r1 = { x[0], x[1], x[2], x[3] }, r2 = { x[4], x[5], x[6], x[7] };
    code = rm_viewfactor_parallel_rectangles_offset_propagate(x, u, NULL, &v, &s, &note, g, NULL);
    CHECK(rm_viewfactor_parallel_rectangles_offset(&r1, &r2, x[8], &expected, NULL) == 0 && same_bits(v, expected),
          "%s: nominal bits differ", name);
  } else if (strcmp(name, "shielded_plates_exchange") == 0) {
    code = rm_viewfactor_shielded_plates_exchange_propagate(x, u, NULL, 2, &v, &s, &note, g, NULL);
    CHECK(rm_viewfactor_shielded_plates_exchange(x[0], x[1], x[2], 2, &expected, NULL) == 0 && same_bits(v, expected),
          "%s: nominal bits differ", name);
  } else {
    CHECK(0, "no export for %s", name);
    return;
  }
  CHECK(code == 0, "%s: code %d", name, code);
  CHECK(close_to(s, s_ref), "%s: std_dev %.17g, reference %.17g", name, s, s_ref);
  for (int i = 0; i < n; i++) CHECK(close_to(g[i], g_ref[i]), "%s: gradient[%d] %.17g, reference %.17g", name, i, g[i], g_ref[i]);
}

static void replay(const char *path) {
  FILE *f = fopen(path, "r");
  char line[8192];
  if (!f) { CHECK(0, "cannot open %s", path); return; }
  if (!fgets(line, sizeof line, f)) { CHECK(0, "empty file"); fclose(f); return; }
  while (fgets(line, sizeof line, f)) {
    char *field[5];
    char *p = line;
    int k = 0;
    for (; k < 5; k++) {
      field[k] = p;
      p = strchr(p, k < 4 ? '\t' : '\n');
      if (!p) break;
      *p++ = 0;
    }
    if (k < 4) continue;
    double x[9], u[9], g[9], s = strtod(field[4], NULL);
    int n = parse_list(field[1], x, 9);
    CHECK(parse_list(field[2], u, 9) == n && parse_list(field[3], g, 9) == n, "%s: list lengths", field[0]);
    row(field[0], x, u, n, g, s);
  }
  fclose(f);
}

static void linked(void) {
  const double x[2] = { 1.0, 2.5 }, u[2] = { 0.01, 0.025 };
  const double ident[4] = { 1, 0, 0, 1 }, same[4] = { 1, 1, 1, 1 }, half[4] = { 1, -0.5, -0.5, 1 };
  double v, s, g[2], s2, v2, g2[2];
  int32_t note;
  CHECK(rm_viewfactor_cylinder_end_to_end_propagate(x, u, NULL, &v, &s, &note, g, NULL) == 0, "base call");
  CHECK(note == 0, "note %d", (int)note);
  CHECK(rm_viewfactor_cylinder_end_to_end_propagate(x, u, ident, &v2, &s2, &note, g2, NULL) == 0, "identity call");
  CHECK(same_bits(s, s2) && same_bits(g[0], g2[0]), "NULL corr is the identity");
  CHECK(rm_viewfactor_cylinder_end_to_end_propagate(x, u, same, &v2, &s2, &note, g2, NULL) == 0, "full correlation");
  CHECK(close_to(s2, fabs(g[0] * u[0] + g[1] * u[1])), "full correlation std_dev %.17g", s2);
  CHECK(rm_viewfactor_cylinder_end_to_end_propagate(x, u, half, &v2, &s2, &note, NULL, NULL) == 0, "NULL out_grad");
  {
    double var = g[0] * g[0] * u[0] * u[0] + g[1] * g[1] * u[1] * u[1] - g[0] * g[1] * u[0] * u[1];
    CHECK(close_to(s2, sqrt(var)), "covariance std_dev %.17g", s2);
  }
  { /* partly exact: the exact input still has its derivative and adds no variance */
    const double ue[2] = { 0.01, 0.0 };
    CHECK(rm_viewfactor_cylinder_end_to_end_propagate(x, ue, NULL, &v2, &s2, &note, g2, NULL) == 0, "partly exact");
    CHECK(close_to(s2, fabs(g[0]) * 0.01) && same_bits(g2[1], g[1]), "partly exact std_dev %.17g", s2);
  }
  { /* entirely exact: zero std_dev */
    const double uz[2] = { 0.0, 0.0 };
    CHECK(rm_viewfactor_cylinder_end_to_end_propagate(x, uz, NULL, &v2, &s2, &note, g2, NULL) == 0 && s2 == 0.0,
          "entirely exact");
  }
  { /* f32 form */
    const float xf[2] = { 1.0f, 2.5f }, uf[2] = { 0.01f, 0.025f };
    float vf, sf, gf[2];
    CHECK(rm_viewfactor_cylinder_end_to_end_propagate_f32(xf, uf, NULL, &vf, &sf, &note, gf, NULL) == 0, "f32 call");
    CHECK(fabs((double)sf - s) < 1e-5, "f32 std_dev %.9g", (double)sf);
  }
}

static void near_limit(void) { /* half_angle 1.5 with u 0.05: 1.5 + 0.1 passes pi/2 */
  const double x = 1.5, u = 0.05;
  double v, s, g;
  int32_t note = -1;
  CHECK(rm_viewfactor_cone_lateral_to_base_propagate(&x, &u, NULL, &v, &s, &note, &g, NULL) == 0, "near limit status");
  CHECK(note == 1 + 256 * 1, "near_limit note %d", (int)note);
  CHECK(strcmp(rm_viewfactor_note_text(note), "near_limit: input 0") == 0, "note text");
}

static void errors(void) {
  const double x[2] = { 1.0, 2.5 }, u[2] = { 0.01, 0.025 };
  const double bad_u[3][2] = { { -0.01, 0.025 }, { 0.01, INFINITY }, { 0.01, NAN } };
  const double bad_x[2] = { -1.0, 2.5 };
  const double marker = -7.0;
  double v = marker, s = marker, g[2] = { marker, marker };
  int32_t note = 99;
  detail_t d;
  int code;
#define UNTOUCHED() (same_bits(v, marker) && same_bits(s, marker) && note == 99 && same_bits(g[0], marker) && same_bits(g[1], marker))
  memset(&d, 0xAB, sizeof d);
  code = rm_viewfactor_cylinder_end_to_end_propagate(NULL, u, NULL, &v, &s, &note, g, &d);
  CHECK(code == 3 + 256 && d.code == 3 + 256 && UNTOUCHED(), "NULL value: %d", code);
  code = rm_viewfactor_cylinder_end_to_end_propagate(x, NULL, NULL, &v, &s, &note, g, &d);
  CHECK(code == 3 + 256 * 2 && UNTOUCHED(), "NULL std_dev: %d", code);
  code = rm_viewfactor_cylinder_end_to_end_propagate(x, u, NULL, NULL, &s, &note, g, &d);
  CHECK(code == 3 + 256 * 4 && UNTOUCHED(), "NULL out_value: %d", code);
  code = rm_viewfactor_cylinder_end_to_end_propagate(x, u, NULL, &v, NULL, &note, g, &d);
  CHECK(code == 3 + 256 * 5 && UNTOUCHED(), "NULL out_std_dev: %d", code);
  code = rm_viewfactor_cylinder_end_to_end_propagate(x, u, NULL, &v, &s, NULL, g, &d);
  CHECK(code == 3 + 256 * 6 && UNTOUCHED(), "NULL out_note: %d", code);
  for (int i = 0; i < 3; i++) {
    memset(&d, 0, sizeof d);
    code = rm_viewfactor_cylinder_end_to_end_propagate(x, bad_u[i], NULL, &v, &s, &note, g, &d);
    CHECK(code == 1 + 256 * 2 && strcmp(d.field, "std_dev") == 0 && UNTOUCHED(), "bad std_dev %d: code %d field %s", i, code, d.field);
    CHECK(d.index == (i == 0 ? 0u : 1u), "bad std_dev index %d", (int)d.index);
  }
  {
    double expected = marker, pv = marker;
    int plain_code = rm_viewfactor_cylinder_end_to_end(bad_x[0], bad_x[1], &pv, &d);
    int plain_field_ok = strcmp(d.field, "r") == 0;
    code = rm_viewfactor_cylinder_end_to_end_propagate(bad_x, u, NULL, &v, &s, &note, g, &d);
    CHECK(code == plain_code && plain_field_ok && strcmp(d.field, "r") == 0 && UNTOUCHED(), "nominal error: %d vs %d", code, plain_code);
    (void)expected;
  }
  {
    const double nonsym[4] = { 1, 0.5, 0.2, 1 };
    code = rm_viewfactor_cylinder_end_to_end_propagate(x, u, nonsym, &v, &s, &note, g, &d);
    CHECK(code == 1 + 256 * 3 && strcmp(d.field, "corr") == 0 && UNTOUCHED(), "bad corr: %d", code);
  }
}

static void *worker(void *arg) {
  const char *path = arg;
  replay(path);
  linked();
  near_limit();
  errors();
  return NULL;
}

int main(int argc, char **argv) {
  pthread_t t[4];
  if (argc < 2) { fprintf(stderr, "usage: propagate <reference.tsv>\n"); return 2; }
  replay(argv[1]);
  linked();
  near_limit();
  errors();
  CHECK(failures == 0, "single-thread run failed");
  for (int i = 0; i < 4; i++) pthread_create(&t[i], NULL, worker, argv[1]);
  for (int i = 0; i < 4; i++) pthread_join(t[i], NULL);
  if (failures) { fprintf(stderr, "%d failures\n", failures); return 1; }
  puts("propagate: ok");
  return 0;
}
