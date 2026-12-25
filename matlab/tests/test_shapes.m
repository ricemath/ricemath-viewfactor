function test_shapes()
    % TEST_SHAPES Slice and caller-buffer contract tests; execute with run_tests.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Expected bits come from one Rust fixture_results run made by the gate.
%! rows = strsplit(fileread(getenv('RICEMATH_VIEWFACTOR_RESULTS')), '\n');
%! for precision = {'f64', 'f32'}
%!     found = [false, false, false];
%!     for j = 1:numel(rows)
%!         fields = strsplit(rows{j}, '\t');
%!         if numel(fields) ~= 8 || ~strcmp(fields{2}, precision{1}) ...
%!                 || ~strcmp(fields{7}, '0')
%!             continue;
%!         end
%!         number = str2double(fields{3});
%!         if ~any(number == [25, 43, 40])
%!             continue;
%!         end
%!         values = [];
%!         if ~strcmp(fields{5}, '-')
%!             values = cellfun(@hex2num, strsplit(fields{5}, ','));
%!         end
%!         expected = cellfun(@hex2num, strsplit(fields{6}, ','));
%!         if strcmp(precision{1}, 'f32')
%!             values = single(values);
%!             expected = single(expected);
%!         end
%!         switch number
%!             case 25
%!                 actual = ricemath.viewfactor.summation_remainder(values);
%!                 found(1) = true;
%!             case 43
%!                 actual = ricemath.viewfactor.sphere_to_triangle( ...
%!                     values(1:3), values(4:6), values(7:9));
%!                 found(2) = true;
%!             case 40
%!                 n = double(values(1));
%!                 actual = ricemath.viewfactor.gray_enclosure_heat_flows( ...
%!                     n, values(2:1 + n*n), values(2 + n*n:1 + n*n + n), ...
%!                     values(2 + n*n + n:1 + n*n + 2*n), values(2 + n*n + 2*n:end));
%!                 assert(size(actual), [n, 1]);
%!                 found(3) = true;
%!         end
%!         assert(class(actual), class(expected));
%!         assert(typecast(actual(:), 'uint8'), typecast(expected(:), 'uint8'));
%!     end
%!     assert(all(found));
%! end
%!test
%! assert(ricemath.viewfactor.summation_remainder([]), 1);
%! assert(ricemath.viewfactor.summation_remainder(single(zeros(0, 1))), single(1));
%! assert(ricemath.viewfactor.summation_remainder([0.2; 0.3]), ...
%!        ricemath.viewfactor.summation_remainder([0.2, 0.3]));
%! q = ricemath.viewfactor.gray_enclosure_heat_flows(1, 1, 1, single(1), 300);
%! assert(isa(q, 'single'));
%! assert(q, single(0));
%!test
%! calls = {@() ricemath.viewfactor.summation_remainder(ones(2)), ...
%!          @() ricemath.viewfactor.summation_remainder(1i), ...
%!          @() ricemath.viewfactor.summation_remainder(sparse(1)), ...
%!          @() ricemath.viewfactor.gray_enclosure_heat_flows(2, [0, 1, 1], [1, 1], ...
%!                                                                       [1, 1], [2, 1]), ...
%!          @() ricemath.viewfactor.gray_enclosure_heat_flows(1, 1, [], 1, 1), ...
%!          @() ricemath.viewfactor.gray_enclosure_heat_flows(1, 1, 1, [], 1), ...
%!          @() ricemath.viewfactor.gray_enclosure_heat_flows(1, 1, 1, 1, []), ...
%!          @() ricemath.viewfactor.gray_enclosure_heat_flows(2, 1, 1, 1, 1), ...
%!          @() ricemath.viewfactor.gray_enclosure_heat_flows(0, [], [], [], []), ...
%!          @() ricemath.viewfactor.gray_enclosure_heat_flows(1.5, 1, 1, 1, 1), ...
%!          @() ricemath.viewfactor.sphere_to_triangle([1, 2], [1, 2, 3], [1, 2, 3]), ...
%!          @() ricemath_viewfactor_mex('summation_remainder', ones(2))};
%! for k = 1:numel(calls)
%!     try
%!         calls{k}();
%!         error('test:missing_error', 'Expected invalid input');
%!     catch err
%!         assert(err.identifier, 'ricemath:viewfactor:invalid_input');
%!     end
%! end

%!test
%! [status, skipped] = system('python3 -I tools/matlab/gen_mex.py --list-skipped');
%! assert(status, 0);
%! % polygon_view_factor takes flat point lists and tolerances; the MEX layer does not offer it yet.
%! assert(strtrim(skipped), 'polygon_view_factor');
%! for n = [NaN, Inf, -1, 1e100]
%!     try
%!         ricemath.viewfactor.gray_enclosure_heat_flows(n, 1, 1, 1, 1);
%!         error('test:missing_error', 'Expected invalid input');
%!     catch err
%!         assert(err.identifier, 'ricemath:viewfactor:invalid_input');
%!     end
%! end
%! try
%!     ricemath.viewfactor.summation_remainder([1, 1]);
%!     error('test:missing_error', 'Expected no value');
%! catch err
%!     assert(err.identifier, 'ricemath:viewfactor:no_value');
%! end
