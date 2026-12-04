function [result, err] = rayleigh_range(varargin)
% RAYLEIGH_RANGE C library rayleigh_range.
% Usage: result = ricemath.paraxial.rayleigh_range(waist_radius, wavelength, index)
% Inputs: real single/double arrays or structs with C field names.
% Lengths share units; curvature is inverse length; angles are radians.
% Indices, magnification and matrix a,d are dimensionless.
% Outputs: numeric array or struct retaining C field names and input shape.
% Errors: ricemath:paraxial:<kind>, with the C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_paraxial_call('rayleigh_range', ...
        {{}, {}, {}}, ...
        {}, nargout, varargin{:});
end
