function test_pkg()
    % TEST_PKG Build the Octave package and install it in a temporary prefix; run with run_tests.
    % Copyright (c) 2026 Kevin J. Rice
end

%!function pkg_cleanup(work, old_prefix, old_arch, old_list)
%! % A missing local_list is created by pkg; the default config path is not writable.
%! pkg('prefix', old_prefix, old_arch);
%! if exist(old_list, 'file') == 2
%!     pkg('local_list', old_list);
%! end
%! if exist(work, 'dir') == 7
%!     confirm_recursive_rmdir(false, 'local');
%!     rmdir(work, 's');
%! end
%!endfunction

%!test
%! % Given build_pkg, the package installs and loads from a temporary prefix.
%! root = fileparts(fileparts(fileparts(which('test_pkg'))));
%! addpath(fullfile(root, 'matlab', 'pkg'));
%! work = tempname();
%! mkdir(work);
%! [old_prefix, old_arch] = pkg('prefix');
%! old_list = pkg('local_list');
%! cleanup = onCleanup(@() pkg_cleanup(work, old_prefix, old_arch, old_list));
%! before_info = dir(root);
%! before = sort({before_info.name});
%! archive = build_pkg(fullfile(work, 'out'), which('ricemath_viewfactor_mex'));
%! assert(exist(archive, 'file') == 2);
%! assert(~isempty(strfind(archive, 'ricemath-viewfactor-0.1.0.tar.gz')));
%! pkg('prefix', fullfile(work, 'prefix'), fullfile(work, 'arch'));
%! pkg('local_list', fullfile(work, 'octave_packages'));
%! pkg('install', '-local', archive);
%! pkg('load', 'ricemath-viewfactor');
%! mex_path = which('ricemath_viewfactor_mex');
%! assert(~isempty(mex_path) && ~isempty(strfind(mex_path, work)));
%! assert(ricemath.viewfactor.coaxial_disks(1, 1, 1) > 0);
%! assert(exist(fullfile(work, 'prefix'), 'dir') == 7);
%! pkg('unload', 'ricemath-viewfactor');
%! pkg('uninstall', 'ricemath-viewfactor');
%! after_info = dir(root);
%! after = sort({after_info.name});
%! assert(isequal(before, after));
%! assert(exist(fullfile(root, 'ricemath-viewfactor-0.1.0'), 'dir') == 0);
