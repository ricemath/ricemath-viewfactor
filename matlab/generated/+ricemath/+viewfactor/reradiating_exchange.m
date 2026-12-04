function varargout = reradiating_exchange(e1, e2, a1, a2, f12)
% RERADIATING_EXCHANGE C library view factor binding.
% Usage: [out, err] = reradiating_exchange(e1, e2, a1, a2, f12)
% Input e1: real array; dimensionless.
% Input e2: real array; dimensionless.
% Input a1: real array; lengths in one consistent unit.
% Input a2: real array; lengths in one consistent unit.
% Input f12: real array; dimensionless.
% Output: dimensionless array; broadcast shape; single if any input is single.
% Rectangle inputs: scalar structs with x0, x1, y0, y1 coordinate arrays.
% Errors: ricemath:viewfactor:<C kind name>, with C detail text.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_viewfactor_call('reradiating_exchange', e1, e2, a1, a2, f12);
end
