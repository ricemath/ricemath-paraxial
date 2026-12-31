function test_shapes()
    % Test_shapes Test slice wrappers: bits, empty slices, length limit, missing exports.
    % Copyright (c) 2026 Kevin J. Rice

end

%!test
%! % Given a propagation(2) then thin_lens(4) system, when multiplied, then the
%! % bits are those of the Rust system_matrix: a=1, b=2, c=-0.25, d=0.5 (all
%! % exact in binary, so any correct run of the Rust function gives these bits).
%! e = struct('a', [1; 1], 'b', [2; 0], 'c', [0; -0.25], 'd', [1; 1]);
%! m = ricemath.paraxial.system_matrix(e);
%! got = [m.a, m.b, m.c, m.d];
%! assert(isequal(typecast(got, 'uint64'), typecast([1, 2, -0.25, 0.5], 'uint64')));
%! s = ricemath.paraxial.system_matrix(structfun(@single, e, 'UniformOutput', false));
%! assert(isa(s.a, 'single') && s.d == single(0.5));
%!test
%! % Given an empty slice, when multiplied, then the identity returns.
%! e = struct('a', [], 'b', [], 'c', [], 'd', []);
%! m = ricemath.paraxial.system_matrix(e);
%! assert(isequal([m.a, m.b, m.c, m.d], [1, 0, 0, 1]));
%!test
%! % Given 65 elements, when multiplied, then the length limit error is thrown.
%! v = ones(65, 1);
%! e = struct('a', v, 'b', 0 * v, 'c', 0 * v, 'd', v);
%! try
%!     ricemath.paraxial.system_matrix(e);
%!     error('test:missing_error', 'Expected an error');
%! catch fault
%!     assert(strcmp(fault.identifier, 'ricemath:paraxial:invalid_input'));
%!     assert(~isempty(strfind(fault.message, 'elements_len')));
%! end
%!test
%! % Given fields of different lengths, when called, then invalid_input is thrown.
%! try
%!     ricemath.paraxial.system_matrix(struct('a', 1, 'b', [], 'c', 0, 'd', 1));
%!     error('test:missing_error', 'Expected an error');
%! catch fault
%!     assert(strcmp(fault.identifier, 'ricemath:paraxial:invalid_input'));
%! end
%!test
%! % Given the C header, when exports are checked, then each C function has a MATLAB wrapper
%! % and the generator skip list is empty.
%! header = fileread('capi/include/ricemath_paraxial.h');
%! names = regexp(header, 'int32_t rm_paraxial_([a-z_0-9]+)\(', 'tokens');
%! missing = {};
%! for k = 1:numel(names)
%!     name = names{k}{1};
%!     % The forms of this language come with its own task.
%!     if isempty(regexp(name, '_(f32|ratio|i64)$', 'once')) && ~strcmp(name, 'error_kind') && ...
%!             isempty(which(['ricemath.paraxial.' name]))
%!         missing{end + 1} = name;
%!     end
%! end
%! assert(isempty(missing), 'No MATLAB wrapper for: %s', strjoin(missing, ', '));
%! [status, listing] = system('python3 -I tools/matlab/gen_mex.py --list-skipped');
%! assert(status == 0 && isempty(strtrim(listing)));
