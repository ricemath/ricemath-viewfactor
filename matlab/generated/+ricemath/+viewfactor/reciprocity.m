function varargout = reciprocity(f12, a1, a2)
% RECIPROCITY C library view factor binding.
% Usage: [out, err] = reciprocity(f12, a1, a2)
% Input f12: real array; dimensionless.
% Input a1: real array; area in the square of the length unit.
% Input a2: real array; area in the square of the length unit.
% Output: dimensionless array; broadcast shape; single if any input is single.
% Rectangle inputs: scalar structs with x0, x1, y0, y1 coordinate arrays.
% Errors: ricemath:viewfactor:<C kind name>, with C detail text.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_viewfactor_call('reciprocity', f12, a1, a2);
end
