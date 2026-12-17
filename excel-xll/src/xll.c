#include <stdint.h>
#include "xll_abi.h"
#include <minwindef.h>
#include <libloaderapi.h>
#include "ricemath_viewfactor.h"
#include <string.h>
#include <stdlib.h>
#include <stdio.h>
#include <limits.h>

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
typedef struct { double *data; size_t count; } Slice;
static int slice(const XLOPER12 *source, Slice *out) {
    XLOPER12 coerced = {0}; XLOPER12 type = {.val.num = xltypeMulti, .xltype = xltypeNum};
    XLOPER12 input = {0};
    if (source == NULL || callback == NULL) { return 0; }
    input = *source; XLOPER12 *args[] = {&input, &type};
    if (callback(xlCoerce, &coerced, 2, args) != xlretSuccess) { return 0; }
    int ok = 0;
    if ((coerced.xltype & 0xFFFU) == xltypeMulti && coerced.val.array.rows >= 0 && coerced.val.array.columns >= 0) {
        const size_t rows = (size_t)coerced.val.array.rows; const size_t columns = (size_t)coerced.val.array.columns;
        if (columns == 0 || rows <= SIZE_MAX / columns / sizeof(double)) {
            out->count = rows * columns; out->data = calloc(out->count + 1, sizeof(double));
            ok = out->data != NULL && (out->count == 0 || coerced.val.array.lparray != NULL);
            for (size_t i = 0; ok && i < out->count; ++i) {
                const XLOPER12 *cell = &coerced.val.array.lparray[i];
                ok = cell->xltype == xltypeNum;
                if (ok) { out->data[i] = cell->val.num; }
            }
        }
    }
    XLOPER12 *release[] = {&coerced}; (void)callback(xlFree, NULL, 1, release);
    return ok;
}
static int whole(double value, uint32_t maximum) {
    return value >= 0 && value <= (double)maximum && (double)(uint32_t)value == value;
}
#define PARAM_B double a
#define PARAM_BB double a, double b
#define PARAM_BBB PARAM_BB, double c
#define PARAM_BBBB PARAM_BBB, double d
#define PARAM_BBBBB PARAM_BBBB, double e
#define CALL_B a
#define CALL_BB a,b
#define CALL_BBB CALL_BB,c
#define CALL_BBBB CALL_BBB,d
#define CALL_BBBBB CALL_BBBB,e
#define SCALAR(name, shape) \
    __declspec(dllexport) XLOPER12 *__stdcall xll_##name(PARAM_##shape); \
    XLOPER12 *__stdcall xll_##name(PARAM_##shape) { double value = 0; \
        const int32_t code = rm_viewfactor_##name(CALL_##shape, &value, NULL); return finish(code, value); }
#define SHAPE_B(name) SCALAR(name, B)
#define SHAPE_BB(name) SCALAR(name, BB)
#define SHAPE_BBB(name) SCALAR(name, BBB)
#define SHAPE_BBBB(name) SCALAR(name, BBBB)
#define SHAPE_BBBBB(name) SCALAR(name, BBBBB)
#define PARAM_Q const XLOPER12 *a
#define PARAM_QQ PARAM_Q, const XLOPER12 *b
#define PARAM_QQQ PARAM_QQ, const XLOPER12 *c
#define PARAM_QQB PARAM_QQ, double z
#define CONVERT_Q slice(a, &v[0])
#define CONVERT_QQ CONVERT_Q && slice(b, &v[1])
#define CONVERT_QQQ CONVERT_QQ && slice(c, &v[2])
#define CONVERT_QQB CONVERT_QQ
#define RECT(i) (&(rm_viewfactor_rect){v[i].data[0],v[i].data[1],v[i].data[2],v[i].data[3]})
#define EVAL_Q(name) rm_viewfactor_##name(v[0].data,v[0].count,&value,NULL)
#define EVAL_QQ(name) (v[0].count == 4 && v[1].count == 4 ? rm_viewfactor_##name(RECT(0),RECT(1),&value,NULL) : 1)
#define EVAL_QQB(name) (v[0].count == 4 && v[1].count == 4 ? rm_viewfactor_##name(RECT(0),RECT(1),z,&value,NULL) : 1)
#define EVAL_QQQ(name) (v[0].count == 3 && v[1].count == 3 && v[2].count == 3 ? rm_viewfactor_##name(v[0].data,v[1].data,v[2].data,&value,NULL) : 1)
#define RANGES(name, shape) \
    __declspec(dllexport) XLOPER12 *__stdcall xll_##name(PARAM_##shape); \
    XLOPER12 *__stdcall xll_##name(PARAM_##shape) { Slice v[3] = {0}; double value = 0; \
        const int32_t code = (CONVERT_##shape) ? EVAL_##shape(name) : 5; \
        for (size_t i = 0; i < 3; ++i) { free(v[i].data); } return finish(code,value); }
