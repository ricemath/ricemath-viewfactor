library(ricemathviewfactor)

# Two equal plates, 2 wide and 2 long, 1 apart.
f <- parallel_rectangles(2, 2, 1)
cat(sprintf("plate to plate: %.6f\n", f))

# An outer sphere of radius 2 around an inner sphere of radius 1.
f <- concentric_spheres(1, 2)
cat(sprintf("outer sphere to inner sphere: %.6f\n", f))

# A radius that is not allowed. The call gives an R error and the program goes on.
message <- tryCatch(concentric_spheres(-1, 2), error = function(e) conditionMessage(e))
cat(message, "\n", sep = "")
