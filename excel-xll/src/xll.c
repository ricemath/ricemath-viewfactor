#include <windows.h>
#include <stddef.h>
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
    __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double r, double h); \
    XLOPER12 *WINAPI xll_##name(double r, double h) { \
        double value = 0.0; \
        const int32_t code = rm_viewfactor_##name(r, h, &value, NULL); \
        return finish(code, value); \
    }
#define UDF(name, id, shape, help) SHAPE_##shape(name)
#include "udf_list.h"
#undef UDF
#undef SHAPE_BB

static void text(XLOPER12 *operand, size_t slot, const char *source) {
    size_t length = 0;
    while (length < 255 && source[length] != '\0') {
        strings[slot][length + 1] = (XCHAR)(unsigned char)source[length]; ++length;
    }
    strings[slot][0] = (XCHAR)length;
    operand->xltype = xltypeStr; operand->val.str = strings[slot];
}
static int register_udf(XLOPER12 *module, const char *procedure, const char *name, const char *help) {
    const char *texts[] = {"", procedure, "QBB$", name, "r,h", "", "ricemath viewfactor", "", "", help,
                           "Radius in the shared length unit; finite and greater than zero.", "Axial height in the shared length unit; finite and greater than zero."};
    XLOPER12 operands[12] = {0}; XLOPER12 *args[12]; XLOPER12 registration = {0};
    for (size_t i = 0; i < 12; ++i) { text(&operands[i], i, texts[i]); args[i] = &operands[i]; }
    operands[0] = *module; operands[5].xltype = xltypeNum; operands[5].val.num = 1.0;
    return callback(xlfRegister, &registration, 12, args) == xlretSuccess && registration.xltype == xltypeNum;
}
__declspec(dllexport) int WINAPI xlAutoOpen(void);
__declspec(dllexport) int WINAPI xlAutoClose(void);
__declspec(dllexport) XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action);
int WINAPI xlAutoOpen(void) {
    FARPROC address = GetProcAddress(GetModuleHandleW(NULL), "MdCallBack12");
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
int WINAPI xlAutoClose(void) { return 1; }
XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action) {
    if (action == NULL || action->xltype != xltypeNum || action->val.num != 1.0) {
        return finish(RM_VIEWFACTOR_UNKNOWN_ERROR, 0.0);
    }
    text(&result, 0, "ricemath viewfactor"); return &result;
}
