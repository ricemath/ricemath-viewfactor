program quickstart
  use, intrinsic :: iso_c_binding, only: c_double, c_int32_t
  use ricemath_viewfactor
  implicit none
  real(c_double) :: f
  integer(c_int32_t) :: code
  type(rm_viewfactor_error_detail) :: detail

  ! Two equal plates, 2 wide and 2 long, 1 apart.
  code = rm_viewfactor_parallel_rectangles(2.0_c_double, 2.0_c_double, 1.0_c_double, f, detail)
  if (code == RM_VIEWFACTOR_OK) print '(a, f8.6)', 'plate to plate: ', f

  ! An outer sphere of radius 2 around an inner sphere of radius 1.
  code = rm_viewfactor_concentric_spheres(1.0_c_double, 2.0_c_double, f, detail)
  if (code == RM_VIEWFACTOR_OK) print '(a, f8.6)', 'outer sphere to inner sphere: ', f

  ! A radius that is not allowed. The call returns a code and the program goes on.
  code = rm_viewfactor_concentric_spheres(-1.0_c_double, 2.0_c_double, f, detail)
  if (code /= RM_VIEWFACTOR_OK) then
    print '(a, a, a, a, a, a)', rm_viewfactor_error_kind_name(code), ': ', &
        rm_viewfactor_text(detail%field), ' (', rm_viewfactor_text(detail%reason), ')'
  end if
end program quickstart
