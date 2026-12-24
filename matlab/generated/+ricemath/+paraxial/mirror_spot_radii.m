function [result, err] = mirror_spot_radii(varargin)
% MIRROR_SPOT_RADII C library mirror_spot_radii.
% Usage: result = ricemath.paraxial.mirror_spot_radii(length, curvature_1, curvature_2, wavelength)
% Inputs: real single/double arrays or structs with C field names.
% Lengths share units; curvature is inverse length; angles are radians.
% Indices, magnification and matrix a,d are dimensionless.
% Outputs: numeric array or struct retaining C field names and input shape.
% A scalar struct with value and std_dev is a measured input; the result then holds
% value, std_dev and gradient (see docs/matlab.md).
% Errors: ricemath:paraxial:<kind>, with the C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_paraxial_call('mirror_spot_radii', ...
        {{}, {}, {}, {}}, ...
        {'out_mirror_1', 'out_mirror_2'}, ...
        {'length', 'curvature_1', 'curvature_2', 'wavelength'}, ...
        nargout, varargin{:});
end
