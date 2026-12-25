function [result, err] = mode_matching_distances(varargin)
% MODE_MATCHING_DISTANCES C library mode_matching_distances.
% Usage: result = ricemath.paraxial.mode_matching_distances(waist_in, waist_out, focal_length, wavelength, index)
% Inputs: real single/double arrays or structs with C field names.
% Lengths share units; curvature is inverse length; angles are radians.
% Indices, magnification and matrix a,d are dimensionless.
% Outputs: numeric array or struct retaining C field names and input shape.
% A scalar struct with value and std_dev is a measured input; the result then holds
% value, std_dev and gradient (see docs/matlab.md).
% Errors: ricemath:paraxial:<kind>, with the C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_paraxial_call('mode_matching_distances', ...
        {{}, {}, {}, {}, {}}, ...
        {'out_distance_in', 'out_distance_out'}, ...
        {'waist_in', 'waist_out', 'focal_length', 'wavelength', 'index'}, ...
        nargout, varargin{:});
end
