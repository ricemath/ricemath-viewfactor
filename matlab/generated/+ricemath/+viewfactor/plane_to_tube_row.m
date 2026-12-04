function varargout = plane_to_tube_row(d, s)
% PLANE_TO_TUBE_ROW C library view factor binding.
% Usage: [out, err] = plane_to_tube_row(d, s)
% Input d: real array; lengths in one consistent unit.
% Input s: real array; lengths in one consistent unit.
% Output: dimensionless array; broadcast shape; single if any input is single.
% Rectangle inputs: scalar structs with x0, x1, y0, y1 coordinate arrays.
% Errors: ricemath:viewfactor:<C kind name>, with C detail text.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_viewfactor_call('plane_to_tube_row', d, s);
end
