#include "ricemath_viewfactor.h"
#include <stdio.h>
#include <inttypes.h>

int main(void)
{
    double opposite = 0;
    double side = 0;
    double out = 0;
    float disk = 0;
    double known[5];
    const rm_viewfactor_rect r1 = {0, 2, 0, 3};
    const rm_viewfactor_rect r2 = {1, 4, 2, 6};
    rm_viewfactor_error_detail detail;
    int32_t code;
    if (rm_viewfactor_parallel_rectangles(1, 1, 1, &opposite, NULL) != 0) { return 1; }
    printf("opposite: %.15g\n", opposite);
    if (rm_viewfactor_perpendicular_rectangles(1, 1, 1, &side, NULL) != 0) { return 1; }
    printf("four sides: %.15g\n", 4 * side);
    known[0] = opposite;
    for (size_t i = 1; i < 5; ++i) { known[i] = side; }
    if (rm_viewfactor_summation_remainder(known, 5, &out, NULL) != 0) { return 1; }
    printf("cube remainder: %.15g\n", out);
    if (rm_viewfactor_reciprocity(0.2, 1, 4, &out, NULL) != 0) { return 1; }
    printf("reciprocity: %.15g\n", out);
    if (rm_viewfactor_parallel_rectangles_offset(&r1, &r2, 0.5, &out, NULL) != 0) { return 1; }
    printf("offset rectangles: %.15g\n", out);
    if (rm_viewfactor_coaxial_disks_f32(1, 1, 1, &disk, NULL) != 0) { return 1; }
    printf("disks f32: %.6g\n", (double)disk);
    code = rm_viewfactor_concentric_spheres(2, 1, &out, &detail);
    printf("error: %" PRId32 " kind: %" PRId32 " position: %" PRId32
           " name: %s field: %s reason: %s\n",
           code, rm_viewfactor_error_kind(code), code / 256 - 1,
           rm_viewfactor_error_kind_name(code), detail.field, detail.reason);
    return 0;
}
