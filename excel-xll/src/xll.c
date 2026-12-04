#include <stdint.h>
#include "xll_abi.h"
#include "ricemath_viewfactor.h"
#include <string.h>

static ExcelCallback callback;
static _Thread_local XLOPER12 result;
static _Thread_local XCHAR strings[12][256];
static XLOPER12 *finish(int32_t code, double value) {
    const int32_t kind = rm_viewfactor_error_kind(code);
    result.xltype = code == RM_VIEWFACTOR_OK ? xltypeNum : xltypeErr;
    if (code == RM_VIEWFACTOR_OK) { result.val.num = value; }
    else { result.val.err = kind == RM_VIEWFACTOR_INVALID_INPUT || kind == RM_VIEWFACTOR_NO_VALUE
                           ? xlerrNum : xlerrValue; }
    return &result;
}
#define SHAPE_BB(name) \
    __declspec(dllexport) XLOPER12 *__stdcall xll_##name(double r, double h); \
    XLOPER12 *__stdcall xll_##name(double r, double h) { \
        double value = 0.0; \
        const int32_t code = rm_viewfactor_##name(r, h, &value, NULL); \
        return finish(code, value); \
    }
#define UDF(name, id, shape, help) SHAPE_##shape(name)
#include "udf_list.h"
#undef UDF
#undef SHAPE_BB

static void text(XLOPER12 *operand, uint64_t slot, const char *source) {
    if (slot >= 12) { return; }
    const uint64_t length = strlen(source);
    if (length > 255) { return; }
    for (uint64_t i = 0; i < length; ++i) { strings[slot][i + 1] = (XCHAR)(unsigned char)source[i]; }
    strings[slot][0] = (XCHAR)length;
    operand->xltype = xltypeStr; operand->val.str = strings[slot];
}
static int register_udf(const XLOPER12 *module, const char *procedure, const char *name, const char *help) {
    const char *texts[] = {"", procedure, "QBB$", name, "r,h", "", "ricemath viewfactor", "", "", help,
                           "Radius in the shared length unit; finite and greater than zero.", "Axial height in the shared length unit; finite and greater than zero."};
    XLOPER12 operands[12] = {0}; XLOPER12 *args[12]; XLOPER12 registration = {0};
    for (uint64_t i = 0; i < 12; ++i) { text(&operands[i], i, texts[i]); }
    operands[0] = *module;
    operands[5] = (XLOPER12){.val.num = 1.0, .xltype = xltypeNum};
    for (uint64_t i = 0; i < 12; ++i) { args[i] = &operands[i]; }
    return callback(xlfRegister, &registration, 12, args) == xlretSuccess && registration.xltype == xltypeNum;
}
__declspec(dllexport) int __stdcall xlAutoOpen(void);
__declspec(dllexport) int __stdcall xlAutoClose(void);
__declspec(dllexport) XLOPER12 *__stdcall xlAddInManagerInfo12(const XLOPER12 *action);
int __stdcall xlAutoOpen(void) {
    FARPROC address = GetProcAddress(GetModuleHandleW(NULL), "MdCallBack12"); // NOLINT(misc-include-cleaner): Windows declarations come from xll_abi.h.
    (void)memcpy((void *)&callback, (const void *)&address, sizeof(callback));
    if (callback == NULL) { return 0; }
    XLOPER12 module = {0};
    if (callback(xlGetName, &module, 0, NULL) != xlretSuccess) { return 0; }
    int success = 1;
#define UDF(name, id, shape, help) \
    if (!register_udf(&module, "xll_" #name, "VIEWFACTOR." #id, help)) { success = 0; }
#include "udf_list.h"
#undef UDF
    XLOPER12 *args[] = {&module};
    if (callback(xlFree, NULL, 1, args) != xlretSuccess) { success = 0; }
    return success;
}
int __stdcall xlAutoClose(void) { return 1; }
XLOPER12 *__stdcall xlAddInManagerInfo12(const XLOPER12 *action) {
    if (action == NULL || action->xltype != xltypeNum || action->val.num != 1.0) {
        return finish(RM_VIEWFACTOR_UNKNOWN_ERROR, 0.0);
    }
    text(&result, 0, "ricemath viewfactor"); return &result;
}
