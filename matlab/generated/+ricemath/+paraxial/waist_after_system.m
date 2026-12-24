function [result, err] = waist_after_system(varargin)
% WAIST_AFTER_SYSTEM C library waist_after_system.
% Usage: result = ricemath.paraxial.waist_after_system(m, waist, wavelength, index_in, index_out)
% Inputs: real single/double arrays or structs with C field names.
% Lengths share units; curvature is inverse length; angles are radians.
% Indices, magnification and matrix a,d are dimensionless.
% Outputs: numeric array or struct retaining C field names and input shape.
% A scalar struct with value and std_dev is a measured input; the result then holds
% value, std_dev and gradient (see docs/matlab.md).
% Errors: ricemath:paraxial:<kind>, with the C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_paraxial_call('waist_after_system', ...
        {{'a', 'b', 'c', 'd'}, {'radius', 'position'}, {}, {}, {}}, ...
        {'radius', 'position'}, ...
        {'a', 'b', 'c', 'd', 'radius', 'position', 'wavelength', 'index_in', 'index_out'}, ...
        nargout, varargin{:});
end
