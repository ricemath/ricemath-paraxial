function [result, err] = system_matrix(elements)
% SYSTEM_MATRIX Multiply ray matrices in the order that the light meets them.
% Usage: result = ricemath.paraxial.system_matrix(elements)
% Inputs: struct with real vectors a, b, c, d of one length (empty is the identity).
% Outputs: struct with scalar a, b, c, d; single when an input is single.
% Errors: ricemath:paraxial:<kind>, with the C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    assert(isstruct(elements) && isscalar(elements), ...
           'ricemath:paraxial:invalid_input', 'Expected a scalar struct');
    names = {'a', 'b', 'c', 'd'};
    count = -1;
    narrow = false;
    columns = cell(1, 4);
    for k = 1:4
        assert(isfield(elements, names{k}), ...
               'ricemath:paraxial:invalid_input', 'Missing field: %s', names{k});
        value = elements.(names{k});
        assert((isa(value, 'double') || isa(value, 'single')) && ...
               isreal(value) && ~issparse(value) && (isvector(value) || isempty(value)), ...
               'ricemath:paraxial:invalid_input', 'Expected a real vector: %s', names{k});
        narrow = narrow || isa(value, 'single');
        columns{k} = double(value(:));
        assert(count < 0 || count == numel(value), ...
               'ricemath:paraxial:invalid_input', 'Fields differ in length');
        count = numel(value);
    end
    [data, err] = ricemath_paraxial_mex('system_matrix', [columns{:}], narrow);
    if ~isempty(err)
        result = [];
        if nargout < 2
            error(['ricemath:paraxial:' err.kind_name], '%s', err.message);
        end
        return;
    end
    result = struct();
    for k = 1:4
        result.(names{k}) = data(k);
        if narrow
            result.(names{k}) = single(data(k));
        end
    end
end