#define SHAPE_Q(name) RANGES(name,Q)
#define SHAPE_QQ(name) RANGES(name,QQ)
#define SHAPE_QQB(name) RANGES(name,QQB)
#define SHAPE_QQQ(name) RANGES(name,QQQ)
#define SHAPE_BBBI(name) \
    __declspec(dllexport) XLOPER12 *__stdcall xll_##name(PARAM_BBBB); \
    XLOPER12 *__stdcall xll_##name(PARAM_BBBB) { double value = 0; \
        if (!whole(d,UINT32_MAX)) { return finish(1,0); } \
        const int32_t code = rm_viewfactor_##name(a,b,c,(uint32_t)d,&value,NULL); return finish(code,value); }
static _Thread_local XLOPER12 heat_cells[16384];
#define SHAPE_BQQQQQQ(name) \
    __declspec(dllexport) XLOPER12 *__stdcall xll_##name(double n, const XLOPER12 *f, const XLOPER12 *area, const XLOPER12 *emissivity, const XLOPER12 *eb, const XLOPER12 *work_input, const XLOPER12 *q_input); \
    XLOPER12 *__stdcall xll_##name(double n, const XLOPER12 *f, const XLOPER12 *area, const XLOPER12 *emissivity, const XLOPER12 *eb, const XLOPER12 *work_input, const XLOPER12 *q_input) { \
        return heat(n,f,area,emissivity,eb,work_input,q_input); }
static XLOPER12 *heat(double number, const XLOPER12 *f, const XLOPER12 *area, const XLOPER12 *emissivity, const XLOPER12 *eb, const XLOPER12 *work_input, const XLOPER12 *q_input) {
    if (!whole(number,INT32_MAX) || number < 1) { return finish(1,0); }
    const size_t n = (size_t)number;
    /* Excel has at most 16384 columns in a one-row result. */
    if (n > 16384) { return finish(1,0); }
    Slice v[6] = {0}; int32_t code = 5;
    if (slice(f,&v[0]) && slice(area,&v[1]) && slice(emissivity,&v[2]) && slice(eb,&v[3]) && slice(work_input,&v[4]) && slice(q_input,&v[5])) {
        code = rm_viewfactor_gray_enclosure_heat_flows(n,v[0].data,v[0].count,v[1].data,v[1].count,v[2].data,v[2].count,v[3].data,v[3].count,v[4].data,v[4].count,v[5].data,v[5].count,NULL);
    }
    (void)finish(code,0);
    if (code == 0) {
        for (size_t i = 0; i < n; ++i) { heat_cells[i] = (XLOPER12){.val.num=v[5].data[i],.xltype=xltypeNum}; }
        result = (XLOPER12){.val.array={heat_cells,1,(int32_t)n},.xltype=xltypeMulti};
    }
    for (size_t i = 0; i < 6; ++i) { free(v[i].data); } return &result;
}
#define UDF(name, id, shape, help) SHAPE_##shape(name)
#include "udf_list.h"
#undef UDF

static void text(XLOPER12 *operand, uint64_t slot, const char *source) {
    if (slot >= 12) { return; }
    const uint64_t length = strlen(source);
    if (length > 255) { return; }
    for (uint64_t i = 0; i < length; ++i) { strings[slot][i + 1] = (XCHAR)(unsigned char)source[i]; }
    strings[slot][0] = (XCHAR)length;
    operand->xltype = xltypeStr; operand->val.str = strings[slot];
}
static int register_udf(const XLOPER12 *module, const char *procedure, const char *name, const char *shape, const char *help) {
    char signature[16]; (void)snprintf(signature,sizeof(signature),"Q%s$",shape);
    for (size_t i = 0; signature[i] != 0; ++i) { if (signature[i] == 'I') { signature[i] = 'B'; } }
    char argument_names[16] = {0}; const size_t count = strlen(shape);
    for (size_t i = 0; i < count; ++i) { argument_names[2*i] = (char)('a' + (int)i); if (i+1 < count) { argument_names[2*i+1] = ','; } }
    const char *texts[] = {"", procedure, signature, name, argument_names, "", "ricemath viewfactor", "", "", help,
                           "Numbers or ranges in C argument order.", "Lengths use a shared unit; angles radians; areas squared units."};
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
    FARPROC address = GetProcAddress(GetModuleHandleW(NULL), "MdCallBack12");
    (void)memcpy((void *)&callback, (const void *)&address, sizeof(callback));
    if (callback == NULL) { return 0; }
    XLOPER12 module = {0};
    if (callback(xlGetName, &module, 0, NULL) != xlretSuccess) { return 0; }
    int success = 1;
#define UDF(name, id, shape, help) \
    success &= register_udf(&module, "xll_" #name, "VIEWFACTOR." #id, #shape, help);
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
