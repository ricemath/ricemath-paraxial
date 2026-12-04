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
static void fail(int32_t status, const rm_paraxial_error_detail *detail) {
    char identifier[96];
    (void)snprintf(identifier, sizeof(identifier), "ricemath:paraxial:%s",
                   rm_paraxial_error_kind_name(status));
    mexErrMsgIdAndTxt(identifier, "%s: %s", detail->field, detail->reason);
}
static mxArray *system_matrix(const mxArray *data, bool narrow) {
    require(mxIsDouble(data) && !mxIsComplex(data) && !mxIsSparse(data)
            && mxGetNumberOfDimensions(data) == 2 && mxGetN(data) == 4,
            "Expected a full real double matrix with columns a, b, c, d");
    const size_t count = mxGetM(data);
    const double *source = mxGetPr(data);
    rm_paraxial_error_detail detail = {0};
    double result[4] = {0};
    int32_t status = 0;
    if (narrow) {
        rm_paraxial_ray_matrix_f32 *elements = mxCalloc(count + 1, sizeof(*elements));
        rm_paraxial_ray_matrix_f32 out = {0};
        for (size_t i = 0; i < count; ++i) {
            elements[i].a = (float)source[i];
            elements[i].b = (float)source[i + count];
            elements[i].c = (float)source[i + 2 * count];
            elements[i].d = (float)source[i + 3 * count];
        }
        status = rm_paraxial_system_matrix_f32(elements, count, &out, &detail);
        mxFree(elements);
        result[0] = (double)out.a;
        result[1] = (double)out.b;
        result[2] = (double)out.c;
        result[3] = (double)out.d;
    } else {
        rm_paraxial_ray_matrix *elements = mxCalloc(count + 1, sizeof(*elements));
        rm_paraxial_ray_matrix out = {0};
        for (size_t i = 0; i < count; ++i) {
            elements[i].a = source[i];
            elements[i].b = source[i + count];
            elements[i].c = source[i + 2 * count];
            elements[i].d = source[i + 3 * count];
        }
        status = rm_paraxial_system_matrix(elements, count, &out, &detail);
        mxFree(elements);
        result[0] = out.a;
        result[1] = out.b;
        result[2] = out.c;
        result[3] = out.d;
    }
    if (status != 0) {
        fail(status, &detail);
    }
    mxArray *output = mxCreateDoubleMatrix(1, 4, mxREAL);
    (void)memcpy(mxGetPr(output), result, sizeof(result));
    return output;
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
            mxDestroyArray(result);
            fail(status, &detail);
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
        plhs[0] = mxCreateCellMatrix((size_t)(sizeof(bindings) / sizeof(bindings[0])) + 2, 1);
        for (size_t i = 0; i < sizeof(bindings) / sizeof(bindings[0]); ++i) {
            mxSetCell(plhs[0], (mwIndex)i, mxCreateString(bindings[i].name));
        }
        mxSetCell(plhs[0], sizeof(bindings) / sizeof(bindings[0]), mxCreateString("version"));
        mxSetCell(plhs[0], sizeof(bindings) / sizeof(bindings[0]) + 1,
                  mxCreateString("system_matrix"));
        return;
    }
    require(nrhs == 3 && mxIsLogicalScalar(prhs[2]), "Expected data and precision flag");
    if (strcmp(name, "system_matrix") == 0) {
        plhs[0] = system_matrix(prhs[1], mxIsLogicalScalarTrue(prhs[2]));
        return;
    }
    for (size_t i = 0; i < sizeof(bindings) / sizeof(bindings[0]); ++i) {
        if (strcmp(name, bindings[i].name) == 0) {
            plhs[0] = evaluate(&bindings[i], prhs[1], mxIsLogicalScalarTrue(prhs[2]));
            return;
        }
    }
    mexErrMsgIdAndTxt("ricemath:paraxial:invalid_input", "Unknown function: %s", name);
}
