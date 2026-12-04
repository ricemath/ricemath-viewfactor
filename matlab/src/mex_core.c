/* Stateless element dispatch over the C ABI. Copyright (c) 2026 Kevin J. Rice */
#include <mex.h>
#include <math.h>
#include <stdio.h>
#include <string.h>
#include "ricemath_viewfactor.h"
typedef struct {
    const char *name;
    int count;
    int32_t (*call)(const double *, void *, rm_viewfactor_error_detail *, int);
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
            mxIsSparse(prhs[k]) || mxGetClassID(prhs[k]) != mxGetClassID(prhs[1]) ||
            mxGetNumberOfDimensions(prhs[k]) != mxGetNumberOfDimensions(prhs[1]) ||
            memcmp(mxGetDimensions(prhs[k]), mxGetDimensions(prhs[1]),
                mxGetNumberOfDimensions(prhs[1]) * sizeof(mwSize)) != 0) {
            mexErrMsgIdAndTxt("ricemath:viewfactor:invalid_input", "Expected matching real dense arrays");
        }
    }
}
static mxArray *evaluate(const Binding *binding, int nrhs, const mxArray *prhs[]) {
    check_arrays(nrhs, prhs);
    const int single = mxIsSingle(prhs[1]);
    mxArray *out = mxCreateNumericArray(mxGetNumberOfDimensions(prhs[1]),
        mxGetDimensions(prhs[1]), single ? mxSINGLE_CLASS : mxDOUBLE_CLASS, mxREAL);
    for (mwIndex i = 0; i < mxGetNumberOfElements(prhs[1]); ++i) {
        double x[9] = {0};
        for (int k = 1; k < nrhs; ++k) {
            x[k - 1] = single ? (double)((const float *)mxGetData(prhs[k]))[i] :
                ((const double *)mxGetData(prhs[k]))[i];
        }
        rm_viewfactor_error_detail detail = {0};
        void *slot = single ? (void *)&((float *)mxGetData(out))[i] :
            (void *)&((double *)mxGetData(out))[i];
        const int32_t status = binding->call(x, slot, &detail, single);
        if (status != 0) {
            char identifier[128];
            (void)snprintf(identifier, sizeof(identifier), "ricemath:viewfactor:%s",
                rm_viewfactor_error_kind_name(status));
            mxDestroyArray(out);
            mexErrMsgIdAndTxt(identifier, "%s: %s", detail.field, detail.reason);
        }
    }
    return out;
}
static mxArray *dispatch(int nrhs, const mxArray *prhs[]) {
    char name[128];
    if (nrhs < 1 || !mxIsChar(prhs[0]) || mxGetString(prhs[0], name, sizeof(name)) != 0) {
        mexErrMsgIdAndTxt("ricemath:viewfactor:invalid_input", "Expected a function name");
    }
    if (nrhs == 1 && strcmp(name, "version") == 0) {
        return mxCreateString(rm_viewfactor_version());
    }
    if (nrhs == 1 && strcmp(name, "functions") == 0) {
        mxArray *out = mxCreateCellMatrix(sizeof(bindings) / sizeof(bindings[0]), 1);
        for (mwIndex i = 0; i < sizeof(bindings) / sizeof(bindings[0]); ++i) {
            mxSetCell(out, i, mxCreateString(bindings[i].name));
        }
        return out;
    }
    for (size_t i = 0; i < sizeof(bindings) / sizeof(bindings[0]); ++i) {
        if (strcmp(name, bindings[i].name) == 0 && nrhs == bindings[i].count + 1) {
            return evaluate(&bindings[i], nrhs, prhs);
        }
    }
    mexErrMsgIdAndTxt("ricemath:viewfactor:invalid_input", "Unknown function or wrong argument count");
    return NULL;
}
void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[]);
void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[]) {
    if (nlhs > 1) {
        mexErrMsgIdAndTxt("ricemath:viewfactor:invalid_input", "Expected at most one output");
    }
    mxArray *out = dispatch(nrhs, prhs);
    if (nlhs == 1) {
        plhs[0] = out;
    } else {
        mxDestroyArray(out);
    }
}
