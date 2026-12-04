function varargout = crossed_strings(crossed, uncrossed, w1)
% CROSSED_STRINGS C library view factor binding.
% Usage: [out, err] = crossed_strings(crossed, uncrossed, w1)
% Input crossed: real array; lengths in one consistent unit.
% Input uncrossed: real array; lengths in one consistent unit.
% Input w1: real array; lengths in one consistent unit.
% Output: dimensionless array; broadcast shape; single if any input is single.
% Rectangle inputs: scalar structs with x0, x1, y0, y1 coordinate arrays.
% Errors: ricemath:viewfactor:<C kind name>, with C detail text.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_viewfactor_call('crossed_strings', crossed, uncrossed, w1);
end
