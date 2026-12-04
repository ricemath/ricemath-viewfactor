function test_part1()
    % TEST_PART1 Gateway contract tests; execute with run_tests.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Expected bits come from one Rust fixture_results run, in the gate.
%! rows = strsplit(fileread(getenv('RICEMATH_VIEWFACTOR_RESULTS')), '\n');
%! names = {'parallel_rectangles', 'coaxial_disks', 'element_to_coaxial_disk'};
%! numbers = [1, 3, 22];
%! for k = 1:numel(names)
%!     for precision = {'f64', 'f32'}
%!         for j = 1:numel(rows)
%!             fields = strsplit(rows{j}, '\t');
%!             if numel(fields) ~= 8 || ~strcmp(fields{2}, precision{1}) ...
%!                     || str2double(fields{3}) ~= numbers(k) || ~strcmp(fields{7}, '0')
%!                 continue;
%!             end
%!             bits = strsplit(fields{5}, ',');
%!             args = cellfun(@(s) hex2num(s), bits, 'UniformOutput', false);
%!             expected = hex2num(fields{6});
%!             if strcmp(precision{1}, 'f32')
%!                 args = cellfun(@single, args, 'UniformOutput', false);
%!                 expected = single(expected);
%!             end
%!             actual = feval(['ricemath.viewfactor.' names{k}], args{:});
%!             assert(class(actual), class(expected));
%!             assert(typecast(actual, 'uint8'), typecast(expected, 'uint8'));
%!             break;
%!         end
%!         assert(j < numel(rows));
%!     end
%! end
%!test
%! actual = ricemath.viewfactor.coaxial_disks(single([1; 2]), [2, 3, 4], 3);
%! assert(size(actual), [2, 3]);
%! assert(isa(actual, 'single'));
%! for i = 1:2
%!     for j = 1:3
%!         assert(actual(i, j), ricemath.viewfactor.coaxial_disks(single(i), j + 1, 3));
%!     end
%! end
%! assert(size(ricemath.viewfactor.coaxial_disks(zeros(0, 3), 1, 1)), [0, 3]);
%!test
%! manifest = fileread('Cargo.toml');
%! version = regexp(manifest, 'version = "([^"]+)"', 'tokens', 'once');
%! assert(ricemath.viewfactor.version(), version{1});
%! [status, output] = system('python3 -I tools/matlab/gen_mex.py --list');
%! assert(status, 0);
%! names = strsplit(strtrim(output), '\n');
%! assert(sort(names(:)), sort(ricemath_viewfactor_mex('functions')));
%! for k = 1:numel(names)
%!     path = fullfile('matlab/generated/+ricemath/+viewfactor', [names{k} '.m']);
%!     assert(exist(path, 'file'), 2);
%! end
%!test
%! % Wrapper and gateway validation share the public error namespace.
%! rect = struct('x0', 0, 'x1', 1, 'y0', 0, 'y1', 1);
%! calls = {@() ricemath.viewfactor.coaxial_disks(-1, 1, 1), ...
%!          @() ricemath.viewfactor.coaxial_disks(ones(2, 2), ones(3, 1), 1), ...
%!          @() ricemath.viewfactor.shielded_plates_exchange(single(0.5), 0.5, 0.5, 1.00000001)};
%! for bad = {1, struct('x0', 0), repmat(rect, 1, 2)}
%!     calls{end + 1} = @() ricemath.viewfactor.parallel_rectangles_offset(bad{1}, rect, 1);
%! end
%! for k = 1:numel(calls)
%!     try
%!         calls{k}();
%!         error('test:missing_error', 'Expected invalid input');
%!     catch err
%!         assert(err.identifier, 'ricemath:viewfactor:invalid_input');
%!         assert(k ~= 1 || ~isempty(strfind(err.message, 'r1')));
%!     end
%! end
%! out = ricemath.viewfactor.shielded_plates_exchange(single(0.5), 0.5, 0.5, 4294967295);
%! assert(isa(out, 'single'));
