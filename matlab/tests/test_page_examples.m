function test_page_examples(doc)
    % Test_page_examples Run each marked example of docs/matlab.md and compare its output.
    % Copyright (c) 2026 Kevin J. Rice

    root = fileparts(fileparts(fileparts(which('test_page_examples'))));
    if nargin == 0
        doc = fileread(fullfile(root, 'docs', 'matlab.md'));
    end
    pairs = regexp(doc, '<!-- example -->\n```matlab\n([\s\S]*?)```\n```text\n([\s\S]*?)```', ...
                   'tokens');
    assert(numel(pairs) >= 36, 'The page has too few marked examples: %d', numel(pairs));
    for example_number = 1:numel(pairs)
        % The loop variable has a long name: an example can use k or r for itself.
        example_code = pairs{example_number}{1};
        example_want = pairs{example_number}{2};
        example_got = evalc(example_code);
        assert(strcmp(example_got, example_want), ...
               'Example %d differs. Expected: %s Got: %s', example_number, ...
               example_want, example_got);
    end
end

%!test
%! % Given the page, when each marked example runs, then its output equals the block after it.
%! test_page_examples();

%!test
%! % Given one changed output, when checked, then the test fails.
%! root = fileparts(fileparts(fileparts(which('test_page_examples'))));
%! doc = fileread(fullfile(root, 'docs', 'matlab.md'));
%! doc = strrep(doc, 'char', 'double');
%! try
%!     test_page_examples(doc);
%!     error('test:missing_error', 'Expected a changed output to fail');
%! catch fault
%!     assert(~isempty(strfind(fault.message, 'differs')), fault.message);
%! end
