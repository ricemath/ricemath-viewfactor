function failures = run_tests()
    % RUN_TESTS Run every Octave test file and return the failure count.
    % Copyright (c) 2026 Kevin J. Rice
    failures = 0;
    files = dir(fullfile(fileparts(mfilename('fullpath')), 'test_*.m'));
    for k = 1:numel(files)
        [passed, total] = test(fullfile(files(k).folder, files(k).name), 'quiet');
        failures = failures + total - passed + (total == 0);
        if passed < total
            % Name the failing file in the log, then rerun it verbosely for the messages.
            fprintf('OCTAVE TEST FAILED: %s: %d of %d passed\n', files(k).name, passed, total);
            test(fullfile(files(k).folder, files(k).name), 'verbose');
        end
    end
end
