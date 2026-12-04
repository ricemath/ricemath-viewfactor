function varargout = parallel_cylinders(r, d)
% PARALLEL_CYLINDERS C library view factor binding.
% Usage: [out, err] = parallel_cylinders(r, d)
% Input r: real array; lengths in one consistent unit.
% Input d: real array; lengths in one consistent unit.
% Output: dimensionless array; broadcast shape; single if any input is single.
% Rectangle inputs: scalar structs with x0, x1, y0, y1 coordinate arrays.
% Errors: ricemath:viewfactor:<C kind name>, with C detail text.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_viewfactor_call('parallel_cylinders', r, d);
end
