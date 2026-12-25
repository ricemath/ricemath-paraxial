function [result, err] = system_image(varargin)
% SYSTEM_IMAGE C library system_image.
% Usage: result = ricemath.paraxial.system_image(m, object_distance)
% Inputs: real single/double arrays or structs with C field names.
% Lengths share units; curvature is inverse length; angles are radians.
% Indices, magnification and matrix a,d are dimensionless.
% Outputs: numeric array or struct retaining C field names and input shape.
% A scalar struct with value and std_dev is a measured input; the result then holds
% value, std_dev and gradient (see docs/matlab.md).
% Errors: ricemath:paraxial:<kind>, with the C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_paraxial_call('system_image', ...
        {{'a', 'b', 'c', 'd'}, {}}, ...
        {'distance', 'magnification'}, ...
        {'a', 'b', 'c', 'd', 'object_distance'}, ...
        nargout, varargin{:});
end
