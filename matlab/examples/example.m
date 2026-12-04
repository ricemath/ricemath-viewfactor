% EXAMPLE Typical calls of the ricemath view factor functions; output is kept in docs/matlab.md.
% Copyright (c) 2026 Kevin J. Rice
f = ricemath.viewfactor.parallel_rectangles(1, 1, 1);
fprintf('parallel_rectangles(1, 1, 1) = %.12g\n', f);
f = ricemath.viewfactor.coaxial_disks(1, 1, 1);
fprintf('coaxial_disks(1, 1, 1) = %.12g\n', f);
f = ricemath.viewfactor.concentric_spheres(1, 2);
fprintf('concentric_spheres(1, 2) = %.12g\n', f);
f = ricemath.viewfactor.cylinder_end_to_end(1, 2);
fprintf('cylinder_end_to_end(1, 2) = %.12g\n', f);
[f, err] = ricemath.viewfactor.coaxial_disks(-1, 1, 1);
fprintf('error: isempty(f) = %d, kind = %s\n', isempty(f), err.kind_name);
fprintf('error: message = %s\n', err.message);
