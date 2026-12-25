function failures = run_tests()
    % Run_tests Run the MATLAB/Octave binding tests and return the failure count.
    % Copyright (c) 2026 Kevin J. Rice

    failures = 0;
    files = dir(fullfile(fileparts(mfilename('fullpath')), 'test_*.m'));
    for k = 1:numel(files)
        [passed, total] = test(fullfile(files(k).folder, files(k).name), 'quiet');
        failures = failures + total - passed;
        if passed < total
            printf('FAILED %s: %d of %d tests passed\n', files(k).name, passed, total);
            % Rerun with verbose output so the log names the failing test and its message.
            test(fullfile(files(k).folder, files(k).name), 'verbose');
        end
    end
end
