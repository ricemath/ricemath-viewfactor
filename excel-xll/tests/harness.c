#include <stdint.h>
#include <stddef.h>
/* Host callback and ABI checks for the native Excel add-in. */
#include "xll_abi.h"
#include <minwindef.h>
#include <libloaderapi.h>
#include <errhandlingapi.h>
#include <stringapiset.h>
#include <winnls.h>
#include "ricemath_viewfactor.h"
#include <stdio.h>
#include <wchar.h>
#include <string.h>
#include "harness.h"

typedef int (__stdcall *Lifecycle)(void);
typedef XLOPER12 * (__stdcall *Info)(const XLOPER12 *);
unsigned int failures;
const char *const registered_names[] = {
#define UDF(name, id, shape, help) #name,
#include "udf_list.h"
#undef UDF
};
const size_t registered_count = sizeof(registered_names)/sizeof(registered_names[0]);
static const char *const uncertain_names[] = {
#define UDFU(name, id, shape, kind, help) #name,
#include "udf_u_list.h"
#undef UDFU
};
static unsigned int registrations[sizeof(registered_names)/sizeof(registered_names[0]) + sizeof(uncertain_names)/sizeof(uncertain_names[0])];
static int reject_registration;
int reject_coercion;
void check(int condition, const char *message) {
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
static void check_argument_names(const XLOPER12 *operand, const char *shape) {
    char argument_names[32] = {0};
    const size_t count = strlen(shape);
    for (size_t j = 0; j < count; ++j) {
        argument_names[2 * j] = (char)('a' + (int)j);
        if (j + 1 < count) { argument_names[2 * j + 1] = ','; }
    }
    check(text_is(operand, argument_names), "argument order");
}
__declspec(dllexport) int __stdcall MdCallBack12(int function, XLOPER12 *result, int count, XLOPER12 **args);
int __stdcall MdCallBack12(int function, XLOPER12 *result, int count, XLOPER12 **args) {
    static XCHAR module[] = {4, 't', 'e', 's', 't'};
    if (function == xlGetName && count == 0 && result != NULL) {
        result->xltype = xltypeStr; result->val.str = module; return xlretSuccess;
    }
    if (function == xlFree) { return xlretSuccess; }
    if (function == xlCoerce && count >= 1 && args != NULL && args[0] != NULL && result != NULL) {
        if (reject_coercion) { return 1; }
        *result = *args[0]; return xlretSuccess;
    }
    if (function != xlfRegister || count != 12 || args == NULL || result == NULL) { return 1; }
    static const struct { const char *name; const char *procedure; const char *shape; const char *help; } rows[] = {
#define UDF(name, id, shape, help) {"VIEWFACTOR." #id, "xll_" #name, #shape, help},
#include "udf_list.h"
#undef UDF
#define UDFU(name, id, shape, kind, help) {"VIEWFACTOR." #id, "xll_" #name "_u", #shape, help},
#include "udf_u_list.h"
#undef UDFU
    };
    unsigned int matched = 0;
    for (uint64_t i = 0; i < sizeof(rows) / sizeof(rows[0]); ++i) {
        if (text_is(args[3], rows[i].name)) {
            ++registrations[i]; ++matched;
            check(text_is(args[1], rows[i].procedure), "procedure name");
            char signature[16]; (void)snprintf(signature,sizeof(signature),"Q%s$",rows[i].shape);
            for (uint64_t j = 0; signature[j] != 0; ++j) { if (signature[j] == 'I') { signature[j] = 'B'; } }
            check(text_is(args[2], signature), "thread safe type text");
            check_argument_names(args[4], rows[i].shape);
            check(text_is(args[9], rows[i].help), "function help");
        }
    }
    check(matched == 1, "known registration row");
    check(text_is(args[0], "test"), "module name");
    check(text_is(args[6], "ricemath viewfactor"), "category");
    check(text_is(args[10], "Numbers or ranges in C argument order."), "radius help");
    check(text_is(args[11], "Lengths use a shared unit; angles radians; areas squared units."), "height help");
    result->xltype = reject_registration != 0 ? xltypeErr : xltypeNum;
    result->val.num = 1.0;
    return xlretSuccess;
}
uint64_t bits(double value) {
    uint64_t word = 0; (void)memcpy(&word, &value, sizeof(word)); return word;
}
static void test_udf(HMODULE library, const char *name,
                     int32_t (*core)(double, double, double *, rm_viewfactor_error_detail *)) {
    FARPROC address = GetProcAddress(library, name);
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
    if (argc < 3) { return 1; }
    wchar_t path[1024];
    if (MultiByteToWideChar(CP_UTF8, 0, argv[1], -1, path, 1024) == 0) { return 1; }
    HMODULE library = LoadLibraryW(path);
    if (library == NULL) { (void)fprintf(stderr, "LoadLibrary: %lu\n", GetLastError()); return 1; }
    Lifecycle open = NULL; Lifecycle close = NULL; Info info = NULL;
    FARPROC address = GetProcAddress(library, "xlAutoOpen");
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
    test_udf(library, "xll_cylinder_end_to_end", rm_viewfactor_cylinder_end_to_end);
    edge_cases(library);
    test_uncertain(library);
    /* Given the native version, when the worksheet function runs, then its text agrees. */
    typedef XLOPER12 * (__stdcall *Version)(void);
    Version version = NULL;
    address = GetProcAddress(library, "xll_version");
    (void)memcpy((void *)&version, (const void *)&address, sizeof(version));
    check(version != NULL, "version export");
    if (version != NULL) { check(text_is(version(), rm_viewfactor_version()), "version text"); }
    coverage();
    test_docs(library);
    replay(library, argv[2]);
    if (info != NULL) {
        XLOPER12 action = {.val.num = 1.0, .xltype = xltypeNum};
        check(text_is(info(&action), "ricemath viewfactor"), "manager name");
        check(info(NULL)->xltype == xltypeErr, "manager invalid action");
    }
    reject_registration = 1;
    if (open != NULL) { check(open() == 0, "registration failure propagated"); }
    if (close != NULL) { check(close() == 1, "xlAutoClose"); }
    check(FreeLibrary(library) != 0, "FreeLibrary");
    (void)printf("XLL harness: %u failures\n", failures);
    return failures == 0 ? 0 : 1;
}
