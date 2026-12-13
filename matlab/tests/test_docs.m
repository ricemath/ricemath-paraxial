function test_docs(doc)
    % Test_docs Keep the documented example and exported API in sync.
    % Copyright (c) 2026 Kevin J. Rice

    root = fileparts(fileparts(fileparts(which('test_docs'))));
    if nargin == 0
        doc = fileread(fullfile(root, 'docs', 'matlab.md'));
    end
    check_sections(doc);
    check_examples(doc);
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
        assert(~isempty(strfind(doc, ['ricemath.paraxial.' names{k} '('])), ...
               'Missing documented function: %s', names{k});
    end
end

function check_sections(doc)
    % Check_sections Require a complete user section for every bound function.
    headings = {'## Install', '## Quick start', '## Functions', '## Errors', ...
                '## Number types', '## Accuracy', '## Release notes', '## Help', ...
                '## Technical notes'};
    previous = 0;
    for k = 1:numel(headings)
        position = strfind(doc, [headings{k} char(10)]);
        assert(isscalar(position) && position > previous, ...
               'Missing or misplaced heading: %s', headings{k});
        previous = position;
    end
    names = ricemath_paraxial_mex('functions');
    labels = {'In plain words', 'Call', 'Inputs', 'Result', 'Errors', 'Example', 'Method'};
    for k = 1:numel(names)
        pattern = ['### ' names{k} '\n([\s\S]*?)(?=\n##|$)'];
        section = regexp(doc, pattern, 'tokens', 'once');
        assert(~isempty(section), 'Missing function section: %s', names{k});
        for j = 1:numel(labels)
            assert(~isempty(strfind(section{1}, ['**' labels{j} ':**'])), ...
                   'Missing %s for %s', labels{j}, names{k});
        end
        assert(~isempty(strfind(section{1}, '```matlab')), ...
               'Missing example for %s', names{k});
        assert(~isempty(strfind(section{1}, ['ricemath.paraxial.' names{k} '('])), ...
               'Missing language call for %s', names{k});
        if ~strcmp(names{k}, 'version')
            assert(~isempty(strfind(section{1}, ...
                                    '| Name | Type and size | Unit | Meaning | Limits |')), ...
                   'Missing input table for %s', names{k});
        end
    end
    assert(~isempty(strfind(doc, '<!-- user-page -->')), 'Missing page check marker');
end

function check_examples(doc)
    % Check_examples Run every example after installation and compare exact printed text.
    start = strfind(doc, ['## Quick start' char(10)]);
    assert(isscalar(start), 'Missing Quick start');
    body = doc(start:end);
    code = regexp(body, '```matlab\n([\s\S]*?)```', 'tokens');
    pattern = ['```matlab\n([\s\S]*?)```\s*' ...
               '(?:<!--[^>]*-->\s*)?```text\n([\s\S]*?)```'];
    pairs = regexp(body, pattern, 'tokens');
    assert(numel(code) == numel(pairs), 'Every example needs a printed output block');
    for k = 1:numel(pairs)
        actual = run_example(pairs{k}{1});
        compare_output(actual, pairs{k}{2}, k);
    end
end

function compare_output(actual, expected, example)
    % Compare_output Identify the example and line that changed.
    want = strsplit(expected, '\n', 'collapsedelimiters', false);
    got = strsplit(actual, '\n', 'collapsedelimiters', false);
    assert(numel(want) == numel(got), ...
           'Document example %d output line count differs', example);
    for k = 1:numel(want)
        assert(strcmp(want{k}, got{k}), ...
               'Document example %d output differs at line %d: expected %s; got %s', ...
               example, k, want{k}, got{k});
    end
end

function actual = run_example(code)
    % Run_example Isolate variables so each example is a complete program.
    actual = evalc('eval(code)');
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
%!     assert(~isempty(strfind(fault.message, 'Document example 1 output differs at line 1:')), ...
%!            'Changed output did not report its line: %s', fault.message);
%! end

%!test
%! % Given a missing function detail, when checked, then the page is rejected.
%! root = fileparts(fileparts(fileparts(which('test_docs'))));
%! doc = fileread(fullfile(root, 'docs', 'matlab.md'));
%! doc = strrep(doc, '**Method:**', '**Removed:**');
%! try
%!     test_docs(doc);
%!     error('test:missing_error', 'Expected missing method to fail');
%! catch fault
%!     assert(~isempty(strfind(fault.message, 'Missing Method for')));
%! end

%!test
%! % Given an extra example without output, when checked, then the page is rejected.
%! root = fileparts(fileparts(fileparts(which('test_docs'))));
%! doc = fileread(fullfile(root, 'docs', 'matlab.md'));
%! doc = [doc char(10) '```matlab' char(10) 'disp(1);' char(10) '```' char(10)];
%! try
%!     test_docs(doc);
%!     error('test:missing_error', 'Expected unpaired example to fail');
%! catch fault
%!     assert(~isempty(strfind(fault.message, 'Every example needs')));
%! end
