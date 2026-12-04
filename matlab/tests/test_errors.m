function test_errors()
    % TEST_ERRORS Both output forms preserve C errors and Rust Display text.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Given each fixture error kind, both forms expose the same detail and message.
%! calls = {@() ricemath.viewfactor.coaxial_disks(-1, 1, 1), ...
%!          @() ricemath.viewfactor.summation_remainder([1, 1])};
%! kinds = {'invalid_input', 'no_value'};
%! messages = {'invalid input r1: must be at least 0', ...
%!             'no value: the known view factors sum to more than 1'};
%! for k = 1:numel(calls)
%!     [out, err] = calls{k}();
%!     assert(isempty(out));
%!     assert(err.kind_name, kinds{k});
%!     assert(bitand(err.status, 255), k);
%!     assert(err.code, err.status);
%!     assert(err.set, 0);
%!     assert(err.message, messages{k});
%!     assert(~any(isfield(err, {'expected', 'found', 'index', ...
%!                                'expected_value', 'found_value'})));
%!     try
%!         calls{k}();
%!         error('test:missing_error', 'Expected a C error');
%!     catch thrown
%!         assert(thrown.identifier, ['ricemath:viewfactor:' kinds{k}]);
%!         assert(thrown.message, err.message);
%!     end
%! end
%! assert(err.field, '');
%! [out, err] = ricemath.viewfactor.coaxial_disks(1, 1, 1);
%! assert(~isempty(out) && isempty(err));

%!test
%! % Given a broadcast failure, no partial output survives the first C error.
%! [out, err] = ricemath.viewfactor.coaxial_disks([1, -1], 1, 1);
%! assert(isempty(out));
%! assert(err.status, 257);
%! assert(err.field, 'r1');
%! assert(err.reason, 'must be at least 0');
%! [out, clean] = ricemath.viewfactor.summation_remainder([]);
%! assert(out, 1);
%! assert(isempty(clean));

%!test
%! % Given either precision, one-output assignment throws and two outputs retain details.
%! for convert = {@double, @single}
%!     bad = convert{1}(-1);
%!     [out, err] = ricemath.viewfactor.coaxial_disks(bad, 1, 1);
%!     assert(isempty(out));
%!     assert(err.field, 'r1');
%!     assert(err.reason, 'must be at least 0');
%!     try
%!         out = ricemath.viewfactor.coaxial_disks(bad, 1, 1);
%!         error('test:missing_error', 'Expected invalid input');
%!     catch thrown
%!         assert(thrown.identifier, 'ricemath:viewfactor:invalid_input');
%!         assert(thrown.message, err.message);
%!     end
%! end
