function varargout = gray_enclosure_heat_flows(n, f, area, emissivity, eb)
% GRAY_ENCLOSURE_HEAT_FLOWS C library vector binding.
% Usage: [out, err] = gray_enclosure_heat_flows(n, f, area, emissivity, eb)
% Inputs: real dense vectors; single if any vector input is single.
% n: positive integer surface count; f: n*n row-major view factors.
% area, emissivity, eb: n entries each; output: n-by-1 heat flows.
% Work storage n*(n+1) is allocated internally.
% Errors: ricemath:viewfactor:<C kind name>, with C detail text.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_viewfactor_call('gray_enclosure_heat_flows', n, f, area, emissivity, eb);
end
