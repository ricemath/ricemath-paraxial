function test_docs()
    % Test_docs Keep the documented example and exported API in sync.
    % Copyright (c) 2026 Kevin J. Rice

end

%!test
%! % Given the document, when the example runs, then script and output match its blocks.
%! root = fileparts(fileparts(fileparts(which('test_docs'))));
%! doc = fileread(fullfile(root, 'docs', 'matlab.md'));
%! script = fullfile(root, 'matlab', 'examples', 'example.m');
%! code = regexp(doc, '```matlab\n([\s\S]*?)```', 'tokens');
%! assert(any(cellfun(@(block) strcmp(block{1}, fileread(script)), code)), ...
%!        'Document MATLAB block differs from matlab/examples/example.m');
%! marker = '<!-- expected output of matlab/examples/example.m -->';
%! expected = regexp(doc, [marker '\s*```text\n([\s\S]*?)```'], 'tokens', 'once');
%! assert(~isempty(expected), 'Missing example output block');
%! actual = evalc('eval(fileread(script))');
%! want = strsplit(expected{1}, '\n', 'collapsedelimiters', false);
%! got = strsplit(actual, '\n', 'collapsedelimiters', false);
%! assert(numel(want) == numel(got), 'Example output line count differs');
%! for k = 1:numel(want)
%!     assert(strcmp(want{k}, got{k}), 'Example output differs at line %d: expected %s; got %s', ...
%!            k, want{k}, got{k});
%! end
%! [status, listing] = system('python3 -I tools/matlab/gen_mex.py --list');
%! assert(status == 0);
%! names = strsplit(strtrim(listing), '\n');
%! for k = 1:numel(names)
%!     assert(~isempty(strfind(doc, ['`ricemath.paraxial.' names{k} '('])), ...
%!            'Missing documented function: %s', names{k});
%! end
