function varargout = strips_common_edge(w1, w2, angle)
% STRIPS_COMMON_EDGE C library view factor binding.
% Usage: [out, err] = strips_common_edge(w1, w2, angle)
% Input w1: real array; lengths in one consistent unit.
% Input w2: real array; lengths in one consistent unit.
% Input angle: real array; radians.
% Output: dimensionless array; broadcast shape; single if any input is single.
% Rectangle inputs: scalar structs with x0, x1, y0, y1 coordinate arrays.
% Errors: ricemath:viewfactor:<C kind name>, with C detail text.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_viewfactor_call('strips_common_edge', w1, w2, angle);
end
