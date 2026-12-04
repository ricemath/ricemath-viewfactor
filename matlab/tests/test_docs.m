function test_docs()
    % TEST_DOCS The document matches the example script and its output; run with run_tests.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Given the document, the matlab block equals the script and the text block equals its output.
%! root = fileparts(fileparts(fileparts(which('test_docs'))));
%! doc = fileread(fullfile(root, 'docs', 'matlab.md'));
%! script_file = fullfile(root, 'matlab', 'examples', 'example.m');
%! old_path = path();
%! restore_path = onCleanup(@() path(old_path));
%! addpath(fullfile(root, 'matlab', 'src'), fullfile(root, 'matlab', 'generated'), ...
%!         fileparts(which('ricemath_viewfactor_mex')));
%! section = doc(strfind(doc, '## Example'):end);
%! block = regexp(section, '```matlab\n(.*?)```', 'tokens', 'once', 'dotall');
%! assert(~isempty(block), 'docs/matlab.md has no matlab block in Example');
%! assert(block{1}, fileread(script_file));
%! marker = '<!-- expected output of matlab/examples/example.m -->';
%! assert(numel(strfind(doc, marker)) == 1, 'marker must occur once');
%! after = doc(strfind(doc, marker) + numel(marker):end);
%! expected = regexp(after, '```text\n(.*?)```', 'tokens', 'once', 'dotall');
%! assert(~isempty(expected), 'no text block after the marker');
%! actual = evalc(sprintf('run(''%s'')', script_file));
%! want_lines = strsplit(strtrim(expected{1}), '\n');
%! got_lines = strsplit(strtrim(actual), '\n');
%! for k = 1:min(numel(want_lines), numel(got_lines))
%!     assert(strcmp(want_lines{k}, got_lines{k}), ...
%!            sprintf('output line %d differs: document "%s", example "%s"', ...
%!                    k, want_lines{k}, got_lines{k}));
%! end
%! assert(numel(want_lines), numel(got_lines), 'output line count differs');

%!test
%! % Given the generated functions, the document names every one with its C export.
%! root = fileparts(fileparts(fileparts(which('test_docs'))));
%! doc = fileread(fullfile(root, 'docs', 'matlab.md'));
%! files = dir(fullfile(root, 'matlab', 'generated', '+ricemath', '+viewfactor', '*.m'));
%! names = regexprep({files.name}, '\.m$', '');
%! names = names(~strcmp(names, 'version'));
%! assert(numel(names) > 40);
%! for k = 1:numel(names)
%!     assert(~isempty(strfind(doc, ['`' names{k} '`'])), ['document lacks ' names{k}]);
%!     assert(~isempty(strfind(doc, ['`rm_viewfactor_' names{k} '`'])), ...
%!            ['document lacks the C export of ' names{k}]);
%! end
