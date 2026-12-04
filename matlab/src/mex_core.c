/* Copyright (c) 2026 Kevin J. Rice */
#include <mex.h>
#include <stdbool.h>
#include <stdio.h>
#include <string.h>
#include "ricemath_paraxial.h"
typedef int32_t (*invoke)(const double *, double *, rm_paraxial_error_detail *);
typedef struct {
    const char *name;
    size_t inputs;
    size_t outputs;
    invoke wide;
    invoke narrow;
} binding;
#include "ricemath_paraxial_mex_table.h"
static void require(bool valid, const char *message) {
    if (!valid) {
        mexErrMsgIdAndTxt("ricemath:paraxial:invalid_input", "%s", message);
    }
}
static mxArray *evaluate(const binding *entry, const mxArray *data, bool narrow) {
    require(mxIsDouble(data) && !mxIsComplex(data) && !mxIsSparse(data)
            && mxGetNumberOfDimensions(data) == 2 && mxGetN(data) == entry->inputs,
            "Expected a full real double matrix with one column per input field");
    const size_t count = mxGetM(data);
    mxArray *result = mxCreateDoubleMatrix((mwSize)count, (mwSize)entry->outputs, mxREAL);
    for (size_t i = 0; i < count; ++i) {
        double input[32] = {0};
        double output[16] = {0};
        for (size_t j = 0; j < entry->inputs; ++j) {
            input[j] = mxGetPr(data)[i + j * count];
        }
        rm_paraxial_error_detail detail = {0};
        const int32_t status = (narrow ? entry->narrow : entry->wide)(input, output, &detail);
        if (status != 0) {
            char identifier[96];
            (void)snprintf(identifier, sizeof(identifier), "ricemath:paraxial:%s",
                           rm_paraxial_error_kind_name(status));
            mxDestroyArray(result);
            mexErrMsgIdAndTxt(identifier, "%s: %s", detail.field, detail.reason);
        }
        for (size_t j = 0; j < entry->outputs; ++j) {
            mxGetPr(result)[i + j * count] = output[j];
        }
    }
    return result;
}
void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[]) {
    char name[96];
    require(nlhs <= 1 && nrhs >= 1 && mxIsChar(prhs[0]), "Expected a command name");
    require(mxGetString(prhs[0], name, sizeof(name)) == 0, "Command name too long");
    if (strcmp(name, "version") == 0) {
        require(nrhs == 1, "version takes no arguments");
        plhs[0] = mxCreateString(rm_paraxial_version());
        return;
    }
    if (strcmp(name, "functions") == 0) {
        require(nrhs == 1, "functions takes no arguments");
        plhs[0] = mxCreateCellMatrix((size_t)(sizeof(bindings) / sizeof(bindings[0])) + 1, 1);
        for (size_t i = 0; i < sizeof(bindings) / sizeof(bindings[0]); ++i) {
            mxSetCell(plhs[0], (mwIndex)i, mxCreateString(bindings[i].name));
        }
        mxSetCell(plhs[0], sizeof(bindings) / sizeof(bindings[0]), mxCreateString("version"));
        return;
    }
    require(nrhs == 3 && mxIsLogicalScalar(prhs[2]), "Expected data and precision flag");
    for (size_t i = 0; i < sizeof(bindings) / sizeof(bindings[0]); ++i) {
        if (strcmp(name, bindings[i].name) == 0) {
            plhs[0] = evaluate(&bindings[i], prhs[1], mxIsLogicalScalarTrue(prhs[2]));
            return;
        }
    }
    mexErrMsgIdAndTxt("ricemath:paraxial:invalid_input", "Unknown function: %s", name);
}
