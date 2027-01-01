function test_coverage()
    % TEST_COVERAGE Every public C function has a MATLAB binding or a stated exception.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Given the C header, every public function has a wrapper in +ricemath/+viewfactor.
%! header = fileread('capi/include/ricemath_viewfactor.h');
%! names = regexp(header, 'int32_t rm_viewfactor_(\w+)\(', 'tokens');
%! names = cellfun(@(x) x{1}, names, 'UniformOutput', false);
%! % Exceptions: error_kind and error_kind_name are C error helpers.
%! % MATLAB reports the kind in err.kind_name.
%! exceptions = {'error_kind', 'error_kind_name'};
%! folder = 'matlab/generated/+ricemath/+viewfactor';
%! checked = 0;
%! for k = 1:numel(names)
%!     name = names{k};
%!     if endsWith(name, '_f32') || any(strcmp(name, exceptions)), continue; end
%!     % The forms of this language come with its own task.
%!     if endsWith(name, '_ratio') && any(strcmp(name(1:end-6), names)), continue; end
%!     if endsWith(name, '_i64') && any(strcmp(name(1:end-4), names)), continue; end
%!     assert(exist(fullfile(folder, [name '.m']), 'file') == 2, ...
%!            sprintf('C function %s has no MATLAB wrapper', name));
%!     checked = checked + 1;
%! end
%! assert(checked > 40);
