function [result, err] = secondary_spectrum(varargin)
% SECONDARY_SPECTRUM C library secondary_spectrum.
% Usage: result = ricemath.paraxial.secondary_spectrum(focal_length, partial_1, abbe_1, partial_2, abbe_2)
% Inputs: real single/double arrays or structs with C field names.
% Lengths share units; curvature is inverse length; angles are radians.
% Indices, magnification and matrix a,d are dimensionless.
% Outputs: numeric array or struct retaining C field names and input shape.
% Errors: ricemath:paraxial:<kind>, with the C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_paraxial_call('secondary_spectrum', ...
        {{}, {}, {}, {}, {}}, ...
        {}, nargout, varargin{:});
end
