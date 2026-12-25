function test_polygon()
    % TEST_POLYGON Polygon view factors match the fixture rows and reject bad input.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Given each polygon fixture row, polygon_view_factor matches its reference within the row tolerance.
%! fid = fopen('tests/fixtures/polygon.tsv', 'r');
%! assert(fid > 0);
%! rows = 0;
%! while true
%!     line = fgetl(fid);
%!     if ~ischar(line), break; end
%!     if isempty(line) || line(1) == '#' || strncmp(line, 'function', 8), continue; end
%!     f = strsplit(line, "\t");
%!     a = reshape(str2double(strsplit(strtrim(f{4}), ' ')), 3, []);
%!     b = reshape(str2double(strsplit(strtrim(f{5}), ' ')), 3, []);
%!     out = ricemath.viewfactor.polygon_view_factor(a, b, 1e-8, 1e-10, 40, 2048);
%!     assert(abs(out(1) - str2double(f{6})) <= str2double(f{3}));
%!     rows = rows + 1;
%! end
%! fclose(fid);
%! assert(rows == 22);

%!test
%! % Given points that are not a 3-by-N matrix, polygon_view_factor reports invalid input.
%! try
%!     ricemath.viewfactor.polygon_view_factor(ones(2, 4), ones(3, 4), 1e-8, 1e-10, 40, 2048);
%!     error('test:missing_error', 'Expected invalid input');
%! catch err
%!     assert(err.identifier, 'ricemath:viewfactor:invalid_input');
%! end
