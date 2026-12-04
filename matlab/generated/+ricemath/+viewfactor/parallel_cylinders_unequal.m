function varargout = parallel_cylinders_unequal(r1, r2, d)
% PARALLEL_CYLINDERS_UNEQUAL C library view factor binding.
% Usage: [out, err] = parallel_cylinders_unequal(r1, r2, d)
% Input r1: real array; lengths in one consistent unit.
% Input r2: real array; lengths in one consistent unit.
% Input d: real array; lengths in one consistent unit.
% Output: dimensionless array; broadcast shape; single if any input is single.
% Rectangle inputs: scalar structs with x0, x1, y0, y1 coordinate arrays.
% Errors: ricemath:viewfactor:<C kind name>, with C detail text.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_viewfactor_call('parallel_cylinders_unequal', r1, r2, d);
end
