function [result, err] = trace_ray(varargin)
% TRACE_RAY C library trace_ray.
% Usage: result = ricemath.paraxial.trace_ray(m, ray)
% Inputs: real single/double arrays or structs with C field names.
% Lengths share units; curvature is inverse length; angles are radians.
% Indices, magnification and matrix a,d are dimensionless.
% Outputs: numeric array or struct retaining C field names and input shape.
% A scalar struct with value and std_dev is a measured input; the result then holds
% value, std_dev and gradient (see docs/matlab.md).
% Errors: ricemath:paraxial:<kind>, with the C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_paraxial_call('trace_ray', ...
        {{'a', 'b', 'c', 'd'}, {'height', 'slope'}}, ...
        {'height', 'slope'}, ...
        {'a', 'b', 'c', 'd', 'height', 'slope'}, ...
        nargout, varargin{:});
end
