/* C99 test of the _propagate exports: reference replay, covariance, exact inputs, notes, errors, threads.
 * Usage: propagate <tests/data/uncertain_reference.tsv> */
#include <math.h>
#include <pthread.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "ricemath_viewfactor_propagate.h"

typedef void (*any_fn)(void);
typedef struct {
  const char *name;
  int n;
  any_fn plain;
  any_fn prop;
} entry;
#define E(f, n) {#f, n, (any_fn)rm_viewfactor_##f, (any_fn)rm_viewfactor_##f##_propagate},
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
static const entry entries[] = {TABLE};
#define COUNT ((int)(sizeof entries / sizeof entries[0]))
#define MAXN 9

typedef rm_viewfactor_error_detail detail_t;
typedef int32_t (*prop_fn)(const double *, const double *, const double *, double *, double *, int32_t *,
                           double *, detail_t *);
typedef int32_t (*p1)(double, double *, detail_t *);
typedef int32_t (*p2)(double, double, double *, detail_t *);
typedef int32_t (*p3)(double, double, double, double *, detail_t *);
typedef int32_t (*p4)(double, double, double, double, double *, detail_t *);
typedef int32_t (*p5)(double, double, double, double, double, double *, detail_t *);

static int failures;
static pthread_mutex_t lock = PTHREAD_MUTEX_INITIALIZER;

static void check(int ok, int line, const char *what) {
  if (ok) {
    return;
  }
  pthread_mutex_lock(&lock);
  failures++;
  fprintf(stderr, "FAIL propagate.c:%d: %s\n", line, what);
  pthread_mutex_unlock(&lock);
}
#define CHECK(cond, what) check((cond) != 0, __LINE__, what)

static int close_to(double a, double b) { return fabs(a - b) <= 1e-9 * fabs(b) + 1e-15; }

static int same_bits(double a, double b) {
  uint64_t x = 0;
  uint64_t y = 0;
  memcpy(&x, &a, sizeof x);
  memcpy(&y, &b, sizeof y);
  return x == y;
}

static int plain_call(const entry *e, const double *x, double *out) {
  switch (e->n) {
    case 1:
      return ((p1)e->plain)(x[0], out, NULL);
    case 2:
      return ((p2)e->plain)(x[0], x[1], out, NULL);
    case 3:
      return ((p3)e->plain)(x[0], x[1], x[2], out, NULL);
    case 4:
      return ((p4)e->plain)(x[0], x[1], x[2], x[3], out, NULL);
    default:
      return ((p5)e->plain)(x[0], x[1], x[2], x[3], x[4], out, NULL);
  }
}

static int parse_list(char *text, double *v, int max) {
  int n = 0;
  char *p = text;
  while (*p != 0 && n < max) {
    char *end = p;
    v[n] = strtod(p, &end);
    n++;
    p = (*end == ',') ? end + 1 : end;
  }
  return n;
}

static const entry *find(const char *name) {
  for (int i = 0; i < COUNT; i++) {
    if (strcmp(entries[i].name, name) == 0) {
      return &entries[i];
    }
  }
  return NULL;
}

typedef struct {
  double value;
  double std_dev;
  double grad[MAXN];
  double plain;
  int32_t note;
  int plain_code;
  int code;
  int known;
} outcome;

