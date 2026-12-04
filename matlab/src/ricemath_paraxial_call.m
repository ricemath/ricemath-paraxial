function [result, err] = ricemath_paraxial_call(name, fields, outputs, requested, varargin)
    % Ricemath_paraxial_call Broadcast real inputs and preserve native output fields.
    % Copyright (c) 2026 Kevin J. Rice

    assert(numel(varargin) == numel(fields), ...
           'ricemath:paraxial:invalid_input', 'Wrong argument count');
    values = {};
    for k = 1:numel(fields)
        value = varargin{k};
        if isempty(fields{k})
            values{end + 1} = value;
        else
            assert(isstruct(value) && isscalar(value), ...
                   'ricemath:paraxial:invalid_input', 'Expected a scalar struct');
            for j = 1:numel(fields{k})
                field = fields{k}{j};
                assert(isfield(value, field), ...
                       'ricemath:paraxial:invalid_input', 'Missing field: %s', field);
                values{end + 1} = value.(field);
            end
        end
    end
    shape = 0;
    narrow = false;
    for k = 1:numel(values)
        value = values{k};
        assert((isa(value, 'double') || isa(value, 'single')) && ...
               isreal(value) && ~issparse(value), ...
               'ricemath:paraxial:invalid_input', 'Expected full real single/double inputs');
        narrow = narrow || isa(value, 'single');
        shape = bsxfun(@plus, shape, zeros(size(value)));
    end
    data = zeros(numel(shape), numel(values));
    for k = 1:numel(values)
        indices = reshape(1:numel(values{k}), size(values{k}));
        indices = bsxfun(@plus, indices, zeros(size(shape)));
        value = double(values{k});
        data(:, k) = value(indices(:));
    end
    [data, err] = ricemath_paraxial_mex(name, data, narrow);
    if ~isempty(err)
        result = [];
        raise_error(err, requested);
        return
    end
    if narrow
        data = single(data);
    end
    if isempty(outputs)
        result = reshape(data, size(shape));
    else
        result = struct();
        for k = 1:numel(outputs)
            result.(outputs{k}) = reshape(data(:, k), size(shape));
        end
    end
end

function raise_error(err, requested)
    % Raise_error Preserve the single-output exception contract.
    if requested < 2
        error(['ricemath:paraxial:' err.kind_name], '%s', err.message);
    end
end
