function varargout = sphere_to_parallel_rectangle_offset(x0, x1, y0, y1, h)
% SPHERE_TO_PARALLEL_RECTANGLE_OFFSET C library view factor binding.
% Usage: [out, err] = sphere_to_parallel_rectangle_offset(x0, x1, y0, y1, h)
% Input x0: real array; lengths in one consistent unit.
% Input x1: real array; lengths in one consistent unit.
% Input y0: real array; lengths in one consistent unit.
% Input y1: real array; lengths in one consistent unit.
% Input h: real array; lengths in one consistent unit.
% Output: dimensionless array; broadcast shape; single if any input is single.
% Rectangle inputs: scalar structs with x0, x1, y0, y1 coordinate arrays.
% Errors: ricemath:viewfactor:<C kind name>, with C detail text.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_viewfactor_call('sphere_to_parallel_rectangle_offset', x0, x1, y0, y1, h);
end
