/* C and C++ share the guarded types; ORDER_FIRST picks the include order. */
#ifdef ORDER_FIRST
#include "other_header.h"
#include "ricemath_viewfactor_uncertain.h"
#else
#include "ricemath_viewfactor_uncertain.h"
#include "other_header.h"
#endif

int main(void)
{
    rm_measured_out v = {1.0, 0.5, 0};
    rm_measured_out_f32 w = {1.0F, 0.5F, 0};
    return (v.note == 0 && w.note == 0) ? 0 : 1;
}