static outcome run_name(const char *name, const double *x, const double *u) {
  outcome o;
  const entry *e = find(name);
  memset(&o, 0, sizeof o);
  o.known = 1;
  if (e != NULL) {
    o.code = ((prop_fn)e->prop)(x, u, NULL, &o.value, &o.std_dev, &o.note, o.grad, NULL);
    o.plain_code = plain_call(e, x, &o.plain);
  } else if (strcmp(name, "parallel_rectangles_offset") == 0) {
    rm_viewfactor_rect r1 = {x[0], x[1], x[2], x[3]};
    rm_viewfactor_rect r2 = {x[4], x[5], x[6], x[7]};
    o.code = rm_viewfactor_parallel_rectangles_offset_propagate(x, u, NULL, &o.value, &o.std_dev, &o.note,
                                                                o.grad, NULL);
    o.plain_code = rm_viewfactor_parallel_rectangles_offset(&r1, &r2, x[8], &o.plain, NULL);
  } else if (strcmp(name, "perpendicular_rectangles_offset") == 0) {
    rm_viewfactor_rect r1 = {x[0], x[1], x[2], x[3]};
    rm_viewfactor_rect r2 = {x[4], x[5], x[6], x[7]};
    o.code = rm_viewfactor_perpendicular_rectangles_offset_propagate(x, u, NULL, &o.value, &o.std_dev,
                                                                     &o.note, o.grad, NULL);
    o.plain_code = rm_viewfactor_perpendicular_rectangles_offset(&r1, &r2, &o.plain, NULL);
  } else if (strcmp(name, "shielded_plates_exchange") == 0) {
    o.code = rm_viewfactor_shielded_plates_exchange_propagate(x, u, NULL, 2, &o.value, &o.std_dev, &o.note,
                                                              o.grad, NULL);
    o.plain_code = rm_viewfactor_shielded_plates_exchange(x[0], x[1], x[2], 2, &o.plain, NULL);
  } else {
    o.known = 0;
  }
  return o;
}

static void row(const char *name, const double *x, const double *u, int n, const double *g_ref,
                double s_ref) {
  outcome o = run_name(name, x, u);
  const entry *e = find(name);
  CHECK(o.known, "function has an export");
  CHECK(e == NULL || e->n == n, "input count equals the table");
  CHECK(o.code == 0 && o.plain_code == 0, "status 0");
  CHECK(same_bits(o.value, o.plain), "nominal bits equal the plain call");
  CHECK(close_to(o.std_dev, s_ref), "std_dev equals the reference");
  for (int i = 0; i < n; i++) {
    CHECK(close_to(o.grad[i], g_ref[i]), "gradient equals the reference");
  }
}

static int split_row(char *line, char **field) {
  char *p = line;
  for (int k = 0; k < 5; k++) {
    field[k] = p;
    p = strchr(p, (k < 4) ? '\t' : '\n');
    if (p == NULL) {
      return k;
    }
    *p = 0;
    p++;
  }
  return 5;
}

static void replay(const char *path) {
  FILE *f = fopen(path, "r");
  char line[8192];
  if (f == NULL) {
    CHECK(0, "reference file opens");
    return;
  }
  if (fgets(line, sizeof line, f) == NULL) {
    CHECK(0, "reference file is not empty");
    (void)fclose(f);
    return;
  }
  while (fgets(line, sizeof line, f) != NULL) {
    char *field[5];
    double x[MAXN] = {0};
    double u[MAXN] = {0};
    double g[MAXN] = {0};
    if (split_row(line, field) < 4) {
      continue;
    }
    int n = parse_list(field[1], x, MAXN);
    CHECK(parse_list(field[2], u, MAXN) == n && parse_list(field[3], g, MAXN) == n, "list lengths agree");
    row(field[0], x, u, n, g, strtod(field[4], NULL));
  }
  (void)fclose(f);
}

static const double CX[2] = {1.0, 2.5};
static const double CU[2] = {0.01, 0.025};

