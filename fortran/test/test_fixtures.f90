! Replays the fixture files of the repository through the binding. The folder of the fixtures is
! the variable RICEMATH_FIXTURES, or ../tests/fixtures.
program test_fixtures
  use, intrinsic :: iso_c_binding
  use ricemath_viewfactor
  implicit none
  character(4096) :: env
  character(:), allocatable :: folder
  integer :: failures, status

  failures = 0
  call get_environment_variable('RICEMATH_FIXTURES', env, status=status)
  folder = '../tests/fixtures'
  if (status == 0) folder = trim(env)
  call replay(folder // '/values.tsv', .false., .false.)
  call replay(folder // '/values_f32.tsv', .true., .false.)
  call replay(folder // '/cones.tsv', .false., .true.)
  if (failures > 0) error stop 'fixture replay failed'

contains

  subroutine replay(path, single, cones)
    character(*), intent(in) :: path
    logical, intent(in) :: single, cones
    character(2048) :: line
    character(64) :: cols(16)
    real(c_double) :: a(9), y, want, scale, k, eps, got
    real(c_float) :: s(9), z
    integer :: unit, io, n, i, rows, ncols
    integer(c_int32_t) :: code
    type(rm_viewfactor_error_detail) :: detail
    character(:), allocatable :: error
    logical :: known, ok

    rows = 0
    open (newunit=unit, file=path, status='old', action='read')
    do
      read (unit, '(a)', iostat=io) line
      if (io /= 0) exit
      if (line(1:1) == '#' .or. line(1:8) == 'function') cycle
      call split(line, cols, ncols)
      a = 0
      n = 0
      do i = 1, merge(3, 9, cones)
        if (cols(i + 1) == '-') cycle
        n = n + 1
        read (cols(i + 1), *) a(n)
      end do
      s = real(a, c_float)
      error = '-'
      if (.not. cones) error = trim(cols(11))
      y = 0
      z = 0
      if (single) then
        call call_f32(trim(cols(1)), s, n, z, code, detail, known)
        got = real(z, c_double)
      else
        call call(trim(cols(1)), a, n, y, code, detail, known)
        got = y
      end if
      rows = rows + 1
      if (.not. known) then
        ok = .false.
      else if (error == '-') then
        eps = epsilon(1.0_c_double)
        if (single) eps = real(epsilon(1.0_c_float), c_double)
        if (cones) then
          ! The tolerance of tests/cones.rs: 1e-12 absolute.
          read (cols(5), *) want
          scale = 1.0e-12_c_double / eps
          k = 1
        else
          read (cols(12), *) want
          read (cols(14), *) scale
          read (cols(15), *) k
        end if
        ok = code == 0 .and. abs(got - want) <= k * eps * scale
      else if (error == 'NoValue') then
        ok = rm_viewfactor_error_kind(code) == RM_VIEWFACTOR_NO_VALUE
      else
        ok = rm_viewfactor_error_kind(code) == RM_VIEWFACTOR_INVALID_INPUT
        if (ok) ok = 'InvalidInput:' // rm_viewfactor_text(detail%field) == error
      end if
      if (.not. ok) then
        failures = failures + 1
        if (failures <= 20) print '(a, 1x, i0, 1x, es25.17)', trim(line(1:120)), code, got
      end if
    end do
    close (unit)
    if (rows == 0) failures = failures + 1
    print '(a, a, i0, a)', path, ': ', rows, ' rows replayed'
  end subroutine replay

  subroutine split(line, cols, n)
    character(*), intent(in) :: line
    character(*), intent(out) :: cols(:)
    integer, intent(out) :: n
    integer :: first, tab
    cols = ''
    first = 1
    n = 0
    do while (n < size(cols))
      n = n + 1
      tab = index(line(first:), achar(9))
      if (tab == 0) then
        cols(n) = trim(line(first:))
        return
      end if
      cols(n) = line(first:first + tab - 2)
      first = first + tab
    end do
  end subroutine split

  include 'dispatch.inc'

end program test_fixtures
