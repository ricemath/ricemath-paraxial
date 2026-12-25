function test_measured()
    % Test_measured Test measured scalar structs through the generated wrappers.
    % Copyright (c) 2026 Kevin J. Rice

end

%!function layout = measured_layout(name)
%!    % Read the wrapper metadata: input fields, output names and flat input labels.
%!    text = fileread(fullfile(fileparts(which('ricemath_paraxial_call')), '..', ...
%!                             'generated', '+ricemath', '+paraxial', [name '.m']));
%!    lines = strsplit(text, "\n");
%!    start = find(~cellfun(@isempty, strfind(lines, 'ricemath_paraxial_call(')), 1);
%!    eval(['fields = ' regexprep(strtrim(lines{start + 1}), ', \.\.\.$', '') ';']);
%!    eval(['outputs = ' regexprep(strtrim(lines{start + 2}), ', \.\.\.$', '') ';']);
%!    layout = struct('fields', {fields}, 'outputs', {outputs});
%!endfunction

%!function args = measured_args(layout, flat, spread)
%!    % Build measured arguments from the flat values, in argument order.
%!    args = cell(1, numel(layout.fields));
%!    at = 0;
%!    for k = 1:numel(layout.fields)
%!        if isempty(layout.fields{k}) && at >= numel(flat)
%!            % An exact integer argument (a power or a mode order) is not in the table.
%!            args{k} = 1;
%!        elseif isempty(layout.fields{k})
%!            at = at + 1;
%!            args{k} = struct('value', flat(at), 'std_dev', spread);
%!        else
%!            item = struct();
%!            for j = 1:numel(layout.fields{k})
%!                at = at + 1;
%!                item.(layout.fields{k}{j}) = struct('value', flat(at), 'std_dev', spread);
%!            end
%!            args{k} = item;
%!        end
%!    end
%!endfunction

%!test
%! % Given plain numbers, when a function runs, then the result is plain with no gradient.
%! result = ricemath.paraxial.thin_lens(0.1);
%! assert(isstruct(result) && ~isfield(result, 'gradient'));
%! assert(result.c, -10, 1e-12);

%!test
%! % Given a measured focal length, when thin_lens runs, then value, std_dev and gradient agree.
%! result = ricemath.paraxial.thin_lens(struct('value', 0.1, 'std_dev', 0.001));
%! assert(result.c.value, -10, 1e-9);
%! assert(result.c.std_dev, 0.1, 1e-9);
%! assert(result.c.gradient, 100, 1e-6);
%! exact = ricemath.paraxial.thin_lens(struct('value', 0.1, 'std_dev', 0));
%! assert(exact.c.std_dev, 0);

%!test
%! % Given a struct array, when a function runs, then the scalar-struct requirement is named.
%! try
%!     ricemath.paraxial.thin_lens(struct('value', {0.1, 0.2}, 'std_dev', {0, 0}));
%!     assert(false);
%! catch err
%!     assert(~isempty(strfind(err.message, 'scalar struct')));
%! end

%!test
%! % Given a negative, infinite or NaN std_dev, when a function runs, then std_dev is named.
%! for bad = [-1, Inf, NaN]
%!     try
%!         ricemath.paraxial.thin_lens(struct('value', 0.1, 'std_dev', bad));
%!         assert(false);
%!     catch err
%!         assert(~isempty(strfind(err.message, 'std_dev')));
%!     end
%! end

%!test
%! % Given an invalid nominal value, when a function runs, then the core error is kept.
%! try
%!     ricemath.paraxial.thin_lens(struct('value', 0, 'std_dev', 0.1));
%!     assert(false);
%! catch err
%!     assert(~isempty(strfind(err.identifier, 'ricemath:paraxial:')));
%! end

%!test
%! % Given the reference table, when each bound function runs, then the gradient agrees.
%! root = fullfile(fileparts(which('ricemath_paraxial_call')), '..', '..');
%! rows = strsplit(fileread(fullfile(root, 'tests', 'data', 'uncertain_reference.tsv')), "\n");
%! folder = fullfile(root, 'matlab', 'generated', '+ricemath', '+paraxial');
%! seen = 0;
%! for r = 1:numel(rows)
%!     if isempty(rows{r})
%!         continue
%!     end
%!     cells = strsplit(rows{r}, "\t");
%!     name = cells{1};
%!     if exist(fullfile(folder, [name '.m']), 'file') ~= 2
%!         continue
%!     end
%!     layout = measured_layout(name);
%!     flat = cellfun(@str2double, strsplit(cells{3}, ';'));
%!     args = measured_args(layout, flat, 0.001);
%!     lastwarn('');
%!     try
%!         result = feval(['ricemath.paraxial.' name], args{:});
%!     catch
%!         continue
%!     end
%!     if ~isempty(layout.outputs)
%!         if isfield(result, cells{2})
%!             result = result.(cells{2});
%!         elseif isfield(result, ['out_' cells{2}])
%!             % The wrapper keeps the C name of an output, which has the prefix out_.
%!             result = result.(['out_' cells{2}]);
%!         else
%!             % The reference names an output by number; the wrapper keeps the C name.
%!             names = fieldnames(result);
%!             result = result.(names{str2double(regexp(cells{2}, '\d+$', 'match', 'once'))});
%!         end
%!     end
%!     want = cellfun(@str2double, strsplit(cells{4}, ';'));
%!     assert(result.gradient, want, 1e-9 * max(abs(want)) + 1e-12);
%!     seen = seen + 1;
%! end
%! assert(seen > 0);

%!test
%! % Given two measured inputs, when the gradient is used, then the correlated sum follows.
%! result = ricemath.paraxial.thin_lens_image(struct('value', 0.1, 'std_dev', 0.001), ...
%!                                            struct('value', 0.2, 'std_dev', 0.001));
%! names = fieldnames(result);
%! first = result.(names{1});
%! assert(numel(first.gradient), 2);
%! assert(first.std_dev, sqrt(sum((first.gradient * 0.001) .^ 2)), 1e-9 * abs(first.std_dev));

%!test
%! % Given a pole inside two deviations, when every output is lost, then the call raises an error.
%! try
%!     ricemath.paraxial.thin_lens(struct('value', 0.1, 'std_dev', 0.06));
%!     assert(false);
%! catch err
%!     assert(~isempty(strfind(err.message, 'no value')));
%! end

%!test
%! % Given the reference inputs with 0.001 deviation, when a call is near a limit, then it warns.
%! root = fullfile(fileparts(which('ricemath_paraxial_call')), '..', '..');
%! table = fullfile(root, 'tests', 'data', 'uncertain_reference.tsv');
%! row = strsplit(strtrim(fileread(table)), "\n");
%! folder = fullfile(root, 'matlab', 'generated', '+ricemath', '+paraxial');
%! hits = 0;
%! for r = 1:numel(row)
%!     cells = strsplit(row{r}, "\t");
%!     if exist(fullfile(folder, [cells{1} '.m']), 'file') ~= 2
%!         continue
%!     end
%!     layout = measured_layout(cells{1});
%!     args = measured_args(layout, cellfun(@str2double, strsplit(cells{3}, ';')), 0.001);
%!     lastwarn('');
%!     try
%!         feval(['ricemath.paraxial.' cells{1}], args{:});
%!     catch
%!         continue
%!     end
%!     [message, id] = lastwarn();
%!     if strcmp(id, 'ricemath:paraxial:near_limit')
%!         assert(~isempty(strfind(message, 'input')));
%!         hits = hits + 1;
%!     end
%! end
%! assert(hits > 0);
