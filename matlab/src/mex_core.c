/* Stateless element dispatch over the C ABI. Copyright (c) 2026 Kevin J. Rice */
#include <mex.h>
#include <math.h>
#include <stdio.h>
#include <string.h>
#include "ricemath_viewfactor.h"
#include "ricemath_viewfactor_propagate.h"
typedef struct {
    const char *name;
    int32_t (*call)(const double *, void *, rm_viewfactor_error_detail *, int);
    int32_t (*vector_call)(size_t, const void *const *, const size_t *, void *, void *,
        rm_viewfactor_error_detail *, int);
    int count;
    int vector;
    int32_t (*propagate)(const double *, const double *, double *, int32_t *, double *,
        rm_viewfactor_error_detail *);
    const char *labels;
} Binding;
static void check_count(double value) {
    if (!isfinite(value) || value < 0 || value > UINT32_MAX || floor(value) != value) {
        mexErrMsgIdAndTxt("ricemath:viewfactor:invalid_input", "shields: expected uint32 count");
    }
}
#include "ricemath_viewfactor_mex_table.h"
static void check_arrays(int nrhs, const mxArray *prhs[]) {
    for (int k = 1; k < nrhs; ++k) {
        if ((!mxIsDouble(prhs[k]) && !mxIsSingle(prhs[k])) || mxIsComplex(prhs[k]) ||
            mxIsSparse(prhs[k]) ||
            mxGetNumberOfDimensions(prhs[k]) != mxGetNumberOfDimensions(prhs[1]) ||
            memcmp(mxGetDimensions(prhs[k]), mxGetDimensions(prhs[1]),
                (size_t)mxGetNumberOfDimensions(prhs[1]) * sizeof(mwSize)) != 0) {
            mexErrMsgIdAndTxt("ricemath:viewfactor:invalid_input", "Expected matching real dense arrays");
        }
    }
}
static mxArray *failure(int32_t status, const rm_viewfactor_error_detail *detail) {
    const char *fields[] = {"status", "kind_name", "code", "set", "field", "reason"};
    mxArray *out = mxCreateStructMatrix(1, 1, 6, fields);
    mxSetField(out, 0, "status", mxCreateDoubleScalar((double)status));
    mxSetField(out, 0, "kind_name", mxCreateString(rm_viewfactor_error_kind_name(status)));
    mxSetField(out, 0, "code", mxCreateDoubleScalar((double)detail->code));
    mxSetField(out, 0, "set", mxCreateDoubleScalar((double)detail->set));
    mxSetField(out, 0, "field", mxCreateString(detail->field));
    mxSetField(out, 0, "reason", mxCreateString(detail->reason));
    const char *names[] = {"expected", "found", "index", "expected_value", "found_value"};
    const uint64_t integers[] = {detail->expected, detail->found, detail->index};
    const double values[] = {detail->expected_value, detail->found_value};
    for (unsigned int k = 0; k < 5; ++k) {
        if ((detail->set & (1U << k)) != 0) {
            mxArray *value = mxCreateNumericMatrix(1, 1,
                k < 3 ? mxUINT64_CLASS : mxDOUBLE_CLASS, mxREAL);
            if (k < 3) { *(uint64_t *)mxGetData(value) = integers[k]; }
            else { *(double *)mxGetData(value) = values[k - 3]; }
            (void)mxAddField(out, names[k]);
            mxSetField(out, 0, names[k], value);
        }
    }
    return out;
}
static mxArray *evaluate(const Binding *binding, int nrhs, const mxArray *prhs[], mxArray **err) {
    check_arrays(nrhs, prhs);
    int single = 0;
    for (int k = 1; k < nrhs; ++k) { single = single || mxIsSingle(prhs[k]); }
    mxArray *out = mxCreateNumericArray(mxGetNumberOfDimensions(prhs[1]),
        mxGetDimensions(prhs[1]), single ? mxSINGLE_CLASS : mxDOUBLE_CLASS, mxREAL);
    for (size_t i = 0; i < mxGetNumberOfElements(prhs[1]); ++i) {
        double x[9] = {0};
        for (int k = 1; k < nrhs; ++k) {
            x[k - 1] = mxIsSingle(prhs[k]) ? (double)((const float *)mxGetData(prhs[k]))[i] :
                ((const double *)mxGetData(prhs[k]))[i];
        }
        rm_viewfactor_error_detail detail = {0};
        void *slot = single ? (void *)&((float *)mxGetData(out))[i] :
            (void *)&((double *)mxGetData(out))[i];
        const int32_t status = binding->call(x, slot, &detail, single);
        if (status != 0) {
            mxDestroyArray(out);
            *err = failure(status, &detail);
            return mxCreateDoubleMatrix(0, 0, mxREAL);
        }
    }
    return out;
}
static int check_vectors(int first, int nrhs, const mxArray *prhs[], size_t *lengths) {
    int single = 0;
    for (int k = first; k < nrhs; ++k) {
        const mxArray *v = prhs[k];
        const size_t length = mxGetNumberOfElements(v);
        if ((!mxIsDouble(v) && !mxIsSingle(v)) || mxIsComplex(v) || mxIsSparse(v) ||
            mxGetNumberOfDimensions(v) != 2 ||
            (mxGetM(v) != 1 && mxGetN(v) != 1 && length != 0)) {
            mexErrMsgIdAndTxt("ricemath:viewfactor:invalid_input", "Expected real dense vectors");
        }
        lengths[k - first] = length;
        single = single || mxIsSingle(v);
    }
    for (int k = first; k < nrhs; ++k) {
        if ((mxIsSingle(prhs[k]) != 0) != single) {
            mexErrMsgIdAndTxt("ricemath:viewfactor:invalid_input", "Vector precisions must match");
        }
    }
    return single;
}
static mxArray *evaluate_vectors(const Binding *binding, int nrhs, const mxArray *prhs[],
    mxArray **err) {
    const int first = binding->vector == 2 ? 2 : 1;
    size_t lengths[4] = {0};
    const void *inputs[4] = {NULL};
    const int single = check_vectors(first, nrhs, prhs, lengths);
    size_t n = 1;
    if (binding->vector == 2) {
        n = lengths[1];
        if (!mxIsDouble(prhs[1]) || mxIsComplex(prhs[1]) || mxIsSparse(prhs[1]) ||
            mxGetNumberOfElements(prhs[1]) != 1 || n == 0 ||
            mxGetScalar(prhs[1]) != (double)n || n == SIZE_MAX || n > SIZE_MAX / (n + 1) ||
            n * (n + 1) > (size_t)PTRDIFF_MAX / sizeof(double) ||
            lengths[0] != n * n || lengths[2] != n || lengths[3] != n) {
            mexErrMsgIdAndTxt("ricemath:viewfactor:invalid_input", "Invalid enclosure lengths or n");
        }
    } else if (binding->vector == 3 &&
        (lengths[0] != 3 || lengths[1] != 3 || lengths[2] != 3)) {
        mexErrMsgIdAndTxt("ricemath:viewfactor:invalid_input", "Points need three coordinates");
    }
    const double empty_double = 0;
    const float empty_single = 0;
    const void *empty = single ? (const void *)&empty_single : (const void *)&empty_double;
    for (int k = first; k < nrhs; ++k) {
        inputs[k - first] = lengths[k - first] != 0 ? mxGetData(prhs[k]) : empty;
    }
    const mxClassID precision = single ? mxSINGLE_CLASS : mxDOUBLE_CLASS;
    mxArray *out = mxCreateNumericMatrix((mwSize)n, 1, precision, mxREAL);
    mxArray *work = mxCreateNumericMatrix((mwSize)(binding->vector == 2 ? n * (n + 1) : 1),
        1, precision, mxREAL);
    rm_viewfactor_error_detail detail = {0};
    const int32_t status = binding->vector_call(n, inputs, lengths,
        mxGetData(work), mxGetData(out), &detail, single);
    mxDestroyArray(work);
    if (status != 0) {
        mxDestroyArray(out);
        *err = failure(status, &detail);
        return mxCreateDoubleMatrix(0, 0, mxREAL);
    }
    return out;
}
static uint32_t polygon_count(const mxArray *v) {
    if (!mxIsDouble(v) || mxIsComplex(v) || mxIsSparse(v) || mxGetNumberOfElements(v) != 1) {
        mexErrMsgIdAndTxt("ricemath:viewfactor:invalid_input", "polygon: expected a real double scalar count");
    }
    const double value = mxGetScalar(v);
    if (!isfinite(value) || value < 0 || value > UINT32_MAX || floor(value) != value) {
        mexErrMsgIdAndTxt("ricemath:viewfactor:invalid_input", "polygon: expected a uint32 count");
    }
    return (uint32_t)value;
}
static mxArray *evaluate_polygon(int nrhs, const mxArray *prhs[], mxArray **err) {
    // Points are real double 3-by-N matrices; the C layer reads them as N triples of doubles.
    for (int k = 1; k <= 2; ++k) {
        if (!mxIsDouble(prhs[k]) || mxIsComplex(prhs[k]) || mxIsSparse(prhs[k]) ||
            mxGetNumberOfDimensions(prhs[k]) != 2 || mxGetM(prhs[k]) != 3 ||
            mxGetN(prhs[k]) == 0) {
            mexErrMsgIdAndTxt("ricemath:viewfactor:invalid_input", "polygon: points must be a real double 3-by-N matrix");
        }
    }
    for (int k = 3; k <= 4; ++k) {
        if (!mxIsDouble(prhs[k]) || mxIsComplex(prhs[k]) || mxIsSparse(prhs[k]) ||
            mxGetNumberOfElements(prhs[k]) != 1) {
            mexErrMsgIdAndTxt("ricemath:viewfactor:invalid_input", "polygon: tolerances must be real double scalars");
        }
    }
    const uint32_t max_depth = polygon_count(prhs[5]);
    const uint32_t max_leaves = polygon_count(prhs[6]);
    const size_t na = mxGetN(prhs[1]);
    const size_t nb = mxGetN(prhs[2]);
    if (nb > SIZE_MAX - na - 2) {
        mexErrMsgIdAndTxt("ricemath:viewfactor:invalid_input", "polygon: point counts are too large");
    }
    const size_t work_len = na + nb + 2;
    mxArray *out = mxCreateDoubleMatrix(5, 1, mxREAL);
    mxArray *work = mxCreateDoubleMatrix(3, (mwSize)work_len, mxREAL);
    rm_viewfactor_error_detail detail = {0};
    const int32_t status = rm_viewfactor_polygon_view_factor(mxGetPr(prhs[1]), na,
        mxGetPr(prhs[2]), nb, mxGetPr(work), work_len, mxGetScalar(prhs[3]),
        mxGetScalar(prhs[4]), max_depth, max_leaves, mxGetPr(out), &detail);
    mxDestroyArray(work);
    (void)nrhs;
    if (status != 0) {
        mxDestroyArray(out);
        *err = failure(status, &detail);
        return mxCreateDoubleMatrix(0, 0, mxREAL);
    }
    return out;
}
static mxArray *label_cells(const char *labels) {
    size_t n = labels[0] == '\0' ? 0 : 1;
    for (const char *c = labels; *c != '\0'; ++c) { n += (*c == ',') ? 1U : 0U; }
    mxArray *cells = mxCreateCellMatrix(1, (mwSize)n);
    const char *start = labels;
    for (mwIndex i = 0; i < (mwIndex)n; ++i) {
        const char *end = strchr(start, ',');
        const size_t length = end != NULL ? (size_t)(end - start) : strlen(start);
        char text[48] = {0};
        (void)memcpy(text, start, length < sizeof(text) - 1 ? length : sizeof(text) - 1);
        mxSetCell(cells, i, mxCreateString(text));
        start = end != NULL ? end + 1 : start + length;
    }
    return cells;
}
static mxArray *propagate(const Binding *binding, const mxArray *values, const mxArray *spreads,
    mxArray **err) {
    const size_t count = (size_t)binding->count;
    if (binding->propagate == NULL || !mxIsDouble(values) || !mxIsDouble(spreads) ||
        mxIsComplex(values) || mxIsComplex(spreads) || mxGetNumberOfElements(values) != count ||
        mxGetNumberOfElements(spreads) != count) {
        mexErrMsgIdAndTxt("ricemath:viewfactor:invalid_input", "No uncertain form for this call");
        return mxCreateDoubleMatrix(0, 0, mxREAL);
    }
    double out[2] = {0, 0};
    double grad[16] = {0};
    int32_t note = 0;
    rm_viewfactor_error_detail detail = {0};
    const int32_t status = binding->propagate(mxGetPr(values), mxGetPr(spreads), out, &note,
        grad, &detail);
    if (status != 0) {
        *err = failure(status, &detail);
        return mxCreateDoubleMatrix(0, 0, mxREAL);
    }
    const char *fields[] = {"value", "std_dev", "note", "gradient", "labels"};
    mxArray *result = mxCreateStructMatrix(1, 1, 5, fields);
    mxSetField(result, 0, "value", mxCreateDoubleScalar(out[0]));
    mxSetField(result, 0, "std_dev", mxCreateDoubleScalar(out[1]));
    mxSetField(result, 0, "note", mxCreateDoubleScalar((double)note));
    mxArray *gradient = mxCreateDoubleMatrix(1, (mwSize)(binding->count - (binding->count == 4 &&
        strcmp(binding->name, "shielded_plates_exchange") == 0 ? 1 : 0)), mxREAL);
    (void)memcpy(mxGetPr(gradient), grad, mxGetNumberOfElements(gradient) * sizeof(double));
    mxSetField(result, 0, "gradient", gradient);
    mxSetField(result, 0, "labels", label_cells(binding->labels));
    return result;
}
static const Binding *find_binding(const char *name) {
    for (size_t i = 0; i < sizeof(bindings) / sizeof(bindings[0]); ++i) {
        if (strcmp(name, bindings[i].name) == 0) { return &bindings[i]; }
    }
    return NULL;
}
static mxArray *function_names(void) {
    const mwSize total = (mwSize)(sizeof(bindings) / sizeof(bindings[0]));
    mxArray *out = mxCreateCellMatrix(total, 1);
    for (mwIndex i = 0; i < total; ++i) {
        mxSetCell(out, i, mxCreateString(bindings[i].name));
    }
    return out;
}
static mxArray *dispatch_propagate(const mxArray *prhs[], mxArray **err) {
    char target[128];
    if (!mxIsChar(prhs[1]) || mxGetString(prhs[1], target, sizeof(target)) != 0) {
        mexErrMsgIdAndTxt("ricemath:viewfactor:invalid_input", "Expected a function name");
    }
    const Binding *binding = find_binding(target);
    if (binding == NULL) {
        mexErrMsgIdAndTxt("ricemath:viewfactor:invalid_input", "Unknown function");
        return NULL;
    }
    return propagate(binding, prhs[2], prhs[3], err);
}
static mxArray *dispatch(int nrhs, const mxArray *prhs[], mxArray **err) {
    char name[128];
    if (nrhs < 1 || !mxIsChar(prhs[0]) || mxGetString(prhs[0], name, sizeof(name)) != 0) {
        mexErrMsgIdAndTxt("ricemath:viewfactor:invalid_input", "Expected a function name");
    }
    if (nrhs == 1 && strcmp(name, "version") == 0) {
        return mxCreateString(rm_viewfactor_version());
    }
    if (nrhs == 1 && strcmp(name, "functions") == 0) { return function_names(); }
    if (nrhs == 4 && strcmp(name, "propagate") == 0) { return dispatch_propagate(prhs, err); }
    if (nrhs == 7 && strcmp(name, "polygon_view_factor") == 0) { return evaluate_polygon(nrhs, prhs, err); }
    const Binding *binding = find_binding(name);
    if (binding != NULL && nrhs == binding->count + 1) {
        return binding->vector ? evaluate_vectors(binding, nrhs, prhs, err) :
            evaluate(binding, nrhs, prhs, err);
    }
    mexErrMsgIdAndTxt("ricemath:viewfactor:invalid_input", "Unknown function or wrong argument count");
    return NULL;
}
void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[]) {
    if (nlhs > 2) {
        mexErrMsgIdAndTxt("ricemath:viewfactor:invalid_input", "Expected at most two outputs");
    }
    mxArray *err = NULL;
    mxArray *out = dispatch(nrhs, prhs, &err);
    if (nlhs < 2 && err != NULL) {
        char identifier[128];
        char kind[32];
        char field[32];
        char reason[128];
        (void)mxGetString(mxGetField(err, 0, "kind_name"), kind, sizeof(kind));
        (void)mxGetString(mxGetField(err, 0, "field"), field, sizeof(field));
        (void)mxGetString(mxGetField(err, 0, "reason"), reason, sizeof(reason));
        (void)snprintf(identifier, sizeof(identifier), "ricemath:viewfactor:%s", kind);
        mexErrMsgIdAndTxt(identifier, "%s: %s", field, reason);
    }
    if (nlhs == 2) { plhs[1] = err != NULL ? err : mxCreateDoubleMatrix(0, 0, mxREAL); }
    if (nlhs >= 1) {
        plhs[0] = out;
    } else {
        mxDestroyArray(out);
    }
}
