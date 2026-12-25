function [result, err] = hermite_gauss_amplitude(varargin)
% HERMITE_GAUSS_AMPLITUDE C library hermite_gauss_amplitude.
% Usage: result = ricemath.paraxial.hermite_gauss_amplitude(l, m, x, y, z, waist_radius, wavelength, index)
% Inputs: real single/double arrays or structs with C field names.
% Lengths share units; curvature is inverse length; angles are radians.
% Indices, magnification and matrix a,d are dimensionless.
% Outputs: numeric array or struct retaining C field names and input shape.
% A scalar struct with value and std_dev is a measured input; the result then holds
% value, std_dev and gradient (see docs/matlab.md).
% Errors: ricemath:paraxial:<kind>, with the C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_paraxial_call('hermite_gauss_amplitude', ...
        {{}, {}, {}, {}, {}, {}, {}, {}}, ...
        {'re', 'im'}, ...
        {'l', 'm', 'x', 'y', 'z', 'waist_radius', 'wavelength', 'index'}, ...
        nargout, varargin{:});
end
