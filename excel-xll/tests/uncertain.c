/* Checks of the _U exports against tests/data/uncertain_reference.tsv, run from the repository root. */
#include "harness.h"
#include "xll_abi.h"
#include <minwindef.h>
#include <libloaderapi.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <math.h>

typedef XLOPER12 *(__stdcall *Wide)(double, double, double, double, double, double, double, double, double, double);
typedef XLOPER12 *(__stdcall *Ranges)(const XLOPER12 *, const XLOPER12 *, double, const XLOPER12 *, const XLOPER12 *, double);
#define MAX_VALUES 12

static size_t parse_list(const char *text, double *out) {
    size_t count = 0;
    while (*text != '\0' && count < MAX_VALUES) {
        char *end = NULL;
        out[count++] = strtod(text, &end);
        text = (*end == ',') ? end + 1 : end;
    }
    return count;
}
static int close_to(double a, double b) { return fabs(a - b) <= 1e-9 * fmax(fabs(b), 1e-12); }
static void fill(XLOPER12 *cells, const double *values) {
    for (size_t i = 0; i < 4; ++i) { cells[i] = (XLOPER12){.val.num = values[i], .xltype = xltypeNum}; }
}
static void check_row(const XLOPER12 *row, double std_dev, const char *name) {
    int shape = row != NULL && row->xltype == xltypeMulti && row->val.array.columns == 3 && row->val.array.rows == 1;
    check(shape, name);
    if (!shape) { return; }
    const XLOPER12 *cells = row->val.array.lparray;
    check(cells[0].xltype == xltypeNum && cells[1].xltype == xltypeNum && cells[2].xltype == xltypeStr, "row cell types");
    check(close_to(cells[1].val.num, std_dev), "std_dev agrees with the reference");
    check(cells[2].val.str[0] == 0, "empty note");
}
static void run_row(HMODULE library, char *line) {
    char *fields[5] = {0};
    size_t n = 0;
    for (char *cursor = line; n < 5; ++n) {
        fields[n] = cursor;
        cursor = strchr(cursor, '\t');
        if (cursor == NULL) { break; }
        *cursor++ = '\0';
    }
    if (n < 4) { return; }
    double x[MAX_VALUES] = {0}; double u[MAX_VALUES] = {0};
    const size_t count = parse_list(fields[1], x);
    (void)parse_list(fields[2], u);
    const double std_dev = strtod(fields[4], NULL);
    char procedure[96];
    (void)snprintf(procedure, sizeof(procedure), "xll_%s_u", fields[0]);
    FARPROC address = GetProcAddress(library, procedure);
    check(address != NULL, "missing _U export");
    if (address == NULL) { return; }
    if (strcmp(fields[0], "parallel_rectangles_offset") == 0) {
        XLOPER12 cells[4][4];
        for (size_t i = 0; i < 4; ++i) { fill(cells[i], i < 2 ? &x[4 * i] : &u[4 * (i - 2)]); }
        XLOPER12 range[4];
        for (size_t i = 0; i < 4; ++i) {
            range[i] = (XLOPER12){.val.array = {cells[i], 1, 4}, .xltype = xltypeMulti};
        }
        Ranges function = NULL; (void)memcpy((void *)&function, (const void *)&address, sizeof(function));
        check_row(function(&range[0], &range[1], x[8], &range[2], &range[3], u[8]), std_dev, fields[0]);
        return;
    }
    if (strcmp(fields[0], "perpendicular_rectangles_offset") == 0) {
        XLOPER12 cells[4][4];
        for (size_t i = 0; i < 4; ++i) { fill(cells[i], i < 2 ? &x[4 * i] : &u[4 * (i - 2)]); }
        XLOPER12 range[4];
        for (size_t i = 0; i < 4; ++i) {
            range[i] = (XLOPER12){.val.array = {cells[i], 1, 4}, .xltype = xltypeMulti};
        }
        typedef XLOPER12 *(__stdcall *Quad)(const XLOPER12 *, const XLOPER12 *, const XLOPER12 *, const XLOPER12 *);
        Quad function = NULL; (void)memcpy((void *)&function, (const void *)&address, sizeof(function));
        check_row(function(&range[0], &range[1], &range[2], &range[3]), std_dev, fields[0]);
        return;
    }
    const int counted = strcmp(fields[0], "shielded_plates_exchange") == 0;
    double args[10] = {0};
    size_t k = 0;
    for (size_t i = 0; i < count; ++i) { args[k++] = x[i]; }
    if (counted) { args[k++] = 2.0; }
    for (size_t i = 0; i < count; ++i) { args[k++] = u[i]; }
    Wide function = NULL; (void)memcpy((void *)&function, (const void *)&address, sizeof(function));
    check_row(function(args[0], args[1], args[2], args[3], args[4], args[5], args[6], args[7], args[8], args[9]),
              std_dev, fields[0]);
}
void test_uncertain(HMODULE library) {
    FILE *table = fopen("tests/data/uncertain_reference.tsv", "r");
    check(table != NULL, "cannot open the uncertain reference table");
    if (table == NULL) { return; }
    char line[1024];
    unsigned int rows = 0;
    if (fgets(line, sizeof(line), table) == NULL) { (void)fclose(table); check(0, "reference header"); return; }
    while (fgets(line, sizeof(line), table) != NULL) {
        char *end = strpbrk(line, "\r\n");
        if (end != NULL) { *end = '\0'; }
        run_row(library, line);
        ++rows;
    }
    (void)fclose(table);
    check(rows > 50, "reference rows read");
}
