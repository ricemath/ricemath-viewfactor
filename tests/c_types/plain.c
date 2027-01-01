/* The plain header alone: no uncertainty declarations are needed. */
#include "ricemath_viewfactor.h"

int main(void)
{
    const rm_ratio one = {1, 1};
    const rm_ratio four = {4, 1};
    double result = 0.0;
    float single = 0.0f;
    if (rm_viewfactor_reciprocity_ratio(one, one, four, &result, NULL) != 0
        || result != 0.25) { return 1; }
    if (rm_viewfactor_reciprocity_i64(1, 1, 4, &result, NULL) != 0
        || result != 0.25) { return 2; }
    if (rm_viewfactor_reciprocity_f32(1.0f, 1.0f, 4.0f, &single, NULL) != 0
        || single != 0.25f) { return 3; }
    return rm_viewfactor_error_kind(0);
}
