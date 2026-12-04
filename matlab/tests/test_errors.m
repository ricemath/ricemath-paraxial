function test_errors()
    % Test_errors Check both public error forms and caller-owned detail.
    % Copyright (c) 2026 Kevin J. Rice

end

%!test
%! % Given each fixture error kind, when called in both forms, then details agree.
%! calls = {@() ricemath.paraxial.thin_lens(0), ...
%!          @() ricemath.paraxial.thin_lens_image(1, 1)};
%! kinds = {'invalid_input', 'no_value'};
%! messages = {'invalid input focal_length: must not be 0', ...
%!             'no value: a field of the result is not a finite value of the type'};
%! for k = 1:numel(calls)
%!     [result, err] = calls{k}();
%!     assert(isempty(result) && strcmp(err.kind_name, kinds{k}));
%!     assert(strcmp(err.message, messages{k}));
%!     assert(err.code == err.status && err.set == 0);
%!     assert(~isfield(err, 'expected') && ~isfield(err, 'found_value'));
%!     try
%!         calls{k}();
%!         error('test:missing_error', 'Expected an error');
%!     catch fault
%!         assert(strcmp(fault.identifier, ['ricemath:paraxial:' kinds{k}]));
%!         assert(~isempty(strfind(fault.message, messages{k})));
%!     end
%! end
%! assert(err.status == 2 && isempty(err.position) && isempty(err.field));
%! [result, err] = ricemath.paraxial.thin_lens(0);
%! assert(err.status == 257 && err.position == 0 && strcmp(err.field, 'focal_length'));
%! [result, err] = ricemath.paraxial.thin_lens(1);
%! assert(isstruct(result) && isempty(err));

%!test
%! % Given a slice length failure, when called in both forms, then numbers persist.
%! v = ones(65, 1);
%! e = struct('a', v, 'b', 0 * v, 'c', 0 * v, 'd', v);
%! [result, err] = ricemath.paraxial.system_matrix(e);
%! assert(isempty(result) && err.status == 513 && err.position == 1);
%! assert(err.set == 3 && err.expected == uint64(64) && err.found == uint64(65));
%! assert(strcmp(err.field, 'elements_len') && ~isfield(err, 'index'));
%! try
%!     ricemath.paraxial.system_matrix(e);
%!     error('test:missing_error', 'Expected an error');
%! catch fault
%!     assert(strcmp(fault.identifier, 'ricemath:paraxial:invalid_input'));
%! end
%! [result, err] = ricemath.paraxial.system_matrix(struct('a', [], 'b', [], 'c', [], 'd', []));
%! assert(result.a == 1 && isempty(err));

%!test
%! % Given a later broadcast failure, when using two outputs, then no partial result escapes.
%! [result, err] = ricemath.paraxial.thin_lens([1, 0]);
%! assert(isempty(result) && err.status == 257);
%! [result, err] = ricemath.paraxial.g_parameter(single([1; 2]), [0, 0.5]);
%! assert(isa(result, 'single') && isequal(size(result), [2, 2]) && isempty(err));

%!test
%! % Given single inputs, when either error form runs, then status and message persist.
%! [result, err] = ricemath.paraxial.thin_lens(single(0));
%! assert(isempty(result) && err.status == 257 && err.position == 0);
%! assert(strcmp(err.reason, 'must not be 0'));
%! try
%!     ricemath.paraxial.thin_lens(single(0));
%!     error('test:missing_error', 'Expected an error');
%! catch fault
%!     assert(strcmp(fault.identifier, 'ricemath:paraxial:invalid_input'));
%!     assert(strcmp(fault.message, err.message));
%! end

%!test
%! % Given signed zero, when broadcast through a wrapper, then its result bits persist.
%! for value = {-0.0, single(-0.0)}
%!     [result, err] = ricemath.paraxial.propagation(value{1});
%!     assert(isempty(err));
%!     assert(isequal(num2hex(result.b), num2hex(value{1})));
%! end
