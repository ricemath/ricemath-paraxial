function [result, err] = thick_lens_focal_length(varargin)
% THICK_LENS_FOCAL_LENGTH C library thick_lens_focal_length.
% Usage: result = ricemath.paraxial.thick_lens_focal_length(curvature_1, curvature_2, thickness, lens_index, medium_index)
% Inputs: real single/double arrays or structs with C field names.
% Lengths share units; curvature is inverse length; angles are radians.
% Indices, magnification and matrix a,d are dimensionless.
% Outputs: numeric array or struct retaining C field names and input shape.
% A scalar struct with value and std_dev is a measured input; the result then holds
% value, std_dev and gradient (see docs/matlab.md).
% Errors: ricemath:paraxial:<kind>, with the C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_paraxial_call('thick_lens_focal_length', ...
        {{}, {}, {}, {}, {}}, ...
        {}, ...
        {'curvature_1', 'curvature_2', 'thickness', 'lens_index', 'medium_index'}, ...
        nargout, varargin{:});
end
