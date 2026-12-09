function test_pkg(folder)
    % Test_pkg Install a binary package in an isolated Octave process.
    % Copyright (c) 2026 Kevin J. Rice

    root = fileparts(fileparts(fileparts(which('test_pkg'))));
    original_path = path();
    path_cleanup = onCleanup(@() path(original_path));
    addpath(fullfile(root, 'matlab', 'pkg'));
    pkg('prefix', fullfile(folder, 'installed'), fullfile(folder, 'arch'));
    pkg('local_list', fullfile(folder, 'local-list'));
    pkg('global_list', fullfile(folder, 'global-list'));
    archive = build_pkg(fullfile(folder, 'build'), which('ricemath_paraxial_mex'));
    assert(exist(archive, 'file') == 2);
    assert(isempty(dir(fullfile(folder, 'build', 'oct-*'))));
    unpacked = fullfile(folder, 'unpacked');
    untar(archive, unpacked);
    package = fullfile(unpacked, 'ricemath-paraxial-0.1.1');
    for name = {'LICENSE-MIT', 'LICENSE-APACHE'}
        assert(strcmp(fileread(fullfile(package, name{1})), ...
                      fileread(fullfile(root, name{1}))));
    end
    index = fileread(fullfile(package, 'INDEX'));
    for name = ricemath_paraxial_mex('functions')(:)'
        assert(~isempty(strfind(index, [' ricemath.paraxial.' name{1}])));
    end
    pkg('install', '-local', archive);
    uninstall_cleanup = onCleanup(@() pkg('uninstall', '-local', 'ricemath-paraxial'));
    rmpath(fullfile(root, 'matlab', 'src'), fullfile(root, 'matlab', 'generated'), ...
           fileparts(which('ricemath_paraxial_mex')));
    clear ricemath_paraxial_mex;
    pkg('load', 'ricemath-paraxial');
    unload_cleanup = onCleanup(@() pkg('unload', 'ricemath-paraxial'));
    assert(strncmp(which('ricemath_paraxial_mex'), folder, length(folder)));
    assert(strncmp(which('ricemath_paraxial_call'), folder, length(folder)));
    result = ricemath.paraxial.propagation(2);
    assert(isequal([result.a, result.b, result.c, result.d], [1, 2, 0, 1]));
    assert(isa(ricemath.paraxial.g_parameter(single(1), 0.5), 'single'));
    clear unload_cleanup uninstall_cleanup;
    assert(isempty(pkg('list')));
    clear path_cleanup;
end

%!test
%! % Given a built MEX, when installed in a temporary prefix, then its API works.
%! folder = tempname();
%! mkdir(folder);
%! cleanup = onCleanup(@() rmdir(folder, 's'));
%! mkdir(fullfile(folder, 'config'));
%! root = fileparts(fileparts(fileparts(which('test_pkg'))));
%! quote = @(value) ['''' strrep(value, '''', '''"''"''') ''''];
%! expression = sprintf('addpath(%s, %s, %s, %s); test_pkg(%s)', ...
%!     quote(fullfile(root, 'matlab', 'tests')), quote(fullfile(root, 'matlab', 'src')), ...
%!     quote(fullfile(root, 'matlab', 'generated')), ...
%!     quote(fileparts(which('ricemath_paraxial_mex'))), quote(folder));
%! command = ['XDG_CONFIG_HOME=' quote(fullfile(folder, 'config')) ...
%!            ' octave --no-gui --no-window-system --norc --quiet --eval ' quote(expression)];
%! [status, output] = system(command);
%! assert(status == 0, 'Package subprocess failed: %s', output);

%!test
%! % Given an output directory in the checkout, when built, then no directory is created.
%! root = fileparts(fileparts(fileparts(which('test_pkg'))));
%! original_path = path();
%! cleanup = onCleanup(@() path(original_path));
%! addpath(fullfile(root, 'matlab', 'pkg'));
%! output = fullfile(root, 'matlab', 'pkg', 'rejected-output');
%! assert(~exist(output, 'dir'));
%! try
%!     build_pkg(output, which('ricemath_paraxial_mex'));
%!     error('test:missing_error', 'Expected checkout output to fail');
%! catch fault
%!     assert(strcmp(fault.identifier, 'ricemath:package:output_in_tree'));
%! end
%! assert(~exist(output, 'dir'));
