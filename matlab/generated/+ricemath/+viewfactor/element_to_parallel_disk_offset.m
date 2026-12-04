function varargout = element_to_parallel_disk_offset(r, h, e)
% ELEMENT_TO_PARALLEL_DISK_OFFSET C library view factor binding.
% Usage: [out, err] = element_to_parallel_disk_offset(r, h, e)
% Input r: real array; lengths in one consistent unit.
% Input h: real array; lengths in one consistent unit.
% Input e: real array; lengths in one consistent unit.
% Output: dimensionless array; broadcast shape; single if any input is single.
% Rectangle inputs: scalar structs with x0, x1, y0, y1 coordinate arrays.
% Errors: ricemath:viewfactor:<C kind name>, with C detail text.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_viewfactor_call('element_to_parallel_disk_offset', r, h, e);
end
