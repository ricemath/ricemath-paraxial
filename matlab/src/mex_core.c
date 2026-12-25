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
static mxArray *system_seidel(const mxArray *data, bool narrow, mxArray **error) {
    /* Layout of the row: three lengths, then curvatures, indices, gaps, marginal and chief ray. */
    require(mxIsDouble(data) && !mxIsComplex(data) && !mxIsSparse(data)
            && mxGetNumberOfDimensions(data) == 2 && mxGetM(data) == 1 && mxGetN(data) >= 7,
            "Expected a full real double row for system_seidel");
    const double *source = mxGetPr(data);
    const size_t lengths[3] = {(size_t)source[0], (size_t)source[1], (size_t)source[2]};
    require(mxGetN(data) == 7 + lengths[0] + lengths[1] + lengths[2],
            "Row length differs from the three list lengths");
    const double *list[3] = {source + 3, source + 3 + lengths[0],
                             source + 3 + lengths[0] + lengths[1]};
    const double *rays = list[2] + lengths[2];
    rm_paraxial_error_detail detail = {0};
    double result[5] = {0};
    int32_t status = 0;
    if (narrow) {
        float *copy = mxCalloc(lengths[0] + lengths[1] + lengths[2] + 1, sizeof(*copy));
        size_t at = 0;
        const float *start[3] = {0};
        for (size_t k = 0; k < 3; ++k) {
            start[k] = copy + at;
            for (size_t i = 0; i < lengths[k]; ++i) {
                copy[at++] = (float)list[k][i];
            }
        }
        const rm_paraxial_ray_f32 marginal = {(float)rays[0], (float)rays[1]};
        const rm_paraxial_ray_f32 chief = {(float)rays[2], (float)rays[3]};
        rm_paraxial_seidel_sums_f32 out = {0};
        status = rm_paraxial_system_seidel_f32(start[0], lengths[0], start[1], lengths[1],
                                               start[2], lengths[2], &marginal, &chief, &out,
                                               &detail);
        mxFree(copy);
        result[0] = (double)out.spherical;
        result[1] = (double)out.coma;
        result[2] = (double)out.astigmatism;
        result[3] = (double)out.petzval;
        result[4] = (double)out.distortion;
    } else {
        const rm_paraxial_ray marginal = {rays[0], rays[1]};
        const rm_paraxial_ray chief = {rays[2], rays[3]};
        rm_paraxial_seidel_sums out = {0};
        status = rm_paraxial_system_seidel(list[0], lengths[0], list[1], lengths[1], list[2],
                                           lengths[2], &marginal, &chief, &out, &detail);
        result[0] = out.spherical;
        result[1] = out.coma;
        result[2] = out.astigmatism;
        result[3] = out.petzval;
        result[4] = out.distortion;
    }
    if (status != 0) {
        fail(status, &detail, error);
        return mxCreateDoubleMatrix(0, 0, mxREAL);
    }
    mxArray *output = mxCreateDoubleMatrix(1, 5, mxREAL);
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
    measured_invoke measured = entry->measured;
    if (measured == NULL) {
        mexErrMsgIdAndTxt("ricemath:paraxial:invalid_input", "%s",
                          "Function takes no measured inputs");
        return mxCreateDoubleMatrix(0, 0, mxREAL);
    }
    require(mxIsDouble(values) && !mxIsComplex(values) && !mxIsSparse(values)
            && mxGetNumberOfElements(values) == entry->inputs
            && mxIsDouble(spread) && !mxIsComplex(spread) && !mxIsSparse(spread)
            && mxGetNumberOfElements(spread) == entry->inputs,
            "Expected one value and one std_dev per input field");
    double output[48] = {0};
    double gradient[256] = {0};
    rm_paraxial_error_detail detail = {0};
    const int32_t status = measured(mxGetPr(values), mxGetPr(spread), output, gradient,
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
static const binding *find_binding(const char *name) {
    for (size_t i = 0; i < sizeof(bindings) / sizeof(bindings[0]); ++i) {
        if (strcmp(name, bindings[i].name) == 0) {
            return &bindings[i];
        }
    }
    return NULL;
}
static mxArray *list_functions(void) {
    const size_t count = sizeof(bindings) / sizeof(bindings[0]);
    mxArray *list = mxCreateCellMatrix((mwSize)count + 3, 1);
    for (size_t i = 0; i < count; ++i) {
        mxSetCell(list, (mwIndex)i, mxCreateString(bindings[i].name));
    }
    mxSetCell(list, (mwIndex)count, mxCreateString("version"));
    mxSetCell(list, (mwIndex)count + 1, mxCreateString("system_matrix"));
    mxSetCell(list, (mwIndex)count + 2, mxCreateString("system_seidel"));
    return list;
}
static bool simple_command(const char *name, const mxArray *prhs[], int nrhs, mxArray **out) {
    if (strcmp(name, "version") == 0) {
        require(nrhs == 1, "version takes no arguments");
        *out = mxCreateString(rm_paraxial_version());
        return true;
    }
    if (strcmp(name, "functions") == 0) {
        require(nrhs == 1, "functions takes no arguments");
        *out = list_functions();
        return true;
    }
    if (strcmp(name, "note_text") == 0) {
        require(nrhs == 2, "note_text takes one note");
        *out = note_text(prhs[1]);
        return true;
    }
    return false;
}
static mxArray *run_propagate(const mxArray *prhs[], mxArray **error) {
    require(mxIsChar(prhs[1]), "Expected a function name");
    char target[96];
    require(mxGetString(prhs[1], target, sizeof(target)) == 0, "Function name too long");
    const binding *entry = find_binding(target);
    if (entry == NULL) {
        mexErrMsgIdAndTxt("ricemath:paraxial:invalid_input", "%s", "Unknown function");
        return NULL;
    }
    return propagate(entry, prhs[2], prhs[3], error);
}
static mxArray *run_plain(const char *name, const mxArray *prhs[], int nrhs, mxArray **error) {
    require(nrhs == 3 && mxIsLogicalScalar(prhs[2]), "Expected data and precision flag");
    const bool narrow = mxIsLogicalScalarTrue(prhs[2]);
    if (strcmp(name, "system_matrix") == 0) {
        return system_matrix(prhs[1], narrow, error);
    }
    if (strcmp(name, "system_seidel") == 0) {
        return system_seidel(prhs[1], narrow, error);
    }
    const binding *entry = find_binding(name);
    if (entry == NULL) {
        mexErrMsgIdAndTxt("ricemath:paraxial:invalid_input", "%s", "Unknown function");
        return NULL;
    }
    return evaluate(entry, prhs[1], narrow, error);
}
static void report_error(int nlhs, mxArray *plhs[], mxArray *error) {
    if (nlhs == 2) {
        plhs[1] = error != NULL ? error : mxCreateDoubleMatrix(0, 0, mxREAL);
        return;
    }
    if (error != NULL) {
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
void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[]) {
    char name[96];
    require(nlhs <= 2 && nrhs >= 1 && mxIsChar(prhs[0]), "Expected a command name");
    require(mxGetString(prhs[0], name, sizeof(name)) == 0, "Command name too long");
    if (simple_command(name, prhs, nrhs, &plhs[0])) {
        return;
    }
    mxArray *error = NULL;
    if (nrhs == 4 && strcmp(name, "propagate") == 0) {
        plhs[0] = run_propagate(prhs, &error);
    } else {
        plhs[0] = run_plain(name, prhs, nrhs, &error);
    }
    report_error(nlhs, plhs, error);
}