static void linked_corr(void) {
  const double ident[4] = {1, 0, 0, 1};
  const double same[4] = {1, 1, 1, 1};
  const double half[4] = {1, -0.5, -0.5, 1};
  double v = 0;
  double s = 0;
  double g[2];
  double v2 = 0;
  double s2 = 0;
  double g2[2];
  int32_t note = -1;
  CHECK(rm_viewfactor_cylinder_end_to_end_propagate(CX, CU, NULL, &v, &s, &note, g, NULL) == 0, "base call");
  CHECK(note == 0, "no note");
  CHECK(rm_viewfactor_cylinder_end_to_end_propagate(CX, CU, ident, &v2, &s2, &note, g2, NULL) == 0, "identity");
  CHECK(same_bits(s, s2) && same_bits(g[0], g2[0]), "NULL corr is the identity");
  CHECK(rm_viewfactor_cylinder_end_to_end_propagate(CX, CU, same, &v2, &s2, &note, g2, NULL) == 0, "full corr");
  CHECK(close_to(s2, fabs(g[0] * CU[0] + g[1] * CU[1])), "full correlation std_dev");
  CHECK(rm_viewfactor_cylinder_end_to_end_propagate(CX, CU, half, &v2, &s2, &note, NULL, NULL) == 0,
        "NULL out_grad");
  double var = g[0] * g[0] * CU[0] * CU[0] + g[1] * g[1] * CU[1] * CU[1] - g[0] * g[1] * CU[0] * CU[1];
  CHECK(close_to(s2, sqrt(var)), "covariance std_dev");
}

static void linked_exact(void) {
  const double ue[2] = {0.01, 0.0};
  const double uz[2] = {0.0, 0.0};
  double v = 0;
  double s = 0;
  double g[2];
  double s2 = 0;
  double g2[2];
  int32_t note = -1;
  CHECK(rm_viewfactor_cylinder_end_to_end_propagate(CX, CU, NULL, &v, &s, &note, g, NULL) == 0, "base call");
  CHECK(rm_viewfactor_cylinder_end_to_end_propagate(CX, ue, NULL, &v, &s2, &note, g2, NULL) == 0, "partly exact");
  CHECK(close_to(s2, fabs(g[0]) * 0.01) && same_bits(g2[1], g[1]), "exact input adds no variance");
  CHECK(rm_viewfactor_cylinder_end_to_end_propagate(CX, uz, NULL, &v, &s2, &note, g2, NULL) == 0 && s2 == 0.0,
        "entirely exact");
}

static void linked_f32(void) {
  const float xf[2] = {1.0F, 2.5F};
  const float uf[2] = {0.01F, 0.025F};
  float vf = 0;
  float sf = 0;
  float gf[2];
  double v = 0;
  double s = 0;
  double g[2];
  int32_t note = -1;
  CHECK(rm_viewfactor_cylinder_end_to_end_propagate_f32(xf, uf, NULL, &vf, &sf, &note, gf, NULL) == 0, "f32");
  CHECK(rm_viewfactor_cylinder_end_to_end_propagate(CX, CU, NULL, &v, &s, &note, g, NULL) == 0, "f64");
  CHECK(fabs((double)sf - s) < 1e-5, "f32 std_dev agrees");
}

static void near_limit(void) {
  const double x = 1.5; /* 1.5 + 2 * 0.05 passes pi/2 */
  const double u = 0.05;
  double v = 0;
  double s = 0;
  double g = 0;
  int32_t note = -1;
  CHECK(rm_viewfactor_cone_lateral_to_base_propagate(&x, &u, NULL, &v, &s, &note, &g, NULL) == 0, "status 0");
  CHECK(note == 1 + 256 * 1, "near_limit note names input 0");
  CHECK(strcmp(rm_viewfactor_note_text(note), "near_limit: input 0") == 0, "note text");
}

typedef struct {
  double v;
  double s;
  double g[2];
  int32_t note;
} sentinel;

static const double MARK = -7.0;

static sentinel fresh(void) {
  sentinel t = {MARK, MARK, {MARK, MARK}, 99};
  return t;
}

static int untouched(const sentinel *t) {
  return same_bits(t->v, MARK) && same_bits(t->s, MARK) && same_bits(t->g[0], MARK) &&
         same_bits(t->g[1], MARK) && t->note == 99;
}

