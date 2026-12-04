function test_replay()
    % Test_replay Replay native transport rows through the public wrappers.
    % Copyright (c) 2026 Kevin J. Rice

    error('test:pending', 'Replay not implemented');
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
