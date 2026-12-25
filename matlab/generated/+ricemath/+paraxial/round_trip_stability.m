function [result, err] = round_trip_stability(varargin)
% ROUND_TRIP_STABILITY C library round_trip_stability.
% Usage: result = ricemath.paraxial.round_trip_stability(m)
% Inputs: real single/double arrays or structs with C field names.
% Lengths share units; curvature is inverse length; angles are radians.
% Indices, magnification and matrix a,d are dimensionless.
% Outputs: numeric array or struct retaining C field names and input shape.
% A scalar struct with value and std_dev is a measured input; the result then holds
% value, std_dev and gradient (see docs/matlab.md).
% Errors: ricemath:paraxial:<kind>, with the C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_paraxial_call('round_trip_stability', ...
        {{'a', 'b', 'c', 'd'}}, ...
        {}, ...
        {'a', 'b', 'c', 'd'}, ...
        nargout, varargin{:});
end
