#include <stdint.h>
/* Host callback and ABI checks for the native Excel add-in. */
#include "xll_abi.h"
#include "ricemath_viewfactor.h"
#include <stdio.h>
#include <wchar.h>
#include <string.h>

typedef XLOPER12 * (__stdcall *Udf)(double, double);
typedef int (__stdcall *Lifecycle)(void);
typedef XLOPER12 * (__stdcall *Info)(const XLOPER12 *);
static unsigned int failures;
static unsigned int registrations[4];
static int reject_registration;
static void check(int condition, const char *message) {
    if (condition == 0) { (void)fprintf(stderr, "%s\n", message); ++failures; }
}
static int text_is(const XLOPER12 *value, const char *text) {
    const uint64_t length = strlen(text);
    if (value == NULL || value->xltype != xltypeStr || value->val.str == NULL ||
        length != value->val.str[0]) { return 0; }
    for (uint64_t i = 0; i < length; ++i) {
        if (value->val.str[i + 1] != (XCHAR)(unsigned char)text[i]) { return 0; }
    }
    return 1;
}
__declspec(dllexport) int __stdcall MdCallBack12(int function, XLOPER12 *result, int count, XLOPER12 **args);
int __stdcall MdCallBack12(int function, XLOPER12 *result, int count, XLOPER12 **args) {
    static XCHAR module[] = {4, 't', 'e', 's', 't'};
    if (function == xlGetName && count == 0 && result != NULL) {
        result->xltype = xltypeStr; result->val.str = module; return xlretSuccess;
    }
    if (function == xlFree) { return xlretSuccess; }
    if (function == xlCoerce && count >= 1 && args != NULL && args[0] != NULL && result != NULL) {
        *result = *args[0]; return xlretSuccess;
    }
    if (function != xlfRegister || count != 12 || args == NULL || result == NULL) { return 1; }
    static const struct { const char *name; const char *procedure; const char *help; } rows[] = {
#define UDF(name, id, shape, help) {"VIEWFACTOR." #id, "xll_" #name, help},
#include "udf_list.h"
#undef UDF
    };
    unsigned int matched = 0;
    for (uint64_t i = 0; i < sizeof(rows) / sizeof(rows[0]) && i < 4; ++i) {
        if (text_is(args[3], rows[i].name)) {
            ++registrations[i]; ++matched;
            check(text_is(args[1], rows[i].procedure), "procedure name");
            check(text_is(args[2], "QBB$"), "thread safe type text");
            check(text_is(args[9], rows[i].help), "function help");
        }
    }
    check(matched == 1, "known registration row");
    check(text_is(args[0], "test"), "module name");
    check(text_is(args[4], "r,h"), "argument names");
    check(text_is(args[6], "ricemath viewfactor"), "category");
    check(text_is(args[10], "Radius in the shared length unit; finite and greater than zero."), "radius help");
    check(text_is(args[11], "Axial height in the shared length unit; finite and greater than zero."), "height help");
    result->xltype = reject_registration != 0 ? xltypeErr : xltypeNum;
    result->val.num = 1.0;
    return xlretSuccess;
}
static uint64_t bits(double value) {
    uint64_t word = 0; (void)memcpy(&word, &value, sizeof(word)); return word;
}
static void test_udf(HMODULE library, const char *name, // NOLINT(misc-include-cleaner): Windows declarations come from xll_abi.h.
                     int32_t (*core)(double, double, double *, rm_viewfactor_error_detail *)) {
    FARPROC address = GetProcAddress(library, name); // NOLINT(misc-include-cleaner): Windows declarations come from xll_abi.h.
    Udf function = NULL;
    (void)memcpy((void *)&function, (const void *)&address, sizeof(function));
    check(function != NULL, "missing UDF");
    if (function == NULL) { return; }
    double expected = 0.0;
    check(core(2.0, 3.0, &expected, NULL) == RM_VIEWFACTOR_OK, "C valid input");
    const XLOPER12 *value = function(2.0, 3.0);
    check(value != NULL && value->xltype == xltypeNum &&
          bits(value->val.num) == bits(expected), "result bits");
    value = function(-1.0, 3.0);
    check(value != NULL && value->xltype == xltypeErr && value->val.err == xlerrNum, "invalid radius");
    value = function(2.0, 0.0);
    check(value != NULL && value->xltype == xltypeErr && value->val.err == xlerrNum, "invalid height");
}
int main(int argc, char **argv) {
    if (argc < 2) { return 1; }
    wchar_t path[1024];
    if (MultiByteToWideChar(CP_UTF8, 0, argv[1], -1, path, 1024) == 0) { return 1; } // NOLINT(misc-include-cleaner): Windows declarations come from xll_abi.h.
    HMODULE library = LoadLibraryW(path); // NOLINT(misc-include-cleaner): Windows declarations come from xll_abi.h.
    if (library == NULL) { (void)fprintf(stderr, "LoadLibrary: %lu\n", GetLastError()); return 1; } // NOLINT(misc-include-cleaner): Windows declarations come from xll_abi.h.
    Lifecycle open = NULL; Lifecycle close = NULL; Info info = NULL;
    FARPROC address = GetProcAddress(library, "xlAutoOpen"); // NOLINT(misc-include-cleaner): Windows declarations come from xll_abi.h.
    (void)memcpy((void *)&open, (const void *)&address, sizeof(open));
    address = GetProcAddress(library, "xlAutoClose");
    (void)memcpy((void *)&close, (const void *)&address, sizeof(close));
    address = GetProcAddress(library, "xlAddInManagerInfo12");
    (void)memcpy((void *)&info, (const void *)&address, sizeof(info));
    check(open != NULL && close != NULL && info != NULL, "lifecycle exports");
    if (open != NULL) { check(open() == 1, "xlAutoOpen"); }
    for (uint64_t i = 0; i < sizeof(registrations) / sizeof(registrations[0]); ++i) {
        check(registrations[i] == 1, "each row registered once");
    }
#define UDF(name, id, shape, help) test_udf(library, "xll_" #name, rm_viewfactor_##name);
#include "udf_list.h"
#undef UDF
    if (info != NULL) {
        XLOPER12 action = {.val.num = 1.0, .xltype = xltypeNum};
        check(text_is(info(&action), "ricemath viewfactor"), "manager name");
        check(info(NULL)->xltype == xltypeErr, "manager invalid action");
    }
    reject_registration = 1;
    if (open != NULL) { check(open() == 0, "registration failure propagated"); }
    if (close != NULL) { check(close() == 1, "xlAutoClose"); }
    check(FreeLibrary(library) != 0, "FreeLibrary"); // NOLINT(misc-include-cleaner): Windows declarations come from xll_abi.h.
    (void)printf("XLL harness: %u failures\n", failures);
    return failures == 0 ? 0 : 1;
}
