function varargout = frustum_end_to_lateral(r_end, r_other, h)
% FRUSTUM_END_TO_LATERAL C library view factor binding.
% Usage: [out, err] = frustum_end_to_lateral(r_end, r_other, h)
% Input r_end: real array; lengths in one consistent unit.
% Input r_other: real array; lengths in one consistent unit.
% Input h: real array; lengths in one consistent unit.
% Output: dimensionless array; broadcast shape; single if any input is single.
% Rectangle inputs: scalar structs with x0, x1, y0, y1 coordinate arrays.
% Errors: ricemath:viewfactor:<C kind name>, with C detail text.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_viewfactor_call('frustum_end_to_lateral', r_end, r_other, h);
end
