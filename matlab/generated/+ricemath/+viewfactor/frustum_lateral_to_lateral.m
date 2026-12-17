function varargout = frustum_lateral_to_lateral(r1, r2, h)
% FRUSTUM_LATERAL_TO_LATERAL C library view factor binding.
% Usage: [out, err] = frustum_lateral_to_lateral(r1, r2, h)
% Input r1: real array; lengths in one consistent unit.
% Input r2: real array; lengths in one consistent unit.
% Input h: real array; lengths in one consistent unit.
% Output: dimensionless array; broadcast shape; single if any input is single.
% Rectangle inputs: scalar structs with x0, x1, y0, y1 coordinate arrays.
% Errors: ricemath:viewfactor:<C kind name>, with C detail text.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_viewfactor_call('frustum_lateral_to_lateral', r1, r2, h);
end
