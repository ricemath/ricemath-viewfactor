function varargout = strip_to_cylinder(r, b1, b2, c)
% STRIP_TO_CYLINDER C library view factor binding.
% Usage: [out, err] = strip_to_cylinder(r, b1, b2, c)
% Input r: real array; lengths in one consistent unit.
% Input b1: real array; lengths in one consistent unit.
% Input b2: real array; lengths in one consistent unit.
% Input c: real array; lengths in one consistent unit.
% Output: dimensionless array; broadcast shape; single if any input is single.
% Rectangle inputs: scalar structs with x0, x1, y0, y1 coordinate arrays.
% Errors: ricemath:viewfactor:<C kind name>, with C detail text.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_viewfactor_call('strip_to_cylinder', r, b1, b2, c);
end
