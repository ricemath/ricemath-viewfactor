/* Checks of the documented XLL interface and example. */
#include "harness.h"
#include "xll_abi.h"
#include <minwindef.h>
#include <libloaderapi.h>
#include <stdio.h>
#include <string.h>
static const char *const documented_ids[] = {
#define UDF(name, id, shape, help) "| `VIEWFACTOR." #id "` |",
#include "udf_list.h"
#undef UDF
#define UDFU(name, id, shape, kind, help) "| `VIEWFACTOR." #id "` |",
#include "udf_u_list.h"
#undef UDFU
};
static int example_line(HMODULE library, const char *procedure, const char *formula,
                        double first, double second, int numeric, char *line, size_t capacity) {
    FARPROC address = GetProcAddress(library, procedure);
    Udf function = NULL;
    (void)memcpy((void *)&function, (const void *)&address, sizeof(function));
    check(function != NULL, "document example export");
    if (function == NULL) { return 0; }
    const XLOPER12 *value = function(first, second);
    if (numeric != 0) {
        check(value != NULL && value->xltype == xltypeNum, "document example numeric result");
        if (value == NULL || value->xltype != xltypeNum) { return 0; }
        (void)snprintf(line, capacity, "%s = %.12g", formula, value->val.num);
    } else {
        check(value != NULL && value->xltype == xltypeErr && value->val.err == xlerrNum,
              "document example NUM error");
        if (value == NULL || value->xltype != xltypeErr || value->val.err != xlerrNum) { return 0; }
        (void)snprintf(line, capacity, "%s = #NUM!", formula);
    }
    (void)puts(line);
    return 1;
}
static int read_doc_line(FILE *document, char *line, size_t capacity) {
    if (fgets(line, (int)capacity, document) == NULL) { return 0; }
    char *end = strpbrk(line, "\r\n");
    if (end != NULL) { *end = '\0'; }
    return 1;
}
static int compare_doc_line(FILE *document, const char *expected, size_t number) {
    char line[2048];
    if (read_doc_line(document, line, sizeof(line)) == 0) {
        (void)fprintf(stderr, "docs/excel-xll.md example line %lu: expected [%s], found [EOF]\n",
                      (unsigned long)number, expected);
        check(0, "document example differs");
        return 0;
    }
    if (strcmp(line, expected) != 0) {
        (void)fprintf(stderr, "docs/excel-xll.md example line %lu: expected [%s], found [%s]\n",
                      (unsigned long)number, expected, line);
        check(0, "document example differs");
        return 0;
    }
    return 1;
}
static void compare_doc_example(FILE *document, char example[4][256]) {
    if (compare_doc_line(document, "```text", 0) == 0) { return; }
    for (size_t i = 0; i < 4; ++i) {
        if (compare_doc_line(document, example[i], i + 1) == 0) { return; }
    }
    (void)compare_doc_line(document, "```", 5);
}
static void check_doc_contents(FILE *document, char example[4][256]) {
    unsigned int seen[sizeof(documented_ids) / sizeof(documented_ids[0])] = {0};
    char line[2048];
    unsigned int examples = 0;
    while (read_doc_line(document, line, sizeof(line))) {
        for (size_t i = 0; i < sizeof(documented_ids) / sizeof(documented_ids[0]); ++i) {
            if (strncmp(line, documented_ids[i], strlen(documented_ids[i])) == 0) { ++seen[i]; }
        }
        if (strcmp(line, "<!-- expected output of the XLL harness example -->") == 0) {
            ++examples;
            compare_doc_example(document, example);
        }
    }
    check(ferror(document) == 0, "read XLL document");
    check(examples == 1, "document has exactly one marked example");
    for (size_t i = 0; i < sizeof(documented_ids) / sizeof(documented_ids[0]); ++i) {
        if (seen[i] != 1) {
            (void)fprintf(stderr, "docs/excel-xll.md: expected one function row for %s; found %u\n",
                          documented_ids[i], seen[i]);
            check(0, "document function list differs from registrations");
        }
    }
}
void test_docs(HMODULE library) {
    char example[4][256] = {{0}};
    int valid = example_line(library, "xll_cylinder_end_to_end", "VIEWFACTOR.CYLINDER_END_TO_END(2,3)",
                             2.0, 3.0, 1, example[0], sizeof(example[0]));
    valid &= example_line(library, "xll_sphere_to_coaxial_disk", "VIEWFACTOR.SPHERE_TO_COAXIAL_DISK(2,3)",
                          2.0, 3.0, 1, example[1], sizeof(example[1]));
    valid &= example_line(library, "xll_parallel_strips", "VIEWFACTOR.PARALLEL_STRIPS(2,3)",
                          2.0, 3.0, 1, example[2], sizeof(example[2]));
    valid &= example_line(library, "xll_cylinder_end_to_end", "VIEWFACTOR.CYLINDER_END_TO_END(-1,3)",
                          -1.0, 3.0, 0, example[3], sizeof(example[3]));
    if (valid == 0) { return; }
    FILE *document = fopen("docs/excel-xll.md", "r");
    check(document != NULL, "cannot open docs/excel-xll.md");
    if (document == NULL) { return; }
    check_doc_contents(document, example);
    const int close_status = fclose(document);
    check(close_status == 0, "close XLL document");
}
