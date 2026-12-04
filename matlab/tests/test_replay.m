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
                   'gouy_phase_hermite_gauss', 'gouy_phase_laguerre_gauss', 'abbe_number', ...
                   'partial_dispersion', 'axial_colour', 'achromat_powers', ...
                   'secondary_spectrum', 'grin_medium', 'matrix_power', 'real_refract', ...
                   'real_transfer', 'system_seidel', 'stop_shift_seidel', ...
                   'thin_lens_seidel', 'best_form_shape'};
    assert(isequal(sort(setdiff(names, bound)), sort(unavailable)), ...
           'Unavailable functions changed: update the binding scope explicitly');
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
        if ~replay_row(name, cells)
            differences = differences + 1;
            if differences <= 10
                fprintf(2, 'Replay difference: line %d, %s (%s)\n', line, name, cells{4});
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

function equal = replay_row(name, cells)
    % Replay_row Compare transport bits and optional core error fields.
    values = decode(cells{5});
    if strcmp(cells{2}, 'f32')
        values = single(values);
    end
    args = arguments(name, values);
    call = str2func(['ricemath.paraxial.' name]);
    [result, err] = call(args{:});
    status = 0;
    field = '-';
    if ~isempty(err)
        status = err.status;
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
    equal = status == str2double(cells{7}) && strcmp(field, cells{8}) ...
            && strcmp(actual, expected);
end

function values = decode(text)
    % Decode Treat a dash as no values; retain every binary64 transport bit.
    values = [];
    if ~strcmp(text, '-')
        hex = strsplit(text, ';');
        assert(all(cellfun(@(part) ~isempty(regexp(part, ...
               '^[0-9a-f]{16}$', 'once')), hex)), 'Invalid transport bits');
        values = hex2num(char(hex)).';
    end
end

function args = arguments(name, values)
    % Arguments Reassemble C structs from the flattened transport arguments.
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
