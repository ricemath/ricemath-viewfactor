/* C99 check of the frozen measured layouts. */
#include "ricemath_viewfactor_uncertain.h"
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>

#define CHECK(c) do { if (!(c)) { printf("fail: %s\n", #c); return 1; } } while (0)

int main(void)
{
    rm_measured_out a;
    rm_measured_out_f32 b;
    double *dv = &a.value;
    double *ds = &a.std_dev;
    int32_t *an = &a.note;
    float *fv = &b.value;
    float *fs = &b.std_dev;
    int32_t *bn = &b.note;
    CHECK(sizeof(rm_measured) == 16 && offsetof(rm_measured, value) == 0 && offsetof(rm_measured, std_dev) == 8);
    CHECK(sizeof(rm_measured_out) == 24 && offsetof(rm_measured_out, std_dev) == 8 && offsetof(rm_measured_out, note) == 16);
    CHECK(sizeof(rm_measured_f32) == 8 && offsetof(rm_measured_f32, value) == 0 && offsetof(rm_measured_f32, std_dev) == 4);
    CHECK(sizeof(rm_measured_out_f32) == 12 && offsetof(rm_measured_out_f32, std_dev) == 4 && offsetof(rm_measured_out_f32, note) == 8);
    CHECK(dv != NULL && ds != NULL && an != NULL && fv != NULL && fs != NULL && bn != NULL);
    return 0;
}
