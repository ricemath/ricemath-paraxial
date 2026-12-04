function test_replay()
    % Test_replay Replay native transport rows through the public wrappers.
    % Copyright (c) 2026 Kevin J. Rice

    path = getenv('RICEMATH_PARAXIAL_RESULTS');
    assert(~isempty(path), 'RICEMATH_PARAXIAL_RESULTS must name the native results file');
    source = fileread('wasm/src/lib.rs');
    table = regexp(source, 'pub const FUNCTION_NAMES[^=]*= \[(.*?)\];', 'tokens', 'once');
    names = regexp(table{1}, 'c"([a-z_0-9]+)"', 'tokens');
    names = cellfun(@(item) item{1}, names, 'UniformOutput', false);
    bound = ricemath_paraxial_mex('functions');
    bound(strcmp(bound, 'version')) = [];
    unavailable = {'mode_overlap', 'mode_matching_distances', 'system_image', ...
                   'matrix_from_cardinal', 'round_trip_stability', 'round_trip_q', ...
                   'round_trip_gouy', 'rayleigh_range_m2', 'divergence_half_angle_m2', ...
                   'gouy_phase_hermite_gauss', 'gouy_phase_laguerre_gauss', ...
                   'achromat_powers', 'matrix_power', 'system_seidel'};
    assert(isequal(sort(setdiff(names, bound)), sort(unavailable)), ...
           'Unavailable functions changed: update the binding scope explicitly');
    signatures = c_arguments(bound);
    lines = strsplit(strtrim(fileread(path)), '\n');
    seen = false(2, numel(names));
    count = 0;
    replayed = 0;
    differences = 0;
    finish = [];
    for line = 1:numel(lines)
        if strncmp(lines{line}, 'END ', 4)
            assert(isempty(finish) && line == numel(lines), 'END must appear once, last');
            finish = str2double(lines{line}(5:end));
            continue
        end
        cells = strsplit(lines{line}, '\t', 'collapsedelimiters', false);
        assert(numel(cells) == 8 && strcmp(cells{1}, 'R'), 'Invalid R row');
        id = str2double(cells{3}) + 1;
        assert(id >= 1 && id <= numel(names) && id == fix(id), 'Invalid function id');
        name = names{id};
        count = count + 1;
        if ~ismember(name, bound)
            continue
        end
        assert(ismember(cells{2}, {'f32', 'f64'}), 'Invalid precision');
        seen(1 + strcmp(cells{2}, 'f32'), id) = true;
        replayed = replayed + 1;
        [equal, detail] = replay_row(name, cells, signatures.(name));
        if ~equal
            differences = differences + 1;
            if differences <= 10
                fprintf(2, 'Replay difference: line %d, %s (%s): %s\n', ...
                        line, name, cells{4}, detail);
            end
        end
    end
    assert(~isempty(finish) && count == finish, 'R count differs from END');
    assert(all(all(seen(:, ismember(names, bound)))), 'Bound function lacks a fixture row');
    assert(all(ismember(bound, names)), 'Bound function absent from transport catalog');
    fprintf('Octave replay: %d equal rows, %d unavailable rows, %d total\n', ...
            replayed - differences, count - replayed, count);
    fprintf('Unavailable functions (later work): %s\n', strjoin(unavailable, ', '));
    assert(differences == 0, '%d differing replay rows', differences);
end

function [equal, detail] = replay_row(name, cells, c_names)
    % Replay_row Compare transport bits and optional core error fields.
    values = decode(cells{5});
    if strcmp(cells{2}, 'f32')
        values = single(values);
    end
    args = make_args(name, values);
    call = str2func(['ricemath.paraxial.' name]);
    [result, err] = call(args{:});
    status = 0;
    field = '-';
    if ~isempty(err)
        status = err.status;
        assert(err.code == status && err.set == 0 && ~isempty(err.reason), ...
               'Native core errors must retain code, reason and unset numeric details');
        numeric = {'expected', 'found', 'index', 'expected_value', 'found_value'};
        assert(~any(isfield(err, numeric)), 'Unset detail fields must be absent');
        if ~isempty(err.field)
            field = err.field;
        end
    end
    if isstruct(result)
        result = cell2mat(struct2cell(result)).';
    end
    expected = cells{6};
    actual = '-';
    if ~isempty(result)
        actual = strjoin(cellstr(num2hex(double(result(:)))), ';');
    end
    expected_status = c_status(cells, c_names);
    equal = status == expected_status && strcmp(field, cells{8}) && ...
            strcmp(actual, expected);
    detail = sprintf('status %d/%d, field %s/%s, bits %s/%s', ...
                     status, expected_status, field, cells{8}, actual, expected);
