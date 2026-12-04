function [result, err] = g_parameter(varargin)
% G_PARAMETER C library g_parameter.
% Usage: result = ricemath.paraxial.g_parameter(length, curvature)
% Inputs: real single/double arrays or structs with C field names.
% Lengths share units; curvature is inverse length; angles are radians.
% Indices, magnification and matrix a,d are dimensionless.
% Outputs: numeric array or struct retaining C field names and input shape.
% Errors: ricemath:paraxial:<kind>, with the C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_paraxial_call('g_parameter', ...
        {{}, {}}, ...
        {}, nargout, varargin{:});
end
