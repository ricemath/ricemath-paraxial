function [result, err] = thin_lens_seidel(varargin)
% THIN_LENS_SEIDEL C library thin_lens_seidel.
% Usage: result = ricemath.paraxial.thin_lens_seidel(power, lens_index, shape, position, height, lagrange)
% Inputs: real single/double arrays or structs with C field names.
% Lengths share units; curvature is inverse length; angles are radians.
% Indices, magnification and matrix a,d are dimensionless.
% Outputs: numeric array or struct retaining C field names and input shape.
% A scalar struct with value and std_dev is a measured input; the result then holds
% value, std_dev and gradient (see docs/matlab.md).
% Errors: ricemath:paraxial:<kind>, with the C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_paraxial_call('thin_lens_seidel', ...
        {{}, {}, {}, {}, {}, {}}, ...
        {'spherical', 'coma', 'astigmatism', 'petzval', 'distortion'}, ...
        {'power', 'lens_index', 'shape', 'position', 'height', 'lagrange'}, ...
        nargout, varargin{:});
end
