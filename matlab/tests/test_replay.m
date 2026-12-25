function test_replay()
    % TEST_REPLAY Compare every native R line through a public wrapper.
    % Copyright (c) 2026 Kevin J. Rice
    path = getenv('RICEMATH_VIEWFACTOR_RESULTS');
    assert(~isempty(path), 'RICEMATH_VIEWFACTOR_RESULTS must name the native results file');
    source = fileread('wasm/src/lib.rs');
    table = regexp(source, 'FUNCTION_NAMES[^=]*=\s*\[([^;]+)\];', 'tokens', 'once');
    names = regexp(table{1}, 'c"([^"]+)"', 'tokens');
    names = cellfun(@(x) x{1}, names, 'UniformOutput', false);
    % The polygon function has no native R line; test_polygon.m replays its fixture rows.
    names = names(~strcmp(names, 'polygon_view_factor'));
    lines = strsplit(strtrim(fileread(path)), '\n');
    native = ricemath_viewfactor_mex('functions');
    native = native(~strcmp(native, 'polygon_view_factor'));
    assert(sort(names(:)), sort(native(:)));
    seen = false(size(names));
    counts = [0, 0];
    differences = {};
    ending = NaN;
    for k = 1:numel(lines)
        fields = strsplit(lines{k}, '\t');
        if strncmp(lines{k}, 'END ', 4)
            assert(isnan(ending) && k == numel(lines));
            ending = str2double(lines{k}(5:end));
            continue
        end
        assert(numel(fields) == 8 && strcmp(fields{1}, 'R'), 'Malformed R line %d', k);
        number = str2double(fields{3}) + 1;
        name = names{number};
        seen(number) = true;
        counts(1) = counts(1) + 1;
        try
            compare_row(name, fields);
        catch err
            counts(2) = counts(2) + 1;
            if numel(differences) < 10
                differences{end + 1} = sprintf('line %d %s %s: %s', ...
                                               k, fields{4}, name, err.message);
            end
        end
    end
    fprintf('MATLAB replay: %d rows, %d differences\n', counts);
    for k = 1:numel(differences)
        fprintf('%s\n', differences{k});
    end
    assert(ending == counts(1), 'END count differs from the R line count');
    % Every currently bound function must have a native reference row.
    assert(isempty(names(~seen)), 'A bound function has no native R line');
    assert(counts(2) == 0, 'MATLAB replay differences');
end

function values = decode(text)
    % DECODE A dash is an absent list, never hexadecimal.
    values = [];
    if ~strcmp(text, '-')
        values = cellfun(@hex2num, strsplit(text, ','));
    end
end

function compare_row(name, fields)
    % COMPARE_ROW Status, result bits including NaNs, and the core detail field.
    values = decode(fields{5});
    expected = decode(fields{6});
    if strcmp(fields{2}, 'f32')
        values = single(values);
        expected = single(expected);
    else
        assert(strcmp(fields{2}, 'f64'));
    end
    args = arguments_for(name, values);
    [actual, err] = feval(['ricemath.viewfactor.' name], args{:});
    status = 0;
    field = '-';
    if ~isempty(err)
        status = err.status;
        if ~isempty(err.field)
            field = err.field;
        end
    end
    assert(field, fields{8});
    if status == 0
        assert(class(actual), class(expected));
        assert(typecast(actual(:), 'uint8'), typecast(expected(:), 'uint8'));
    else
        assert(isempty(actual) && isempty(expected));
    end
    assert(status, str2double(fields{7}));
end

function args = arguments_for(name, values)
    % ARGUMENTS_FOR Restore the public rectangle, slice and buffer signatures.
    args = num2cell(values);
    switch name
        case {'parallel_rectangles_offset', 'perpendicular_rectangles_offset'}
            rect = @(v) struct('x0', v(1), 'x1', v(2), 'y0', v(3), 'y1', v(4));
            args = [{rect(values(1:4)), rect(values(5:8))}, args(9:end)];
        case 'summation_remainder'
            args = {values};
        case 'sphere_to_triangle'
            args = {values(1:3), values(4:6), values(7:9)};
        case 'gray_enclosure_heat_flows'
            n = double(values(1));
            args = {n, values(2:1 + n * n), values(2 + n * n:1 + n * n + n), ...
                    values(2 + n * n + n:1 + n * n + 2 * n), values(2 + n * n + 2 * n:end)};
    end
end

%!test
%! % Given the native results, every row preserves status, bits and field.
%! test_replay();

%!test
%! % Given no results path, replay fails with the environment variable's name.
%! previous = getenv('RICEMATH_VIEWFACTOR_RESULTS');
%! unwind_protect
%!     setenv('RICEMATH_VIEWFACTOR_RESULTS', '');
%!     try
%!         test_replay();
%!         error('test:missing_error', 'Expected a missing-path error');
%!     catch err
%!         assert(~isempty(strfind(err.message, 'RICEMATH_VIEWFACTOR_RESULTS')));
%!     end
%! unwind_protect_cleanup
%!     setenv('RICEMATH_VIEWFACTOR_RESULTS', previous);
%! end_unwind_protect
