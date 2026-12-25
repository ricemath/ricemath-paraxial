function [result, err] = achromat_powers(varargin)
% ACHROMAT_POWERS C library achromat_powers.
% Usage: result = ricemath.paraxial.achromat_powers(power, abbe_1, abbe_2)
% Inputs: real single/double arrays or structs with C field names.
% Lengths share units; curvature is inverse length; angles are radians.
% Indices, magnification and matrix a,d are dimensionless.
% Outputs: numeric array or struct retaining C field names and input shape.
% A scalar struct with value and std_dev is a measured input; the result then holds
% value, std_dev and gradient (see docs/matlab.md).
% Errors: ricemath:paraxial:<kind>, with the C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_paraxial_call('achromat_powers', ...
        {{}, {}, {}}, ...
        {'out_power_1', 'out_power_2'}, ...
        {'power', 'abbe_1', 'abbe_2'}, ...
        nargout, varargin{:});
end
