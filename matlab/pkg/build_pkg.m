function archive = build_pkg(out_dir, mex_file)
    % Build_pkg Stage a host binary Octave package entirely inside out_dir.
    % Copyright (c) 2026 Kevin J. Rice

    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    assert(exist(mex_file, 'file') == 3 || exist(mex_file, 'file') == 2, ...
           'ricemath:package:missing_mex', 'MEX file does not exist: %s', mex_file);
    mex_file = canonicalize_file_name(mex_file);
    out_dir = make_absolute_filename(out_dir);
    ancestor = out_dir;
    while ~exist(ancestor, 'dir')
        ancestor = fileparts(ancestor);
    end
    ancestor = canonicalize_file_name(ancestor);
    assert(~strcmp(ancestor, root) && ...
           ~strncmp(ancestor, [root filesep()], length(root) + 1), ...
           'ricemath:package:output_in_tree', 'Choose an output directory outside the checkout');
    if ~exist(out_dir, 'dir')
        mkdir(out_dir);
    end
    out_dir = canonicalize_file_name(out_dir);
    description = fileread(fullfile(root, 'matlab', 'pkg', 'DESCRIPTION'));
    version = regexp(description, 'Version: ([^\n]+)', 'tokens', 'once');
    cargo = fileread(fullfile(root, 'Cargo.toml'));
    core_version = regexp(cargo, 'version = "([^"]+)"', 'tokens', 'once');
    assert(strcmp(version{1}, core_version{1}), ...
           'ricemath:package:version', 'DESCRIPTION version differs from Cargo.toml');
    name = ['ricemath-paraxial-' version{1}];
    stage = tempname(out_dir);
    mkdir(stage);
    cleanup = onCleanup(@() rmdir(stage, 's'));
    package = fullfile(stage, name);
    mkdir(package);
    inst = fullfile(package, 'inst');
    copyfile(fullfile(root, 'matlab', 'src'), inst);
    copyfile(fullfile(root, 'matlab', 'generated', '+ricemath'), fullfile(inst, '+ricemath'));
    copyfile(mex_file, inst);
    copyfile(fullfile(root, 'matlab', 'pkg', 'DESCRIPTION'), package);
    copyfile(fullfile(root, 'LICENSE-MIT'), fullfile(package, 'COPYING'));
    copyfile(fullfile(root, 'LICENSE-MIT'), package);
    copyfile(fullfile(root, 'LICENSE-APACHE'), package);
    command = ['python3 -I ' shell_quote(fullfile(root, 'tools', 'matlab', 'gen_mex.py')) ...
               ' --list'];
    [status, listing] = system(command);
    assert(status == 0, 'ricemath:package:list', 'Cannot list generated API');
    names = strsplit(strtrim(listing), '\n');
    index = fopen(fullfile(package, 'INDEX'), 'w');
    assert(index >= 0, 'ricemath:package:index', 'Cannot write INDEX');
    index_cleanup = onCleanup(@() fclose(index));
    fprintf(index, 'ricemath-paraxial >> RiceMath paraxial optics\nOptics\n');
    for k = 1:numel(names)
        fprintf(index, ' ricemath.paraxial.%s\n', names{k});
    end
    clear index_cleanup;
    archive = fullfile(out_dir, [name '.tar.gz']);
    tar(archive, {name}, stage);
end

function quoted = shell_quote(value)
    % Shell_quote Preserve literal paths in the POSIX generator command.
    quoted = ['''' strrep(value, '''', '''"''"''') ''''];
end
