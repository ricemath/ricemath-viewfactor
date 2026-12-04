function varargout = annulus_to_coaxial_annulus(r1_inner, r1_outer, r2_inner, r2_outer, h)
% ANNULUS_TO_COAXIAL_ANNULUS C library view factor binding.
% Usage: [out, err] = annulus_to_coaxial_annulus(r1_inner, r1_outer, r2_inner, r2_outer, h)
% Input r1_inner: real array; lengths in one consistent unit.
% Input r1_outer: real array; lengths in one consistent unit.
% Input r2_inner: real array; lengths in one consistent unit.
% Input r2_outer: real array; lengths in one consistent unit.
% Input h: real array; lengths in one consistent unit.
% Output: dimensionless array; broadcast shape; single if any input is single.
% Rectangle inputs: scalar structs with x0, x1, y0, y1 coordinate arrays.
% Errors: ricemath:viewfactor:<C kind name>, with C detail text.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_viewfactor_call('annulus_to_coaxial_annulus', r1_inner, r1_outer, r2_inner, r2_outer, h);
end
