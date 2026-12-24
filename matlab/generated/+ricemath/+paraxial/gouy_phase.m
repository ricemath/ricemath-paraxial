function [result, err] = gouy_phase(varargin)
% GOUY_PHASE C library gouy_phase.
% Usage: result = ricemath.paraxial.gouy_phase(rayleigh_range, z)
% Inputs: real single/double arrays or structs with C field names.
% Lengths share units; curvature is inverse length; angles are radians.
% Indices, magnification and matrix a,d are dimensionless.
% Outputs: numeric array or struct retaining C field names and input shape.
% A scalar struct with value and std_dev is a measured input; the result then holds
% value, std_dev and gradient (see docs/matlab.md).
% Errors: ricemath:paraxial:<kind>, with the C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_paraxial_call('gouy_phase', ...
        {{}, {}}, ...
        {}, ...
        {'rayleigh_range', 'z'}, ...
        nargout, varargin{:});
end
