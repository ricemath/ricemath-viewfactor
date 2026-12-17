function varargout = cone_lateral_to_lateral(half_angle)
% CONE_LATERAL_TO_LATERAL C library view factor binding.
% Usage: [out, err] = cone_lateral_to_lateral(half_angle)
% Input half_angle: real array; lengths in one consistent unit.
% Output: dimensionless array; broadcast shape; single if any input is single.
% Rectangle inputs: scalar structs with x0, x1, y0, y1 coordinate arrays.
% Errors: ricemath:viewfactor:<C kind name>, with C detail text.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_viewfactor_call('cone_lateral_to_lateral', half_angle);
end
