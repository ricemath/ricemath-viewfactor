/* Optional uncertainty types and note decoder. The plain header stays unchanged and needs none of this.
 * Layout guarantee (frozen, equal in every ricemath library, checked by tests/viewfactor_c_types.c):
 *   rm_measured          { double value, std_dev; }                  16 bytes, offsets 0, 8
 *   rm_measured_out      { double value, std_dev; int32_t note; }    24 bytes, offsets 0, 8, 16
 *   rm_measured_f32      { float value, std_dev; }                    8 bytes, offsets 0, 4
 *   rm_measured_out_f32  { float value, std_dev; int32_t note; }     12 bytes, offsets 0, 4, 8
 * Each type has its own guard macro, defined inside the guard, so another header may define the same type.
 * Inspect note on every call: a call with a note still returns status 0.
 *   note 0: nothing to report.
 *   else note = kind + 256 * (input position + 1); kind alone is a seam with no named input.
 *   kind 1 near_limit; kind 2 unavailable (value and std_dev are NaN).
 * rm_viewfactor_note_text(note) gives static text; do not free. */
#ifndef RICEMATH_VIEWFACTOR_UNCERTAIN_H
#define RICEMATH_VIEWFACTOR_UNCERTAIN_H
#include "ricemath_viewfactor.h"
#ifdef __cplusplus
extern "C" {
#endif
#ifndef RM_MEASURED_DEFINED
#define RM_MEASURED_DEFINED
typedef struct { double value, std_dev; } rm_measured;
#endif
#ifndef RM_MEASURED_OUT_DEFINED
#define RM_MEASURED_OUT_DEFINED
typedef struct { double value, std_dev; int32_t note; } rm_measured_out;
#endif
#ifndef RM_MEASURED_F32_DEFINED
#define RM_MEASURED_F32_DEFINED
typedef struct { float value, std_dev; } rm_measured_f32;
#endif
#ifndef RM_MEASURED_OUT_F32_DEFINED
#define RM_MEASURED_OUT_F32_DEFINED
typedef struct { float value, std_dev; int32_t note; } rm_measured_out_f32;
#endif
const char *rm_viewfactor_note_text(int32_t note);
#ifdef __cplusplus
}
#endif
#endif
