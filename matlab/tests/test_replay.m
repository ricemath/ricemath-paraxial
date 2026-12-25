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
    assert(isempty(setdiff(names, bound)), ...
           'Every function of the transport catalog must be bound: %s', ...
           strjoin(setdiff(names, bound), ', '));
    rare_status_codes_decode();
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
    assert(differences == 0, '%d differing replay rows', differences);
end

function [equal, detail] = replay_row(name, cells, c_names)
    % Replay_row Compare transport bits and optional core error fields.
    exact = decode(cells{5});
    values = exact;
    if strcmp(cells{2}, 'f32')
        values = single(values);
    end
    if strcmp(name, 'gouy_phase_laguerre_gauss') && abs(exact(4)) >= 2^31
        % The native transport reads an order of magnitude 2^31 as 0 (wasm/src/lib.rs, signed);
        % the C library takes that order as is, so this row has no common expected bits.
        equal = true;
        detail = 'skipped: transport limit for l';
        return
    end
    args = make_args(name, values);
    % A whole-number argument stays double: single cannot hold every 32-bit integer.
    whole = struct('gouy_phase_hermite_gauss', [3 4], 'gouy_phase_laguerre_gauss', [3 4], ...
                   'matrix_power', 2);
    if isfield(whole, name)
        exact_args = make_args(name, exact);
        args(whole.(name)) = exact_args(whole.(name));
    end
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

function args = seidel_args(values)
    % Seidel_args Rebuild the lists and rays of system_seidel.
    % The transport holds the surface count, then three lists and two rays.
    % A first value of -1 means that three explicit list lengths follow.
    if values(1) == -1
        sizes = values(2:4);
        head = 4;
    else
        count = values(1);
        sizes = [count, count + 1, max(count - 1, 0)];
        head = 1;
    end
    stops = cumsum(sizes);
    lists = {values(head + (1:sizes(1))), values(head + stops(1) + (1:sizes(2))), ...
             values(head + stops(2) + (1:sizes(3)))};
    rays = values(head + stops(3) + (1:4));
    args = [lists, {struct('height', rays(1), 'slope', rays(2)), ...
                    struct('height', rays(3), 'slope', rays(4))}];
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
        case {'determinant', 'cardinal_points', 'matrix_power', 'round_trip_q', ...
              'round_trip_gouy', 'round_trip_stability', 'system_image'}
            groups = {matrix};
        case 'mode_overlap'
            groups = {{'re', 'im'}, {'re', 'im'}};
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
        case 'system_seidel'
            args = seidel_args(values);
            return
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

function rare_status_codes_decode()
    % Rare_status_codes_decode Exercise the production MEX decoder with synthetic C statuses.
    % Given rare C codes, when decoded, then kind, position and detail match the header.
    started = tic();
    folder = tempname();
    mkdir(folder);
    restore = onCleanup(@() clean_status_decoder(folder));
    source = fullfile(folder, 'status_replay_mex.c');
    file = fopen(source, 'w');
    assert(file >= 0, 'Cannot create test decoder');
    fprintf(file, '#define mexFunction replay_original_mexFunction\n');
    fprintf(file, '#include "%s"\n', fullfile(pwd, 'matlab/src/mex_core.c'));
    fprintf(file, '#undef mexFunction\n');
    fprintf(file, ['void mexFunction(int n, mxArray **out, int m, const mxArray **in) {\n' ...
                   '(void)n; (void)m; rm_paraxial_error_detail d = {0};\n' ...
                   'd.code = (int32_t)mxGetScalar(in[0]);\n' ...
                   'strcpy(d.field, "out"); strcpy(d.reason, "synthetic failure");\n' ...
                   'out[0] = failure(d.code, &d); }\n']);
    fclose(file);
    fprintf('Building rare-status MEX decoder\n');
    mex('-Icapi/include', '-Imatlab/generated', source, ...
        'target/release/libricemath_paraxial_capi.a', '-ldl', '-lpthread', '-lm', ...
        '-output', fullfile(folder, 'status_replay_mex'));
    fprintf('Replaying rare-status MEX codes\n');
    addpath(folder);
    header = fileread('capi/include/ricemath_paraxial.h');
    constants = {'NULL_POINTER', 'PANIC', 'UNKNOWN_ERROR'};
    names = {'null_pointer', 'panic', 'unknown_error'};
    for k = 1:numel(constants)
        value = regexp(header, ['#define RM_PARAXIAL_' constants{k} ' ([0-9]+)'], ...
                       'tokens', 'once');
        assert(~isempty(value), 'Missing header status');
        kind = str2double(value{1});
        for position = [0, 1, 7]
            status = kind + 256 * position;
            err = status_replay_mex(status);
            assert(err.status == status && err.code == status && err.set == 0);
            assert(strcmp(err.kind_name, names{k}));
            assert(strcmp(err.field, 'out') && strcmp(err.reason, 'synthetic failure'));
            assert(strcmp(err.message, [names{k} ': synthetic failure']));
            assert(~any(isfield(err, {'expected', 'found', 'index', ...
                                      'expected_value', 'found_value'})));
            if position == 0
                assert(isempty(err.position));
            else
                assert(err.position == position - 1);
            end
        end
    end
    fprintf('Rare-status decoder: 9 codes passed in %.3f seconds\n', toc(started));
end

function clean_status_decoder(folder)
    % Clean_status_decoder Release the temporary test MEX and its source.
    clear status_replay_mex;
    if any(strcmp(strsplit(path, pathsep), folder))
        rmpath(folder);
    end
    rmdir(folder, 's');
end
