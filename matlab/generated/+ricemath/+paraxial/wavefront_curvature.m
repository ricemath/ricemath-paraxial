function [result, err] = wavefront_curvature(varargin)
% WAVEFRONT_CURVATURE C library wavefront_curvature.
% Usage: result = ricemath.paraxial.wavefront_curvature(rayleigh_range, z)
% Inputs: real single/double arrays or structs with C field names.
% Lengths share units; curvature is inverse length; angles are radians.
% Indices, magnification and matrix a,d are dimensionless.
% Outputs: numeric array or struct retaining C field names and input shape.
% Errors: ricemath:paraxial:<kind>, with the C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_paraxial_call('wavefront_curvature', ...
        {{}, {}}, ...
        {}, nargout, varargin{:});
end
