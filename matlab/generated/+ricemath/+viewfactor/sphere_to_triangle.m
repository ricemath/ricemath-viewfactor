function varargout = sphere_to_triangle(p0, p1, p2)
% SPHERE_TO_TRIANGLE C library vector binding.
% Usage: [out, err] = sphere_to_triangle(p0, p1, p2)
% Inputs: real dense vectors; single if any vector input is single.
% p0, p1, p2: three coordinates each; output: scalar view factor.
% Errors: ricemath:viewfactor:<C kind name>, with C detail text.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_viewfactor_call('sphere_to_triangle', p0, p1, p2);
end
