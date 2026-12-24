/* Copyright (c) 2026 Kevin J. Rice */
#include <mex.h>
#include <stdbool.h>
#include <stdio.h>
#include <string.h>
#include "ricemath_paraxial.h"
#include "ricemath_paraxial_uncertain.h"
typedef int32_t (*invoke)(const double *, double *, rm_paraxial_error_detail *);
typedef int32_t (*measured_invoke)(const double *, const double *, double *, double *,
                                  rm_paraxial_error_detail *);
typedef struct {
    const char *name;
    size_t inputs;
    size_t outputs;
    invoke wide;
    invoke narrow;
    measured_invoke measured;
} binding;
#include "ricemath_paraxial_mex_table.h"
static void require(bool valid, const char *message) {
    if (!valid) {
        mexErrMsgIdAndTxt("ricemath:paraxial:invalid_input", "%s", message);
    }
}
static mxArray *failure(int32_t status, const rm_paraxial_error_detail *detail) {
    const char *fields[] = {"status", "kind_name", "message", "code", "set", "position",
                            "field", "reason"};
    mxArray *error = mxCreateStructMatrix(1, 1, 8, fields);
    char message[256];
    const int32_t kind = rm_paraxial_error_kind(status);
    if (kind == 1) {
        (void)snprintf(message, sizeof(message), "invalid input %s: %s",
                       detail->field, detail->reason);
    } else if (kind == 2) {
        (void)snprintf(message, sizeof(message), "no value: %s", detail->reason);
    } else {
        (void)snprintf(message, sizeof(message), "%s: %s",
                       rm_paraxial_error_kind_name(status), detail->reason);
    }
    mxSetField(error, 0, "status", mxCreateDoubleScalar((double)status));
    mxSetField(error, 0, "kind_name", mxCreateString(rm_paraxial_error_kind_name(status)));
    mxSetField(error, 0, "message", mxCreateString(message));
    mxSetField(error, 0, "code", mxCreateDoubleScalar((double)detail->code));
    mxSetField(error, 0, "set", mxCreateDoubleScalar((double)detail->set));
    mxSetField(error, 0, "position", status >> 8
               ? mxCreateDoubleScalar((double)((status >> 8) - 1))
               : mxCreateDoubleMatrix(0, 0, mxREAL));
    mxSetField(error, 0, "field", mxCreateString(detail->field));
    mxSetField(error, 0, "reason", mxCreateString(detail->reason));
    const char *numbers[] = {"expected", "found", "index", "expected_value", "found_value"};
    const uint64_t integers[] = {detail->expected, detail->found, detail->index};
    const double reals[] = {detail->expected_value, detail->found_value};
    for (unsigned int i = 0; i < 5; ++i) {
        if ((detail->set & (1U << i)) != 0) {
            mxArray *value;
            if (i < 3) {
                value = mxCreateNumericMatrix(1, 1, mxUINT64_CLASS, mxREAL);
                *(uint64_t *)mxGetData(value) = integers[i];
            } else {
                value = mxCreateDoubleScalar(reals[i - 3]);
            }
            (void)mxAddField(error, numbers[i]);
            mxSetField(error, 0, numbers[i], value);
        }
    }
    return error;
}
static void fail(int32_t status, const rm_paraxial_error_detail *detail, mxArray **error) {
    *error = failure(status, detail);
}
static mxArray *system_matrix(const mxArray *data, bool narrow, mxArray **error) {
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
        fail(status, &detail, error);
        return mxCreateDoubleMatrix(0, 0, mxREAL);
    }
    mxArray *output = mxCreateDoubleMatrix(1, 4, mxREAL);
    (void)memcpy(mxGetPr(output), result, sizeof(result));
    return output;
}
static mxArray *evaluate(const binding *entry, const mxArray *data, bool narrow, mxArray **error) {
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
            fail(status, &detail, error);
            return mxCreateDoubleMatrix(0, 0, mxREAL);
        }
        for (size_t j = 0; j < entry->outputs; ++j) {
            mxGetPr(result)[i + j * count] = output[j];
        }
    }
    return result;
}
static mxArray *propagate(const binding *entry, const mxArray *values, const mxArray *spread,
                          mxArray **error) {
    require(entry->measured != NULL, "Function takes no measured inputs");
    require(mxIsDouble(values) && !mxIsComplex(values) && !mxIsSparse(values)
            && mxGetNumberOfElements(values) == entry->inputs
            && mxIsDouble(spread) && !mxIsComplex(spread) && !mxIsSparse(spread)
            && mxGetNumberOfElements(spread) == entry->inputs,
            "Expected one value and one std_dev per input field");
    double output[48] = {0};
    double gradient[256] = {0};
    rm_paraxial_error_detail detail = {0};
    const int32_t status = entry->measured(mxGetPr(values), mxGetPr(spread), output, gradient,
                                           &detail);
    if (status != 0) {
        fail(status, &detail, error);
        return mxCreateDoubleMatrix(0, 0, mxREAL);
    }
    mxArray *result = mxCreateDoubleMatrix((mwSize)entry->outputs, (mwSize)(3 + entry->inputs),
                                           mxREAL);
    for (size_t i = 0; i < entry->outputs; ++i) {
        for (size_t j = 0; j < 3; ++j) {
            mxGetPr(result)[i + j * entry->outputs] = output[3 * i + j];
        }
        for (size_t j = 0; j < entry->inputs; ++j) {
            mxGetPr(result)[i + (3 + j) * entry->outputs] = gradient[i * entry->inputs + j];
        }
    }
    return result;
}
static mxArray *note_text(const mxArray *data) {
    require(mxIsDouble(data) && mxGetNumberOfElements(data) == 1, "Expected one note");
    return mxCreateString(rm_paraxial_note_text((int32_t)mxGetScalar(data)));
}
void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[]) {
    char name[96];
    require(nlhs <= 2 && nrhs >= 1 && mxIsChar(prhs[0]), "Expected a command name");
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
    if (strcmp(name, "note_text") == 0) {
        require(nrhs == 2, "note_text takes one note");
        plhs[0] = note_text(prhs[1]);
        return;
    }
    mxArray *error = NULL;
    bool found = false;
    if (nrhs == 4 && strcmp(name, "propagate") == 0) {
        require(mxIsChar(prhs[1]), "Expected a function name");
        char target[96];
        require(mxGetString(prhs[1], target, sizeof(target)) == 0, "Function name too long");
        for (size_t i = 0; i < sizeof(bindings) / sizeof(bindings[0]); ++i) {
            if (strcmp(target, bindings[i].name) == 0) {
                plhs[0] = propagate(&bindings[i], prhs[2], prhs[3], &error);
                found = true;
                break;
            }
        }
    } else {
        require(nrhs == 3 && mxIsLogicalScalar(prhs[2]), "Expected data and precision flag");
        if (strcmp(name, "system_matrix") == 0) {
            plhs[0] = system_matrix(prhs[1], mxIsLogicalScalarTrue(prhs[2]), &error);
            found = true;
        } else {
            for (size_t i = 0; i < sizeof(bindings) / sizeof(bindings[0]); ++i) {
                if (strcmp(name, bindings[i].name) == 0) {
                    plhs[0] = evaluate(&bindings[i], prhs[1], mxIsLogicalScalarTrue(prhs[2]), &error);
                    found = true;
                    break;
                }
            }
        }
    }

    require(found, "Unknown function");
    if (nlhs == 2) {
        plhs[1] = error != NULL ? error : mxCreateDoubleMatrix(0, 0, mxREAL);
    } else if (error != NULL) {
        char identifier[96];
        char message[256];
        char kind[32];
        (void)mxGetString(mxGetField(error, 0, "kind_name"), kind, sizeof(kind));
        (void)mxGetString(mxGetField(error, 0, "message"), message, sizeof(message));
        (void)snprintf(identifier, sizeof(identifier), "ricemath:paraxial:%s", kind);
        mxDestroyArray(error);
        mexErrMsgIdAndTxt(identifier, "%s", message);
    }
}
