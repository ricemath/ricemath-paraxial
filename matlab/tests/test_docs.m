function test_docs(doc)
    % Test_docs Keep the documented example and exported API in sync.
    % Copyright (c) 2026 Kevin J. Rice

    root = fileparts(fileparts(fileparts(which('test_docs'))));
    if nargin == 0
        doc = fileread(fullfile(root, 'docs', 'matlab.md'));
    end
    script = fullfile(root, 'matlab', 'examples', 'example.m');
    code = regexp(doc, '```matlab\n([\s\S]*?)```', 'tokens');
    assert(any(cellfun(@(block) strcmp(block{1}, fileread(script)), code)), ...
           'Document MATLAB block differs from matlab/examples/example.m');
    marker = '<!-- expected output of matlab/examples/example.m -->';
    expected = regexp(doc, [marker '\s*```text\n([\s\S]*?)```'], 'tokens', 'once');
    assert(~isempty(expected), 'Missing example output block');
    actual = evalc('eval(fileread(script))');
    want = strsplit(expected{1}, '\n', 'collapsedelimiters', false);
    got = strsplit(actual, '\n', 'collapsedelimiters', false);
    assert(numel(want) == numel(got), 'Example output line count differs');
    for k = 1:numel(want)
        assert(strcmp(want{k}, got{k}), ...
               'Example output differs at line %d: expected %s; got %s', ...
               k, want{k}, got{k});
    end
    [status, listing] = system('python3 -I tools/matlab/gen_mex.py --list');
    assert(status == 0);
    names = strsplit(strtrim(listing), '\n');
    for k = 1:numel(names)
        assert(~isempty(strfind(doc, ['`ricemath.paraxial.' names{k} '('])), ...
               'Missing documented function: %s', names{k});
    end
end

%!test
%! % Given the document, when the example runs, then script and output match its blocks.
%! test_docs();

%!test
%! % Given one changed output line, when checked, then the failure names that line.
%! root = fileparts(fileparts(fileparts(which('test_docs'))));
%! doc = fileread(fullfile(root, 'docs', 'matlab.md'));
%! marker = '<!-- expected output of matlab/examples/example.m -->';
%! position = strfind(doc, marker);
%! doc = [doc(1:position - 1), strrep(doc(position:end), 'Lens C:', 'Changed C:')];
%! try
%!     test_docs(doc);
%!     error('test:missing_error', 'Expected changed output to fail');
%! catch fault
%!     assert(~isempty(strfind(fault.message, 'Example output differs at line 1:')), ...
%!            'Changed output did not report its line: %s', fault.message);
%! end
