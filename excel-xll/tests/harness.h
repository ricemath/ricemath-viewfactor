/* Declarations shared by the translation units of the XLL harness. */
#ifndef RICEMATH_XLL_HARNESS_H
#define RICEMATH_XLL_HARNESS_H
#include <stdint.h>
#include <stddef.h>
#include "xll_abi.h"
#include <minwindef.h>

typedef XLOPER12 * (__stdcall *Udf)(double, double);

/* harness.c */
extern unsigned int failures;
extern int reject_coercion;
extern const char *const registered_names[];
extern const size_t registered_count;
void check(int condition, const char *message);
uint64_t bits(double value);

/* replay.c */
void replay(HMODULE library, const char *path);
void coverage(void);
void edge_cases(HMODULE library);

/* uncertain.c */
void test_uncertain(HMODULE library);

/* docs.c */
void test_docs(HMODULE library);
#endif
