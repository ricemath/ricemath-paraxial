function test_modes()
    % Test_modes Replay rows of tests/data/modes.tsv through the five mode wrappers.
    % Copyright (c) 2026 Kevin J. Rice

    lines = strsplit(strtrim(fileread('tests/data/modes.tsv')), '\n');
    seen = {};
    count = 0;
    for k = 1:numel(lines)
        if isempty(lines{k}) || lines{k}(1) == '#'
            continue
        end
        cells = strsplit(lines{k}, '\t', 'collapsedelimiters', false);
        name = cells{1};
        values = cellfun(@str2double, strsplit(cells{2}, ';'), 'UniformOutput', false);
        call = str2func(['ricemath.paraxial.' name]);
        result = call(values{:});
        scale = str2double(cells{7});
        bound = 256 * eps * scale;
        assert(abs(real_part(result, name) - str2double(cells{3})) <= bound, ...
               'Real part differs: %s row %d', name, k);
        if ~isempty(strfind(name, '_amplitude'))
            assert(isstruct(result) && abs(result.im - str2double(cells{4})) <= bound, ...
                   'Imaginary part differs: %s row %d', name, k);
        end
        seen{end + 1} = name;
        count = count + 1;
    end
    assert(count >= 300, 'Too few mode rows');
    assert(numel(unique(seen)) == 5, 'Each of the five mode functions needs a row');
    fprintf('Octave modes replay: %d rows\n', count);
end

function value = real_part(result, name)
    % Real_part Return the real part of an amplitude struct or the intensity number.
    if ~isempty(strfind(name, '_amplitude'))
        value = result.re;
    else
        value = result;
    end
end

%!test
%! % Given the oracle rows, when replayed, then every part is within 256 eps scale.
%! test_modes();

%!test
%! % Given a negative waist, when called with two outputs, then an invalid_input error returns.
%! [~, err] = ricemath.paraxial.hermite_gauss_amplitude(0, 0, 0, 0, 0, -1, 1e-6, 1);
%! assert(strcmp(err.kind_name, 'invalid_input'));
