function [result, err] = real_refract(varargin)
% REAL_REFRACT C library real_refract.
% Usage: result = ricemath.paraxial.real_refract(curvature, index_before, index_after, ray)
% Inputs: real single/double arrays or structs with C field names.
% Lengths share units; curvature is inverse length; angles are radians.
% Indices, magnification and matrix a,d are dimensionless.
% Outputs: numeric array or struct retaining C field names and input shape.
% Errors: ricemath:paraxial:<kind>, with the C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_paraxial_call('real_refract', ...
        {{}, {}, {}, {'height', 'slope'}}, ...
        {'height', 'slope'}, nargout, varargin{:});
end
