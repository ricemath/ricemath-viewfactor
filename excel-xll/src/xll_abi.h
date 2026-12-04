/* Own declarations of Excel C API facts; 64-bit Windows only. No SDK header. */
#ifndef RICEMATH_XLL_ABI_H
#define RICEMATH_XLL_ABI_H
#include <windows.h> // IWYU pragma: export
#include <stddef.h> // IWYU pragma: export
#include <stdint.h>
#if !defined(_WIN64)
#error This XLL requires 64-bit Windows.
#endif
typedef uint16_t XCHAR;
typedef struct XLOPER12 XLOPER12;
struct XLOPER12 {
    union {
        double num;
        XCHAR *str;
        int32_t err;
        int32_t boolean;
        struct { XLOPER12 *lparray; int32_t rows; int32_t columns; } array;
        unsigned char padding[24];
    } val;
    uint32_t xltype;
};
/* The largest reference variant occupies 24 bytes. A 4-byte tag follows;
 * 8-byte union alignment rounds 28 bytes up to 32 on Windows x64. */
_Static_assert(sizeof(void *) == 8 && sizeof(XCHAR) == 2, "Windows x64 types");
_Static_assert(offsetof(XLOPER12, xltype) == 24, "Excel type tag offset");
_Static_assert(sizeof(XLOPER12) == 32, "Excel operand size");
enum { xltypeNum = 1, xltypeStr = 2, xltypeBool = 4, xltypeErr = 16,
       xltypeMulti = 64, xltypeMissing = 128, xltypeNil = 256,
       xlerrValue = 15, xlerrNum = 36, xlretSuccess = 0,
       xlSpecial = 0x4000, xlFree = xlSpecial, xlCoerce = xlSpecial | 2,
       xlGetName = xlSpecial | 9, xlfRegister = 149 };
typedef int (WINAPI *ExcelCallback)(int, XLOPER12 *, int, XLOPER12 **);
#endif
