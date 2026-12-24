function [result, err] = waist_from_beam(varargin)
% WAIST_FROM_BEAM C library waist_from_beam.
% Usage: result = ricemath.paraxial.waist_from_beam(beam_radius, curvature, wavelength, index)
% Inputs: real single/double arrays or structs with C field names.
% Lengths share units; curvature is inverse length; angles are radians.
% Indices, magnification and matrix a,d are dimensionless.
% Outputs: numeric array or struct retaining C field names and input shape.
% A scalar struct with value and std_dev is a measured input; the result then holds
% value, std_dev and gradient (see docs/matlab.md).
% Errors: ricemath:paraxial:<kind>, with the C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_paraxial_call('waist_from_beam', ...
        {{}, {}, {}, {}}, ...
        {'radius', 'position'}, ...
        {'beam_radius', 'curvature', 'wavelength', 'index'}, ...
        nargout, varargin{:});
end