static void errors_null(void) {
  sentinel t = fresh();
  detail_t d;
  memset(&d, 0xAB, sizeof d);
  int code = rm_viewfactor_cylinder_end_to_end_propagate(NULL, CU, NULL, &t.v, &t.s, &t.note, t.g, &d);
  CHECK(code == 3 + 256 && d.code == code && untouched(&t), "NULL value");
  code = rm_viewfactor_cylinder_end_to_end_propagate(CX, NULL, NULL, &t.v, &t.s, &t.note, t.g, &d);
  CHECK(code == 3 + 256 * 2 && untouched(&t), "NULL std_dev");
  code = rm_viewfactor_cylinder_end_to_end_propagate(CX, CU, NULL, NULL, &t.s, &t.note, t.g, &d);
  CHECK(code == 3 + 256 * 4 && untouched(&t), "NULL out_value");
  code = rm_viewfactor_cylinder_end_to_end_propagate(CX, CU, NULL, &t.v, NULL, &t.note, t.g, &d);
  CHECK(code == 3 + 256 * 5 && untouched(&t), "NULL out_std_dev");
  code = rm_viewfactor_cylinder_end_to_end_propagate(CX, CU, NULL, &t.v, &t.s, NULL, t.g, &d);
  CHECK(code == 3 + 256 * 6 && untouched(&t), "NULL out_note");
}

static void errors_std_dev(void) {
  const double bad[3][2] = {{-0.01, 0.025}, {0.01, INFINITY}, {0.01, NAN}};
  sentinel t = fresh();
  detail_t d;
  for (int i = 0; i < 3; i++) {
    memset(&d, 0, sizeof d);
    int code = rm_viewfactor_cylinder_end_to_end_propagate(CX, bad[i], NULL, &t.v, &t.s, &t.note, t.g, &d);
    CHECK(code == 1 + 256 * 2 && strcmp(d.field, "std_dev") == 0 && untouched(&t), "bad std_dev");
    CHECK(d.index == ((i == 0) ? 0U : 1U), "detail names the input index");
  }
}

static void errors_value_and_corr(void) {
  const double bad_x[2] = {-1.0, 2.5};
  const double nonsym[4] = {1, 0.5, 0.2, 1};
  sentinel t = fresh();
  detail_t d;
  detail_t pd;
  double pv = MARK;
  int plain_code = rm_viewfactor_cylinder_end_to_end(bad_x[0], bad_x[1], &pv, &pd);
  int code = rm_viewfactor_cylinder_end_to_end_propagate(bad_x, CU, NULL, &t.v, &t.s, &t.note, t.g, &d);
  CHECK(code == plain_code && d.code == pd.code && strcmp(d.field, pd.field) == 0, "plain error is kept");
  CHECK(untouched(&t), "outputs untouched after nominal error");
  code = rm_viewfactor_cylinder_end_to_end_propagate(CX, CU, nonsym, &t.v, &t.s, &t.note, t.g, &d);
  CHECK(code == 1 + 256 * 3 && strcmp(d.field, "corr") == 0 && untouched(&t), "bad correlation");
}

static void *worker(void *arg) {
  replay((const char *)arg);
  linked_corr();
  linked_exact();
  linked_f32();
  near_limit();
  errors_null();
  errors_std_dev();
  errors_value_and_corr();
  return NULL;
}

int main(int argc, char **argv) {
  pthread_t t[4];
  if (argc < 2) {
    fprintf(stderr, "usage: propagate <reference.tsv>\n");
    return 2;
  }
  (void)worker(argv[1]);
  CHECK(failures == 0, "single-thread run");
  for (int i = 0; i < 4; i++) {
    pthread_create(&t[i], NULL, worker, argv[1]);
  }
  for (int i = 0; i < 4; i++) {
    pthread_join(t[i], NULL);
  }
  if (failures != 0) {
    fprintf(stderr, "%d failures\n", failures);
    return 1;
  }
  puts("propagate: ok");
  return 0;
}
