function varargout = shielded_plates_exchange(e1, e2, e_shield, shields)
% SHIELDED_PLATES_EXCHANGE C library view factor binding.
% Usage: [out, err] = shielded_plates_exchange(e1, e2, e_shield, shields)
% Input e1: real array; dimensionless.
% Input e2: real array; dimensionless.
% Input e_shield: real array; dimensionless.
% Input shields: real array; integer count, 0 through 2^32-1.
% Output: dimensionless array; broadcast shape; single if any input is single.
% Rectangle inputs: scalar structs with x0, x1, y0, y1 coordinate arrays.
% Errors: ricemath:viewfactor:<C kind name>, with C detail text.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_viewfactor_call('shielded_plates_exchange', e1, e2, e_shield, shields);
end
