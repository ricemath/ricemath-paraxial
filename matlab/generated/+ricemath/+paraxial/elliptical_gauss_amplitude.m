function [result, err] = elliptical_gauss_amplitude(varargin)
% ELLIPTICAL_GAUSS_AMPLITUDE C library elliptical_gauss_amplitude.
% Usage: result = ricemath.paraxial.elliptical_gauss_amplitude(x, y, z, waist_x, waist_y, z0_x, z0_y, wavelength, index)
% Inputs: real single/double arrays or structs with C field names.
% Lengths share units; curvature is inverse length; angles are radians.
% Indices, magnification and matrix a,d are dimensionless.
% Outputs: numeric array or struct retaining C field names and input shape.
% A scalar struct with value and std_dev is a measured input; the result then holds
% value, std_dev and gradient (see docs/matlab.md).
% Errors: ricemath:paraxial:<kind>, with the C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_paraxial_call('elliptical_gauss_amplitude', ...
        {{}, {}, {}, {}, {}, {}, {}, {}, {}}, ...
        {'re', 'im'}, ...
        {'x', 'y', 'z', 'waist_x', 'waist_y', 'z0_x', 'z0_y', 'wavelength', 'index'}, ...
        nargout, varargin{:});
end
