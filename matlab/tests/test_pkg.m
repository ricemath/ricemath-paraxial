function test_pkg(folder)
    % Test_pkg Install a binary package in an isolated Octave process.
    % Copyright (c) 2026 Kevin J. Rice

    root = fileparts(fileparts(fileparts(which('test_pkg'))));
    original_path = path();
    path_cleanup = onCleanup(@() path(original_path));
    addpath(fullfile(root, 'matlab', 'pkg'));
    [prefix, archprefix] = pkg('prefix');
    local_list = pkg('local_list');
    global_list = pkg('global_list');
    prefix_cleanup = onCleanup(@() pkg('prefix', prefix, archprefix));
    local_cleanup = onCleanup(@() pkg('local_list', local_list));
    global_cleanup = onCleanup(@() pkg('global_list', global_list));
    pkg('prefix', fullfile(folder, 'installed'), fullfile(folder, 'arch'));
    pkg('local_list', fullfile(folder, 'local-list'));
    pkg('global_list', fullfile(folder, 'global-list'));
    archive = build_pkg(fullfile(folder, 'build'), which('ricemath_paraxial_mex'));
    assert(exist(archive, 'file') == 2);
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
    clear global_cleanup local_cleanup prefix_cleanup path_cleanup;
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
