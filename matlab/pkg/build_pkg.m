function archive = build_pkg(out_dir, mex_file)
    % BUILD_PKG Build the Octave package tarball under out_dir; return its path.
    % Copyright (c) 2026 Kevin J. Rice
    here = fileparts(mfilename('fullpath'));
    root = fileparts(here);
    repo = fileparts(root);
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
    copyfile(fullfile(repo, 'LICENSE-MIT'), stage);
    copyfile(fullfile(repo, 'LICENSE-APACHE'), stage);
    write_copying(fullfile(stage, 'COPYING'), ...
                  fullfile(repo, 'LICENSE-MIT'), ...
                  fullfile(repo, 'LICENSE-APACHE'));
    write_index(fullfile(stage, 'INDEX'), repo);
    archive = fullfile(out_dir, [name '.tar.gz']);
    status = system(sprintf('tar -czf "%s" -C "%s" "%s"', archive, out_dir, name));
    if status ~= 0
        error('build_pkg:tar', 'tar failed');
    end
end

function write_copying(destination, mit_file, apache_file)
    % WRITE_COPYING Octave pkg install requires a file named COPYING.
    fid = fopen(destination, 'w');
    fprintf(fid, '%s\n%s', fileread(mit_file), fileread(apache_file));
    fclose(fid);
end

function write_index(index_file, repo)
    % WRITE_INDEX One category, with one line per tools/matlab/gen_mex.py --list name.
    script = fullfile(repo, 'tools', 'matlab', 'gen_mex.py');
    [status, output] = system(sprintf('python3 -I "%s" --list', script));
    if status ~= 0
        error('build_pkg:list', '--list failed');
    end
    names = strsplit(strtrim(output), '\n');
    fid = fopen(index_file, 'w');
    fprintf(fid, 'ricemath-viewfactor >> Radiation view factors\nViewfactor\n');
    fprintf(fid, '  ricemath.viewfactor.%s\n', names{:});
    fclose(fid);
end
