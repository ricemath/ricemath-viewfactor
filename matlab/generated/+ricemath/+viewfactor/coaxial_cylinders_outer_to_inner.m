function varargout = coaxial_cylinders_outer_to_inner(r_inner, r_outer, l)
% COAXIAL_CYLINDERS_OUTER_TO_INNER C library view factor binding.
% Usage: [out, err] = coaxial_cylinders_outer_to_inner(r_inner, r_outer, l)
% Input r_inner: real array; lengths in one consistent unit.
% Input r_outer: real array; lengths in one consistent unit.
% Input l: real array; lengths in one consistent unit.
% Output: dimensionless array; broadcast shape; single if any input is single.
% Rectangle inputs: scalar structs with x0, x1, y0, y1 coordinate arrays.
% Errors: ricemath:viewfactor:<C kind name>, with C detail text.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_viewfactor_call('coaxial_cylinders_outer_to_inner', r_inner, r_outer, l);
end
