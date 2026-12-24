function test_uncertain()
    % TEST_UNCERTAIN Value and std_dev struct calls; execute with run_tests.
    % Copyright (c) 2026 Kevin J. Rice
end

%!function out = call_row(name, x, u)
%!    % Build the public call from the flat reference row and run it.
%!    args = cell(1, numel(x));
%!    for k = 1:numel(x)
%!        args{k} = struct('value', x(k), 'std_dev', u(k));
%!    end
%!    if ~isempty(strfind(name, 'rectangles_offset'))
%!        keys = {'x0', 'x1', 'y0', 'y1'};
%!        r1 = cell2struct(args(1:4), keys, 2);
%!        r2 = cell2struct(args(5:8), keys, 2);
%!        args = [{r1, r2}, args(9:end)];
%!    end
%!    if strcmp(name, 'shielded_plates_exchange')
%!        args{end + 1} = 2;
%!    end
%!    out = feval(['ricemath.viewfactor.' name], args{:});
%! end

%!test
%! % Scenario: plain calls do not change.
%! v = ricemath.viewfactor.cylinder_end_to_end(1, 2);
%! assert(isa(v, 'double') && isnumeric(v));
%! assert(ricemath.viewfactor.cylinder_end_to_end(single(1), 2), ...
%!        single(ricemath.viewfactor.cylinder_end_to_end(single(1), single(2))));
%! try
%!     ricemath.viewfactor.cylinder_end_to_end(-1, 2);
%!     assert(false);
%! catch e
%!     assert(e.identifier, 'ricemath:viewfactor:invalid_input');
%! end

%!test
%! % Scenario: structs agree with the reference, also for std_dev 0.
%! root = fileparts(fileparts(fileparts(which('test_uncertain'))));
%! file = fullfile(root, 'tests', 'data', 'uncertain_reference.tsv');
%! if exist(file, 'file') ~= 2
%!     return
%! end
%! rows = strsplit(fileread(file), "\n");
%! known = ricemath_viewfactor_mex('functions');
%! checked = 0;
%! for j = 2:numel(rows)
%!     f = strsplit(rows{j}, "\t");
%!     if numel(f) ~= 5 || ~any(strcmp(f{1}, known))
%!         continue
%!     end
%!     x = str2double(strsplit(f{2}, ','));
%!     u = str2double(strsplit(f{3}, ','));
%!     g = str2double(strsplit(f{4}, ','));
%!     want = str2double(f{5});
%!     for scale = [1, 0]
%!         r = call_row(f{1}, x, u * scale);
%!         assert(r.value, call_row(f{1}, x, zeros(size(u))).value);
%!         if scale == 1
%!             assert(abs(r.std_dev - want) <= 1e-9 * max(abs(want), 1e-3), f{1});
%!             assert(max(abs(r.gradient - g)) <= 1e-9 * max(max(abs(g)), 1e-3), f{1});
%!         else
%!             assert(r.std_dev, 0);
%!         end
%!     end
%!     checked = checked + 1;
%! end
%! assert(checked > 30);

%!test
%! % Scenario: structs mix with plain numbers; value has the plain bits.
%! r = ricemath.viewfactor.cylinder_end_to_end(struct('value', 1, 'std_dev', 0.01), 2);
%! plain = ricemath.viewfactor.cylinder_end_to_end(1, 2);
%! assert(typecast(r.value, 'uint8'), typecast(plain, 'uint8'));
%! assert(numel(r.gradient), 2);
%! assert(isstruct(r.unavailable));

%!test
%! % Scenario: unsupported input gives a clear error.
%! s = struct('value', 1, 'std_dev', 0.01);
%! try
%!     ricemath.viewfactor.cylinder_end_to_end([s, s], 2);
%!     assert(false);
%! catch e
%!     assert(~isempty(strfind(e.message, 'array of structs')));
%! end
%! for bad = [-1, Inf, NaN]
%!     try
%!         ricemath.viewfactor.cylinder_end_to_end(struct('value', 1, 'std_dev', bad), 2);
%!         assert(false);
%!     catch e
%!         assert(~isempty(strfind(e.message, 'std_dev')));
%!     end
%! end

%!test
%! % Scenario: near limit gives a result and a warning that names the input.
%! lastwarn('');
%! r = ricemath.viewfactor.cylinder_end_to_end(struct('value', 1, 'std_dev', 0.6), 2);
%! [msg, id] = lastwarn();
%! assert(~isempty(strfind(id, 'viewfactor')) && ~isempty(strfind(id, 'near_limit')));
%! assert(~isempty(strfind(msg, 'at input')));
%! assert(isfinite(r.std_dev));

%!test
%! % Scenario: page shows the plain call first.
%! root = fileparts(fileparts(fileparts(which('test_uncertain'))));
%! doc = fileread(fullfile(root, 'docs', 'matlab.md'));
%! heading = '## Numbers with an uncertainty';
%! assert(numel(strfind(doc, heading)), 1);
%! before = lower(doc(1:strfind(doc, heading) - 1));
%! assert(isempty(strfind(before, 'uncertain')));
%! assert(isempty(strfind(before, 'std_dev')));
%! after = doc(strfind(doc, heading):end);
%! assert(~isempty(strfind(after, 'side by side')));
%! assert(~isempty(strfind(after, 'Plain calls do not change')));
%! assert(~isempty(strfind(after, 'The inputs count as independent')));
%! assert(~isempty(strfind(after, 'cannot recognize it')));