end

function signatures = c_arguments(bound)
    % C_arguments Read C argument positions once for the entire replay.
    header = fileread('capi/include/ricemath_paraxial.h');
    signatures = struct();
    for k = 1:numel(bound)
        name = bound{k};
        signature = regexp(header, ['int32_t rm_paraxial_' name '\(([^;]+)\);'], ...
                           'tokens', 'once');
        args = strsplit(signature{1}, ',');
        signatures.(name) = cellfun(@(arg) regexp(strtrim(arg), ...
                                                  '[a-z_0-9]+$', 'match', 'once'), ...
                                    args, 'UniformOutput', false);
    end
end

function status = c_status(cells, names)
    % C_status Encode the native kind and core field with the C argument position.
    % WASM positions count flattened scalars and omit names of whole structs.
    % C positions count each struct pointer once, as documented in docs/c-api.md.
    status = bitand(str2double(cells{7}), 255);
    position = find(strcmp(names, cells{8}));
    if ~isempty(position)
        status = status + 256 * position;
    end
end

function values = decode(text)
    % Decode Treat a dash as no values; retain every binary64 transport bit.
    values = [];
    if ~strcmp(text, '-')
        hex = strsplit(text, ';');
        valid = cellfun(@(part) ~isempty(regexp(part, '^[0-9a-f]{16}$', 'once')), hex);
        assert(all(valid), 'Invalid transport bits');
        values = hex2num(char(hex)).';
    end
end

function args = make_args(name, values)
    % Make_args Reassemble C structs from the flattened transport arguments.
    matrix = {'a', 'b', 'c', 'd'};
    ray = {'height', 'slope'};
    groups = {};
    switch name
        case 'compose'
            groups = {matrix, matrix};
        case 'trace_ray'
            groups = {matrix, ray};
        case {'determinant', 'cardinal_points'}
            groups = {matrix};
        case 'transform_q'
            groups = {matrix, {'re', 'im'}};
        case 'waist_after_system'
            groups = {matrix, {'radius', 'position'}};
        case 'surface_seidel'
            groups = {{}, {}, {}, ray, ray};
        case 'real_transfer'
            groups = {{}, ray};
        case 'real_refract'
            groups = {{}, {}, {}, ray};
        case 'stop_shift_seidel'
            groups = {{'spherical', 'coma', 'astigmatism', 'petzval', 'distortion'}};
        case 'system_matrix'
            data = reshape(values, 4, []);
            args = {cell2struct(num2cell(data, 2), matrix, 1)};
            return
    end
    args = {};
    offset = 0;
    for k = 1:numel(groups)
        fields = groups{k};
        width = max(1, numel(fields));
        part = values(offset + (1:width));
        if ~isempty(fields)
            part = cell2struct(num2cell(part), fields, 2);
        end
        args{end + 1} = part;
        offset = offset + width;
    end
    args = [args, num2cell(values(offset + 1:end))];
end

%!test
%! % Given native results, when wrappers replay them, then status, bits and fields agree.
%! test_replay();

%!test
%! % Given no results variable, when replay starts, then the error names the variable.
%! saved = getenv('RICEMATH_PARAXIAL_RESULTS');
%! restore = onCleanup(@() setenv('RICEMATH_PARAXIAL_RESULTS', saved));
%! setenv('RICEMATH_PARAXIAL_RESULTS', '');
%! try
%!     test_replay();
%!     error('test:missing_error', 'Expected an error');
%! catch fault
%!     assert(~isempty(strfind(fault.message, 'RICEMATH_PARAXIAL_RESULTS')));
%! end
