/* Optional uncertainty interface of ricemath-paraxial. Handwritten; the plain header is generated. */
#ifndef RICEMATH_PARAXIAL_UNCERTAIN_H
#define RICEMATH_PARAXIAL_UNCERTAIN_H
#include "ricemath_paraxial.h"
#ifdef __cplusplus
extern "C" {
#endif
/* Frozen layout. A measured input is { value, std_dev } in this order; a measured output is
 * { value, std_dev, int32_t note } and note is always the last member. Each precision has its own
 * guard, so another header may define the same types: whichever header comes first defines them.
 * A caller MUST inspect note after every call: 0 means no report; otherwise
 * note = kind + 256 * (zero-based input position + 1) with kind 1 near_limit or 2 unavailable.
 * Decode with rm_paraxial_note_text. Notes are not errors: no status number is added.
 */
#define RM_PARAXIAL_NOTE_NONE 0
#define RM_PARAXIAL_NOTE_NEAR_LIMIT 1
#define RM_PARAXIAL_NOTE_UNAVAILABLE 2
#ifndef RICEMATH_MEASURED_F64_DEFINED
#define RICEMATH_MEASURED_F64_DEFINED
typedef struct rm_measured { double value; double std_dev; } rm_measured;
typedef struct rm_measured_out { double value; double std_dev; int32_t note; } rm_measured_out;
#endif
#ifndef RICEMATH_MEASURED_F32_DEFINED
#define RICEMATH_MEASURED_F32_DEFINED
typedef struct rm_measured_f32 { float value; float std_dev; } rm_measured_f32;
typedef struct rm_measured_out_f32 { float value; float std_dev; int32_t note; } rm_measured_out_f32;
#endif
/* Return static NUL-terminated text for a note; do not free. Unknown kinds give "unknown note". */
const char *rm_paraxial_note_text(int32_t note);
#ifdef __cplusplus
}
#endif
#endif
