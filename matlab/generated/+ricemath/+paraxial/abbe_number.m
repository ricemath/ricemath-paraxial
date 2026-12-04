function [result, err] = abbe_number(varargin)
% ABBE_NUMBER C library abbe_number.
% Usage: result = ricemath.paraxial.abbe_number(index_d, index_f, index_c)
% Inputs: real single/double arrays or structs with C field names.
% Lengths share units; curvature is inverse length; angles are radians.
% Indices, magnification and matrix a,d are dimensionless.
% Outputs: numeric array or struct retaining C field names and input shape.
% Errors: ricemath:paraxial:<kind>, with the C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_paraxial_call('abbe_number', ...
        {{}, {}, {}}, ...
        {}, nargout, varargin{:});
end
