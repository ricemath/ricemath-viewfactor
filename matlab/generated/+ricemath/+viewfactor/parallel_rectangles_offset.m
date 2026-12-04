function varargout = parallel_rectangles_offset(r1, r2, z)
% PARALLEL_RECTANGLES_OFFSET C library view factor binding.
% Usage: [out, err] = parallel_rectangles_offset(r1, r2, z)
% Input r1: real array; lengths in one consistent unit.
% Input r2: real array; lengths in one consistent unit.
% Input z: real array; lengths in one consistent unit.
% Output: dimensionless array; broadcast shape; single if any input is single.
% Rectangle inputs: scalar structs with x0, x1, y0, y1 coordinate arrays.
% Errors: ricemath:viewfactor:<C kind name>, with C detail text.
% Copyright (c) 2026 Kevin J. Rice
    if ~isstruct(r1) || ~isscalar(r1) ...
            || ~all(isfield(r1, {'x0', 'x1', 'y0', 'y1'}))
        error('ricemath:viewfactor:invalid_input', ...
              'r1: expected a scalar rectangle struct with x0, x1, y0, y1');
    end
    if ~isstruct(r2) || ~isscalar(r2) ...
            || ~all(isfield(r2, {'x0', 'x1', 'y0', 'y1'}))
        error('ricemath:viewfactor:invalid_input', ...
              'r2: expected a scalar rectangle struct with x0, x1, y0, y1');
    end
    [varargout{1:nargout}] = ricemath_viewfactor_call('parallel_rectangles_offset', r1.x0, r1.x1, r1.y0, r1.y1, r2.x0, r2.x1, r2.y0, r2.y1, z);
end
