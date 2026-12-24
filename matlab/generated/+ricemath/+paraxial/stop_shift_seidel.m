function [result, err] = stop_shift_seidel(varargin)
% STOP_SHIFT_SEIDEL C library stop_shift_seidel.
% Usage: result = ricemath.paraxial.stop_shift_seidel(sums, e)
% Inputs: real single/double arrays or structs with C field names.
% Lengths share units; curvature is inverse length; angles are radians.
% Indices, magnification and matrix a,d are dimensionless.
% Outputs: numeric array or struct retaining C field names and input shape.
% A scalar struct with value and std_dev is a measured input; the result then holds
% value, std_dev and gradient (see docs/matlab.md).
% Errors: ricemath:paraxial:<kind>, with the C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_paraxial_call('stop_shift_seidel', ...
        {{'spherical', 'coma', 'astigmatism', 'petzval', 'distortion'}, {}}, ...
        {'spherical', 'coma', 'astigmatism', 'petzval', 'distortion'}, ...
        {'spherical', 'coma', 'astigmatism', 'petzval', 'distortion', 'e'}, ...
        nargout, varargin{:});
end
