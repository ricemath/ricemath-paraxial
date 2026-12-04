function [result, err] = thin_lens(varargin)
% THIN_LENS C library thin_lens.
% Usage: result = ricemath.paraxial.thin_lens(focal_length)
% Inputs: real single/double arrays or structs with C field names.
% Lengths share units; curvature is inverse length; angles are radians.
% Indices, magnification and matrix a,d are dimensionless.
% Outputs: numeric array or struct retaining C field names and input shape.
% Errors: ricemath:paraxial:<kind>, with the C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_paraxial_call('thin_lens', ...
        {{}}, ...
        {'a', 'b', 'c', 'd'}, nargout, varargin{:});
end
