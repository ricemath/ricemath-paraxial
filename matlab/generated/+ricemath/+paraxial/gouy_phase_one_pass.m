function [result, err] = gouy_phase_one_pass(varargin)
% GOUY_PHASE_ONE_PASS C library gouy_phase_one_pass.
% Usage: result = ricemath.paraxial.gouy_phase_one_pass(length, curvature_1, curvature_2)
% Inputs: real single/double arrays or structs with C field names.
% Lengths share units; curvature is inverse length; angles are radians.
% Indices, magnification and matrix a,d are dimensionless.
% Outputs: numeric array or struct retaining C field names and input shape.
% A scalar struct with value and std_dev is a measured input; the result then holds
% value, std_dev and gradient (see docs/matlab.md).
% Errors: ricemath:paraxial:<kind>, with the C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_paraxial_call('gouy_phase_one_pass', ...
        {{}, {}, {}}, ...
        {}, ...
        {'length', 'curvature_1', 'curvature_2'}, ...
        nargout, varargin{:});
end
