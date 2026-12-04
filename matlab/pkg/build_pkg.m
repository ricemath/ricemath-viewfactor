function archive = build_pkg(out_dir, mex_file)
    % BUILD_PKG Build the Octave package tarball under out_dir; return its path.
    % Copyright (c) 2026 Kevin J. Rice
    here = fileparts(mfilename('fullpath'));
    root = fileparts(here);
    text = fileread(fullfile(here, 'DESCRIPTION'));
    tokens = regexp(text, 'Version:\s*(\S+)', 'tokens', 'once');
    name = ['ricemath-viewfactor-' tokens{1}];
    stage = fullfile(out_dir, name);
    inst = fullfile(stage, 'inst');
    mkdir(inst);
    copyfile(fullfile(root, 'src', '*'), inst);
    copyfile(fullfile(root, 'generated', '+ricemath'), fullfile(inst, '+ricemath'));
    copyfile(mex_file, inst);
    copyfile(fullfile(here, 'DESCRIPTION'), stage);
    copyfile(fullfile(fileparts(root), 'LICENSE-MIT'), stage);
    copyfile(fullfile(fileparts(root), 'LICENSE-APACHE'), stage);
    write_index(fullfile(stage, 'INDEX'), fullfile(root, 'generated', '+ricemath', '+viewfactor'));
    archive = fullfile(out_dir, [name '.tar.gz']);
    status = system(sprintf('tar -czf "%s" -C "%s" "%s"', archive, out_dir, name));
    if status ~= 0
        error('build_pkg:tar', 'tar failed');
    end
end

function write_index(index_file, folder)
    files = dir(fullfile(folder, '*.m'));
    names = sort(regexprep({files.name}, '\.m$', ''));
    fid = fopen(index_file, 'w');
    fprintf(fid, 'ricemath-viewfactor>Radiation view factors\nViewfactor\n');
    fprintf(fid, '  ricemath.viewfactor.%s\n', names{:});
    fclose(fid);
end
