function [result, err] = surface_seidel(varargin)
% SURFACE_SEIDEL C library surface_seidel.
% Usage: result = ricemath.paraxial.surface_seidel(curvature, index_before, index_after, marginal, chief)
% Inputs: real single/double arrays or structs with C field names.
% Lengths share units; curvature is inverse length; angles are radians.
% Indices, magnification and matrix a,d are dimensionless.
% Outputs: numeric array or struct retaining C field names and input shape.
% A scalar struct with value and std_dev is a measured input; the result then holds
% value, std_dev and gradient (see docs/matlab.md).
% Errors: ricemath:paraxial:<kind>, with the C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_paraxial_call('surface_seidel', ...
        {{}, {}, {}, {'height', 'slope'}, {'height', 'slope'}}, ...
        {'spherical', 'coma', 'astigmatism', 'petzval', 'distortion'}, ...
        {'curvature', 'index_before', 'index_after', 'height', 'slope', 'height', 'slope'}, ...
        nargout, varargin{:});
end
