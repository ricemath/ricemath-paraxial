function [result, err] = best_form_shape(varargin)
% BEST_FORM_SHAPE C library best_form_shape.
% Usage: result = ricemath.paraxial.best_form_shape(lens_index, position)
% Inputs: real single/double arrays or structs with C field names.
% Lengths share units; curvature is inverse length; angles are radians.
% Indices, magnification and matrix a,d are dimensionless.
% Outputs: numeric array or struct retaining C field names and input shape.
% Errors: ricemath:paraxial:<kind>, with the C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_paraxial_call('best_form_shape', ...
        {{}, {}}, ...
        {}, nargout, varargin{:});
end
