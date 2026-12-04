function varargout = perpendicular_rectangles(w, h, l)
% PERPENDICULAR_RECTANGLES C library view factor binding.
% Usage: [out, err] = perpendicular_rectangles(w, h, l)
% Input w: real array; lengths in one consistent unit.
% Input h: real array; lengths in one consistent unit.
% Input l: real array; lengths in one consistent unit.
% Output: dimensionless array; broadcast shape; single if any input is single.
% Rectangle inputs: scalar structs with x0, x1, y0, y1 coordinate arrays.
% Errors: ricemath:viewfactor:<C kind name>, with C detail text.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_viewfactor_call('perpendicular_rectangles', w, h, l);
end
