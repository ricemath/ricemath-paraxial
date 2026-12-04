function test_pkg()
    % Test_pkg Install a binary package without modifying the checkout or user setup.
    % Copyright (c) 2026 Kevin J. Rice

end

%!test
%! % Given a built MEX, when packaged and locally installed, then the installed API works.
%! root = fileparts(fileparts(fileparts(which('test_pkg'))));
%! original_path = path();
%! path_cleanup = onCleanup(@() path(original_path));
%! addpath(fullfile(root, 'matlab', 'pkg'));
%! folder = tempname();
%! mkdir(folder);
%! folder_cleanup = onCleanup(@() rmdir(folder, 's'));
%! [prefix, archprefix] = pkg('prefix');
%! local_list = pkg('local_list');
%! global_list = pkg('global_list');
%! prefix_cleanup = onCleanup(@() pkg('prefix', prefix, archprefix));
%! local_cleanup = onCleanup(@() pkg('local_list', local_list));
%! global_cleanup = onCleanup(@() pkg('global_list', global_list));
%! pkg('prefix', fullfile(folder, 'installed'), fullfile(folder, 'arch'));
%! pkg('local_list', fullfile(folder, 'local-list'));
%! pkg('global_list', fullfile(folder, 'global-list'));
%! archive = build_pkg(fullfile(folder, 'build'), which('ricemath_paraxial_mex'));
%! assert(exist(archive, 'file') == 2);
%! pkg('install', '-local', archive);
%! uninstall_cleanup = onCleanup(@() pkg('uninstall', '-local', 'ricemath-paraxial'));
%! rmpath(fullfile(root, 'matlab', 'src'), fullfile(root, 'matlab', 'generated'), ...
%!         fileparts(which('ricemath_paraxial_mex')));
%! clear ricemath_paraxial_mex;
%! pkg('load', 'ricemath-paraxial');
%! unload_cleanup = onCleanup(@() pkg('unload', 'ricemath-paraxial'));
%! assert(strncmp(which('ricemath_paraxial_mex'), folder, length(folder)));
%! assert(strncmp(which('ricemath_paraxial_call'), folder, length(folder)));
%! result = ricemath.paraxial.propagation(2);
%! assert(isequal([result.a, result.b, result.c, result.d], [1, 2, 0, 1]));
%! assert(isa(ricemath.paraxial.g_parameter(single(1), 0.5), 'single'));
%! clear unload_cleanup uninstall_cleanup;
%! assert(isempty(pkg('list')));
%! clear global_cleanup local_cleanup prefix_cleanup folder_cleanup path_cleanup;
