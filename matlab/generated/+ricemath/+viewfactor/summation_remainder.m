function varargout = summation_remainder(known)
% SUMMATION_REMAINDER C library vector binding.
% Usage: [out, err] = summation_remainder(known)
% Inputs: real dense vectors; single if any vector input is single.
% known: row or column vector, possibly empty; output: scalar remainder.
% Errors: ricemath:viewfactor:<C kind name>, with C detail text.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_viewfactor_call('summation_remainder', known);
end
