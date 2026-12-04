function varargout = element_to_perpendicular_rectangle_offset(d, y0, y1, z0, z1)
% ELEMENT_TO_PERPENDICULAR_RECTANGLE_OFFSET C library view factor binding.
% Usage: [out, err] = element_to_perpendicular_rectangle_offset(d, y0, y1, z0, z1)
% Input d: real array; lengths in one consistent unit.
% Input y0: real array; lengths in one consistent unit.
% Input y1: real array; lengths in one consistent unit.
% Input z0: real array; lengths in one consistent unit.
% Input z1: real array; lengths in one consistent unit.
% Output: dimensionless array; broadcast shape; single if any input is single.
% Rectangle inputs: scalar structs with x0, x1, y0, y1 coordinate arrays.
% Errors: ricemath:viewfactor:<C kind name>, with C detail text.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_viewfactor_call('element_to_perpendicular_rectangle_offset', d, y0, y1, z0, z1);
end
