/* C99 test of the _u and _f32_u exports: equality with the propagation form, notes, errors, threads. */
#include <math.h>
#include <pthread.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "ricemath_viewfactor_measured.h"
#include "ricemath_viewfactor_propagate.h"

static int failures;
static pthread_mutex_t lock = PTHREAD_MUTEX_INITIALIZER;
#define CHECK(c, what) check((c) != 0, __LINE__, what)
static void check(int ok, int line, const char *what) {
  if (!ok) {
    pthread_mutex_lock(&lock);
    failures++;
    fprintf(stderr, "line %d: %s\n", line, what);
    pthread_mutex_unlock(&lock);
  }
}
static int same(double a, double b) {
  uint64_t x = 0;
  uint64_t y = 0;
  memcpy(&x, &a, sizeof x);
  memcpy(&y, &b, sizeof y);
  return x == y;
}
static int samef(float a, float b) {
  uint32_t x = 0;
  uint32_t y = 0;
  memcpy(&x, &a, sizeof x);
  memcpy(&y, &b, sizeof y);
  return x == y;
}

static void equals_propagation(void) {
  const double x[3] = {1.0, 2.0, 1.5};
  const double u[3] = {0.01, 0.02, 0.03};
  const float xf[3] = {1.0f, 2.0f, 1.5f};
  const float uf[3] = {0.01f, 0.02f, 0.03f};
  double v = 0;
  double pv = 0;
  double ps = 0;
  float vf = 0;
  float pvf = 0;
  float psf = 0;
  int32_t pn = 0;
  rm_measured_out o;
  rm_measured_out_f32 of;
  rm_measured a = {1.0, 0.01};
  rm_measured b = {2.0, 0.02};
  rm_measured c = {1.5, 0.03};
  rm_measured_f32 af = {1.0f, 0.01f};
  rm_measured_f32 bf = {2.0f, 0.02f};
  rm_measured_f32 cf = {1.5f, 0.03f};
  CHECK(rm_viewfactor_coaxial_disks_u(a, b, c, &o, NULL) == 0, "f64 status");
  CHECK(rm_viewfactor_coaxial_disks_propagate(x, u, NULL, &pv, &ps, &pn, NULL, NULL) == 0, "prop status");
  CHECK(rm_viewfactor_coaxial_disks(1.0, 2.0, 1.5, &v, NULL) == 0, "plain status");
  CHECK(same(o.value, pv) && same(o.std_dev, ps) && o.note == pn && same(o.value, v), "f64 equals");
  CHECK(rm_viewfactor_coaxial_disks_f32_u(af, bf, cf, &of, NULL) == 0, "f32 status");
  CHECK(rm_viewfactor_coaxial_disks_propagate_f32(xf, uf, NULL, &pvf, &psf, &pn, NULL, NULL) == 0, "prop32");
  CHECK(rm_viewfactor_coaxial_disks_f32(1.0f, 2.0f, 1.5f, &vf, NULL) == 0, "plain32");
  CHECK(samef(of.value, pvf) && samef(of.std_dev, psf) && samef(of.value, vf), "f32 equals");
  a.std_dev = b.std_dev = c.std_dev = 0.0;
  CHECK(rm_viewfactor_coaxial_disks_u(a, b, c, &o, NULL) == 0 && o.std_dev == 0.0 && same(o.value, v), "exact");
}

static void aggregates(void) {
  rm_viewfactor_rect r = {0.0, 1.0, 0.0, 1.0};
  rm_viewfactor_rect_measured m = {{0.0, 0.01}, {1.0, 0.01}, {0.0, 0.01}, {1.0, 0.01}};
  rm_viewfactor_rect_measured_f32 mf = {{0.0f, 0.01f}, {1.0f, 0.01f}, {0.0f, 0.01f}, {1.0f, 0.01f}};
  rm_measured z = {1.0, 0.01};
  rm_measured_f32 zf = {1.0f, 0.01f};
  rm_measured_out o;
  rm_measured_out_f32 of;
  double v = 0;
  CHECK(rm_viewfactor_parallel_rectangles_offset(&r, &r, 1.0, &v, NULL) == 0, "plain rect");
  CHECK(rm_viewfactor_parallel_rectangles_offset_u(&m, &m, z, &o, NULL) == 0, "rect status");
  CHECK(same(o.value, v) && o.std_dev > 0.0, "rect value bits and std_dev");
  CHECK(rm_viewfactor_parallel_rectangles_offset_f32_u(&mf, &mf, zf, &of, NULL) == 0, "rect f32");
  CHECK(fabs((double)of.value - v) < 1e-5, "rect f32 value");
  {
    rm_measured e = {0.8, 0.01};
    rm_measured e2 = {0.7, 0.01};
    rm_measured es = {0.5, 0.01};
    double pv;
    CHECK(rm_viewfactor_shielded_plates_exchange_u(e, e2, es, 2, &o, NULL) == 0, "shielded");
    CHECK(rm_viewfactor_shielded_plates_exchange(0.8, 0.7, 0.5, 2, &pv, NULL) == 0 && same(o.value, pv),
          "shielded value");
  }
}

