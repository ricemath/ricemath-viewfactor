function test_pkg(work, archive)
    % TEST_PKG Install and exercise the package in a separate Octave process.
    % Copyright (c) 2026 Kevin J. Rice
    assert(strcmp(getenv('XDG_CONFIG_HOME'), fullfile(work, 'config')));
    assert(strcmp(getenv('XDG_CACHE_HOME'), fullfile(work, 'cache')));
    assert(~isempty(strfind(pkg('local_list'), fullfile(work, 'config'))));
    pkg('prefix', fullfile(work, 'prefix'), fullfile(work, 'arch'));
    pkg('local_list', fullfile(work, 'octave_packages'));
    pkg('install', '-local', archive);
    pkg('load', 'ricemath-viewfactor');
    mex_path = which('ricemath_viewfactor_mex');
    assert(~isempty(mex_path) && ~isempty(strfind(mex_path, work)));
    assert(ricemath.viewfactor.coaxial_disks(1, 1, 1) > 0);
    assert(exist(fullfile(work, 'prefix'), 'dir') == 7);
    pkg('unload', 'ricemath-viewfactor');
    pkg('uninstall', '-local', 'ricemath-viewfactor');
    assert(isempty(pkg('list', 'ricemath-viewfactor')));
end

%!function pkg_cleanup(work)
%! if exist(work, 'dir') == 7
%!     confirm_recursive_rmdir(false, 'local');
%!     rmdir(work, 's');
%! end
%!endfunction

%!test
%! % Given build_pkg, installation uses temporary state without changing the caller.
%! root = fileparts(fileparts(fileparts(which('test_pkg'))));
%! old_path = path();
%! restore_path = onCleanup(@() path(old_path));
%! addpath(fullfile(root, 'matlab', 'pkg'));
%! work = tempname();
%! mkdir(work);
%! cleanup = onCleanup(@() pkg_cleanup(work));
%! [old_prefix, old_arch] = pkg('prefix');
%! old_list = pkg('local_list');
%! before_info = dir(root);
%! before = sort({before_info.name});
%! archive = build_pkg(fullfile(work, 'out'), which('ricemath_viewfactor_mex'));
%! assert(exist(archive, 'file') == 2);
%! assert(~isempty(strfind(archive, 'ricemath-viewfactor-0.1.1.tar.gz')));
%! % The child never restores pkg settings to the unwritable default list location.
%! quote = @(s) ['''' strrep(s, '''', '''''') ''''];
%! expression = sprintf('addpath(%s); test_pkg(%s, %s);', ...
%!                      quote(fullfile(root, 'matlab', 'tests')), quote(work), quote(archive));
%! shell_quote = @(s) ['''' strrep(s, '''', '''"''"''') ''''];
%! % Redirect defaults before startup, including pkg's configuration and cache writes.
%! command = ['XDG_CONFIG_HOME=' shell_quote(fullfile(work, 'config')) ...
%!            ' XDG_CACHE_HOME=' shell_quote(fullfile(work, 'cache')) ...
%!            ' octave --no-gui --no-window-system --norc --quiet --eval ' ...
%!            shell_quote(expression) ' 2>&1'];
%! [status, output] = system(command);
%! assert(status == 0, output);
%! [new_prefix, new_arch] = pkg('prefix');
%! assert(strcmp(new_prefix, old_prefix) && strcmp(new_arch, old_arch));
%! assert(strcmp(pkg('local_list'), old_list));
%! after_info = dir(root);
%! after = sort({after_info.name});
%! assert(isequal(before, after));
%! assert(exist(fullfile(root, 'ricemath-viewfactor-0.1.1'), 'dir') == 0);
