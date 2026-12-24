function [result, err] = cardinal_points(varargin)
% CARDINAL_POINTS C library cardinal_points.
% Usage: result = ricemath.paraxial.cardinal_points(m, index_in, index_out)
% Inputs: real single/double arrays or structs with C field names.
% Lengths share units; curvature is inverse length; angles are radians.
% Indices, magnification and matrix a,d are dimensionless.
% Outputs: numeric array or struct retaining C field names and input shape.
% A scalar struct with value and std_dev is a measured input; the result then holds
% value, std_dev and gradient (see docs/matlab.md).
% Errors: ricemath:paraxial:<kind>, with the C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_paraxial_call('cardinal_points', ...
        {{'a', 'b', 'c', 'd'}, {}, {}}, ...
        {'power', 'front_focal_point', 'back_focal_point', 'front_principal_point', 'back_principal_point', 'front_nodal_point', 'back_nodal_point'}, ...
        {'a', 'b', 'c', 'd', 'index_in', 'index_out'}, ...
        nargout, varargin{:});
end