static void notes(void) {
  rm_measured x = {1.5, 0.05};
  rm_measured_out o = {0.0, 0.0, 99};
  CHECK(rm_viewfactor_cone_lateral_to_base_u(x, &o, NULL) == 0, "status 0");
  CHECK(o.note == 1 + 256 * 1, "near_limit note names input 0");
  CHECK(strcmp(rm_viewfactor_note_text(o.note), "near_limit: input 0") == 0, "note text");
}

static int untouched(const rm_measured_out *o) {
  return same(o->value, -7.0) && same(o->std_dev, -7.0) && o->note == 99;
}

static void errors(void) {
  rm_measured_out o = {-7.0, -7.0, 99};
  rm_measured_out_f32 of = {-7.0f, -7.0f, 99};
  rm_measured r = {1.0, 0.1};
  rm_measured h = {2.0, -1.0};
  rm_measured bad = {-1.0, 0.1};
  rm_measured_f32 rf = {1.0f, 0.1f};
  rm_measured_f32 hf = {2.0f, -1.0f};
  rm_viewfactor_error_detail d;
  int32_t code = rm_viewfactor_cylinder_end_to_end_u(r, h, &o, &d);
  CHECK(code == RM_VIEWFACTOR_INVALID_INPUT + 256 * 2 && d.code == code && untouched(&o), "bad std_dev at arg 1");
  CHECK(d.set & RM_VIEWFACTOR_DETAIL_INDEX, "index set");
  code = rm_viewfactor_cylinder_end_to_end_f32_u(rf, hf, &of, &d);
  CHECK(code == RM_VIEWFACTOR_INVALID_INPUT + 256 * 2 && of.note == 99 && of.value == -7.0f, "f32 bad std_dev");
  code = rm_viewfactor_cylinder_end_to_end_u(bad, r, &o, &d);
  CHECK(code == RM_VIEWFACTOR_INVALID_INPUT + 256 * 1 && untouched(&o), "nominal out of range");
  code = rm_viewfactor_cylinder_end_to_end_u(r, r, NULL, &d);
  CHECK(code == RM_VIEWFACTOR_NULL_POINTER + 256 * 3, "NULL out");
  code = rm_viewfactor_parallel_rectangles_offset_u(NULL, NULL, r, &o, &d);
  CHECK(code == RM_VIEWFACTOR_NULL_POINTER + 256 && untouched(&o), "NULL rect");
}

static void *worker(void *arg) {
  int i;
  const double w = *(const double *)arg;
  for (i = 0; i < 2000; i++) {
    rm_measured a = {w, 0.01};
    rm_measured b = {2.0, 0.02};
    rm_measured c = {1.5, 0.03};
    rm_measured_out o;
    double v = 0;
    CHECK(rm_viewfactor_coaxial_disks_u(a, b, c, &o, NULL) == 0, "thread status");
    CHECK(rm_viewfactor_coaxial_disks(w, 2.0, 1.5, &v, NULL) == 0 && same(o.value, v), "thread isolated");
  }
  return NULL;
}

static void threads(void) {
  pthread_t t[4];
  double w[4] = {0.5, 1.0, 1.5, 2.5};
  int i;
  for (i = 0; i < 4; i++) {
    pthread_create(&t[i], NULL, worker, &w[i]);
  }
  for (i = 0; i < 4; i++) {
    pthread_join(t[i], NULL);
  }
}

int main(void) {
  equals_propagation();
  aggregates();
  notes();
  errors();
  threads();
  if (failures) {
    fprintf(stderr, "%d failure(s)\n", failures);
    return 1;
  }
  puts("measured ok");
  return 0;
}
