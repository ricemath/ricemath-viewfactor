function varargout = polygon_view_factor(a, b, flat_tol, rel_tol, max_depth, max_leaves)
% POLYGON_VIEW_FACTOR C library polygon binding.
% Usage: [out, err] = polygon_view_factor(a, b, flat_tol, rel_tol, max_depth, max_leaves)
% Input a, b: real double 3-by-N point lists (x, y, z in one length unit).
% Input flat_tol, rel_tol: double scalars; max_depth, max_leaves: uint32 scalars.
% Output: 5-by-1 double [f_ab; f_ba; area_a; area_b; error_estimate].
% Errors: ricemath:viewfactor:<C kind name>, with C detail text.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_viewfactor_call('polygon_view_factor', a, b, flat_tol, rel_tol, max_depth, max_leaves);
end
