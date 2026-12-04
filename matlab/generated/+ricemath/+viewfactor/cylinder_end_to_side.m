function varargout = cylinder_end_to_side(r, h)
% CYLINDER_END_TO_SIDE C library view factor binding.
% Usage: [out, err] = cylinder_end_to_side(r, h)
% Input r: real array; lengths in one consistent unit.
% Input h: real array; lengths in one consistent unit.
% Output: dimensionless array; broadcast shape; single if any input is single.
% Rectangle inputs: scalar structs with x0, x1, y0, y1 coordinate arrays.
% Errors: ricemath:viewfactor:<C kind name>, with C detail text.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_viewfactor_call('cylinder_end_to_side', r, h);
end
