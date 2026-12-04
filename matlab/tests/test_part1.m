function test_part1()
    % Test_part1 Test generated wrappers and native precision, shapes and errors.
    % Copyright (c) 2026 Kevin J. Rice

end

%!test
%! % Given native Rust results from the gate's single fixture_results run,
%! % when three modules are called, then their typecast bits agree.
%! rows = strsplit(fileread(getenv('RICEMATH_PARAXIAL_RESULTS')), '\n');
%! names = {'propagation', 'beam_radius', 'g_parameter'};
%! ids = [0, 8, 15];
%! for k = 1:numel(names)
%!     for precision = {'f64', 'f32'}
%!         prefix = sprintf('R\t%s\t%d\t', precision{1}, ids(k));
%!         row = rows{find(strncmp(rows, prefix, length(prefix)), 1)};
%!         cells = strsplit(row, '\t');
%!         args = cellfun(@hex2num, ...
%!                        strsplit(cells{5}, ';'), 'UniformOutput', false);
%!         if strcmp(precision{1}, 'f32')
%!             args = cellfun(@single, args, 'UniformOutput', false);
%!         end
%!         result = feval(['ricemath.paraxial.' names{k}], args{:});
%!         if isstruct(result)
%!             result = cell2mat(struct2cell(result));
%!         end
%!         expected = cellfun(@hex2num, ...
%!                            strsplit(cells{6}, ';'));
%!         assert(isequal(typecast(double(result(:)), 'uint64'), ...
%!                        typecast(expected(:), 'uint64')));
%!     end
%! end

%!test
%! % Given broadcast inputs, when called, then the resulting shape is kept.
%! y = ricemath.paraxial.g_parameter([1; 2], [0, 0.25, 0.5]);
%! assert(isequal(size(y), [2, 3]));
%! assert(isequal(y, 1 - [1; 2] .* [0, 0.25, 0.5]));
%! assert(isa(ricemath.paraxial.g_parameter(single(1), 0.5), 'single'));
%! m = ricemath.paraxial.propagation([1, 2]);
%! assert(isequal(m.b, [1, 2]));
%! assert(isequal(ricemath.paraxial.determinant(m), [1, 1]));

%!test
%! % Given invalid input, when called, then the C error identifier is thrown.
%! try
%!     ricemath.paraxial.thin_lens(0);
%!     error('test:missing_error', 'Expected an error');
%! catch fault
%!     assert(strcmp(fault.identifier, 'ricemath:paraxial:invalid_input'));
%!     assert(~isempty(strfind(fault.message, 'focal_length')));
%! end

%!test
%! % Given Cargo version and bound names, when queried, then wrappers match.
%! cargo = fileread('Cargo.toml');
%! version = regexp(cargo, 'version = "([^"]+)"', 'tokens', 'once');
%! assert(strcmp(ricemath.paraxial.version(), version{1}));
%! [status, listing] = system('python3 -I tools/matlab/gen_mex.py --list');
%! assert(status == 0);
%! names = strsplit(strtrim(listing), '\n');
%! assert(isequal(sort(names(:)), sort(ricemath_paraxial_mex('functions')(:))));
%! for k = 1:numel(names)
%!     assert(~isempty(which(['ricemath.paraxial.' names{k}])));
%! end

%!test
%! % Given empty or malformed inputs, when called, then shape or errors are preserved.
%! assert(isequal(size(ricemath.paraxial.g_parameter(zeros(0, 3), 0.5)), [0, 3]));
%! for value = {NaN, Inf, 1i, int32(1), sparse(1)}
%!     try
%!         ricemath.paraxial.thin_lens(value{1});
%!         error('test:missing_error', 'Expected rejection');
%!     catch fault
%!         assert(strcmp(fault.identifier, 'ricemath:paraxial:invalid_input'));
%!     end
%! end
