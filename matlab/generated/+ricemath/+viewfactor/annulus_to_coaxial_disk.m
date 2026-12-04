function varargout = annulus_to_coaxial_disk(r_inner, r_outer, r2, h)
% ANNULUS_TO_COAXIAL_DISK C library view factor binding.
% Usage: [out, err] = annulus_to_coaxial_disk(r_inner, r_outer, r2, h)
% Input r_inner: real array; lengths in one consistent unit.
% Input r_outer: real array; lengths in one consistent unit.
% Input r2: real array; lengths in one consistent unit.
% Input h: real array; lengths in one consistent unit.
% Output: dimensionless array; broadcast shape; single if any input is single.
% Rectangle inputs: scalar structs with x0, x1, y0, y1 coordinate arrays.
% Errors: ricemath:viewfactor:<C kind name>, with C detail text.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_viewfactor_call('annulus_to_coaxial_disk', r_inner, r_outer, r2, h);
end
