function [result, err] = curved_interface(varargin)
% CURVED_INTERFACE C library curved_interface.
% Usage: result = ricemath.paraxial.curved_interface(curvature, index_before, index_after)
% Inputs: real single/double arrays or structs with C field names.
% Lengths share units; curvature is inverse length; angles are radians.
% Indices, magnification and matrix a,d are dimensionless.
% Outputs: numeric array or struct retaining C field names and input shape.
% A scalar struct with value and std_dev is a measured input; the result then holds
% value, std_dev and gradient (see docs/matlab.md).
% Errors: ricemath:paraxial:<kind>, with the C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_paraxial_call('curved_interface', ...
        {{}, {}, {}}, ...
        {'a', 'b', 'c', 'd'}, ...
        {'curvature', 'index_before', 'index_after'}, ...
        nargout, varargin{:});
end
