function [result, err] = ricemath_paraxial_call(name, fields, outputs, labels, requested, varargin)
    % Ricemath_paraxial_call Broadcast real inputs and preserve native output fields.
    % Copyright (c) 2026 Kevin J. Rice

    assert(numel(varargin) == numel(fields), ...
           'ricemath:paraxial:invalid_input', 'Wrong argument count');
    values = flatten_inputs(fields, varargin);
    if ~all(cellfun(@is_plain, values)) && any(cellfun(@isstruct, values))
        % The plain numeric check failed: only now look for measured scalar structs.
        [result, err] = measured_call(name, outputs, labels, requested, values);
        return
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

function values = flatten_inputs(fields, args)
    % Flatten_inputs Expand record arguments into their fields in the plain argument order.
    values = {};
    for k = 1:numel(fields)
        value = args{k};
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
end

function raise_error(err, requested)
    % Raise_error Preserve the single-output exception contract.
    if requested < 2
        error(['ricemath:paraxial:' err.kind_name], '%s', err.message);
    end
end

function plain = is_plain(value)
    % Is_plain Return true for a full real single or double array.
    plain = (isa(value, 'double') || isa(value, 'single')) && isreal(value) && ~issparse(value);
end

function [result, err] = measured_call(name, outputs, labels, requested, values)
    % Measured_call Run the core propagation for scalar structs mixed with exact numbers.
    count = numel(values);
    nominal = zeros(1, count);
    spread = zeros(1, count);
    for k = 1:count
        item = values{k};
        if isstruct(item)
            assert(isscalar(item) && isfield(item, 'value') && isfield(item, 'std_dev'), ...
                   'ricemath:paraxial:invalid_input', ...
                   'Expected a scalar struct with value and std_dev: %s', labels{k});
            assert(is_scalar_number(item.std_dev), ...
                   'ricemath:paraxial:invalid_input', ...
                   'Expected a real scalar std_dev: %s', labels{k});
            spread(k) = double(item.std_dev);
            item = item.value;
        end
        assert(is_plain(item) && isscalar(item), ...
               'ricemath:paraxial:invalid_input', ...
               'Expected full real single/double inputs: %s', labels{k});
        nominal(k) = double(item);
    end
    [data, err] = ricemath_paraxial_mex('propagate', name, nominal, spread);
    if ~isempty(err)
        result = [];
        raise_error(err, requested);
        return
    end
    rows = size(data, 1);
    cells = cell(1, rows);
    reasons = cell(1, rows);
    near = {};
    for i = 1:rows
        note = data(i, 3);
        kind = mod(note, 256);
        label = '';
        if note > 0
            label = labels{floor(note / 256)};
        end
        cell_result = struct('value', data(i, 1), 'std_dev', data(i, 2), ...
                             'gradient', data(i, 4:end), 'unavailable', '');
        if kind == 2
            reasons{i} = ['unavailable: input ' label ' ' ricemath_paraxial_mex('note_text', note)];
            cell_result = struct('value', NaN, 'std_dev', NaN, ...
                                 'gradient', NaN(1, count), 'unavailable', reasons{i});
        elseif kind == 1 && ~any(strcmp(near, label))
            near{end + 1} = label;
        end
        cells{i} = cell_result;
    end
    if all(~cellfun(@isempty, reasons))
        result = [];
        err = struct('status', 2, 'kind_name', 'no_value', ...
                     'message', ['no value: ' strjoin(reasons, '; ')]);
        raise_error(err, requested);
        return
    end
    for k = 1:numel(near)
        warning('ricemath:paraxial:near_limit', 'near_limit: input %s', near{k});
    end
    err = [];
    if isempty(outputs)
        result = cells{1};
    else
        result = cell2struct(cells(:), outputs(:), 1)';
    end
end

function ok = is_scalar_number(value)
    % Is_scalar_number Return true for a real numeric scalar.
    ok = isnumeric(value) && isreal(value) && isscalar(value) && ~issparse(value);
end
