function [result, err] = cavity_waist(varargin)
% CAVITY_WAIST C library cavity_waist.
% Usage: result = ricemath.paraxial.cavity_waist(length, curvature_1, curvature_2, wavelength)
% Inputs: real single/double arrays or structs with C field names.
% Lengths share units; curvature is inverse length; angles are radians.
% Indices, magnification and matrix a,d are dimensionless.
% Outputs: numeric array or struct retaining C field names and input shape.
% A scalar struct with value and std_dev is a measured input; the result then holds
% value, std_dev and gradient (see docs/matlab.md).
% Errors: ricemath:paraxial:<kind>, with the C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_paraxial_call('cavity_waist', ...
        {{}, {}, {}, {}}, ...
        {'radius', 'position'}, ...
        {'length', 'curvature_1', 'curvature_2', 'wavelength'}, ...
        nargout, varargin{:});
end
