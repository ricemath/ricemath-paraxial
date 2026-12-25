function [result, err] = matrix_from_cardinal(varargin)
% MATRIX_FROM_CARDINAL C library matrix_from_cardinal.
% Usage: result = ricemath.paraxial.matrix_from_cardinal(power, front_principal_point, back_principal_point, index_in, index_out)
% Inputs: real single/double arrays or structs with C field names.
% Lengths share units; curvature is inverse length; angles are radians.
% Indices, magnification and matrix a,d are dimensionless.
% Outputs: numeric array or struct retaining C field names and input shape.
% A scalar struct with value and std_dev is a measured input; the result then holds
% value, std_dev and gradient (see docs/matlab.md).
% Errors: ricemath:paraxial:<kind>, with the C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_paraxial_call('matrix_from_cardinal', ...
        {{}, {}, {}, {}, {}}, ...
        {'a', 'b', 'c', 'd'}, ...
        {'power', 'front_principal_point', 'back_principal_point', 'index_in', 'index_out'}, ...
        nargout, varargin{:});
end
