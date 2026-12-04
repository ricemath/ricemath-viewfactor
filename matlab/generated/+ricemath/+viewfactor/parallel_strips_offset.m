function varargout = parallel_strips_offset(w1, w2, s, h)
% PARALLEL_STRIPS_OFFSET C library view factor binding.
% Usage: [out, err] = parallel_strips_offset(w1, w2, s, h)
% Input w1: real array; lengths in one consistent unit.
% Input w2: real array; lengths in one consistent unit.
% Input s: real array; lengths in one consistent unit.
% Input h: real array; lengths in one consistent unit.
% Output: dimensionless array; broadcast shape; single if any input is single.
% Rectangle inputs: scalar structs with x0, x1, y0, y1 coordinate arrays.
% Errors: ricemath:viewfactor:<C kind name>, with C detail text.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_viewfactor_call('parallel_strips_offset', w1, w2, s, h);
end
