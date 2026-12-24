! Tests of the optional uncertain module. The reference table is the file named by the variable
! RICEMATH_UNCERTAIN_REFERENCE, or ../tests/data/uncertain_reference.tsv.
program test_uncertain
  use, intrinsic :: iso_c_binding
  use, intrinsic :: ieee_arithmetic, only: ieee_value, ieee_quiet_nan, ieee_positive_inf
  use ricemath_viewfactor_uncertain
  implicit none
  integer :: failures = 0

  call reference_table()
  call optional_correlation()
  call exact_inputs()
  call near_limit()
  call errors()
  if (failures > 0) error stop 'uncertain tests failed'
  print '(a)', 'uncertain: all scenarios pass'

contains

  subroutine expect(ok, what)
    logical, intent(in) :: ok
    character(*), intent(in) :: what
    if (ok) return
    failures = failures + 1
    print '(a, a)', 'failed: ', what
  end subroutine expect

  logical function close(a, b)
    real(c_double), intent(in) :: a, b
    close = abs(a - b) <= 1.0e-9_c_double * max(abs(b), 1.0e-3_c_double)
  end function close

  ! Scenario: Fortran agrees with the reference table.
  subroutine reference_table()
    character(4096) :: env, line
    character(:), allocatable :: path
    character(2048) :: cols(5)
    character(:), allocatable :: seen
    real(c_double) :: v(9), s(9), g(9), want, y
    type(measured_out) :: o
    type(rm_viewfactor_error_detail) :: detail
    integer(c_int32_t) :: code
    integer :: unit, io, n, i, status, rows
    logical :: known, ok

    path = '../tests/data/uncertain_reference.tsv'
    call get_environment_variable('RICEMATH_UNCERTAIN_REFERENCE', env, status=status)
    if (status == 0) path = trim(env)
    seen = ''
    rows = 0
    open (newunit=unit, file=path, status='old', action='read')
    do
      read (unit, '(a)', iostat=io) line
      if (io /= 0) exit
      if (line(1:8) == 'function') cycle
      call split(line, cols)
      v = 0
      s = 0
      g = 0
      call numbers(cols(2), v, n)
      call numbers(cols(3), s, n)
      call numbers(cols(4), g, n)
      read (cols(5), *) want
      o%note = 0
      call call_u(trim(cols(1)), v, s, shields=2_c_int32_t, o=o, code=code, detail=detail, &
          known=known)
      ok = known .and. code == 0 .and. close(o%std_dev, want) .and. allocated(o%gradient)
      if (ok) ok = size(o%gradient) == n
      if (ok) ok = all([(close(o%gradient(i), g(i)), i=1, n)])
      call expect(ok, 'table row of ' // trim(cols(1)))
      if (trim(cols(1)) /= 'shielded_plates_exchange') then
        call call(trim(cols(1)), v, n, y, code, detail, known)
        call expect(transfer(y, 1_c_int64_t) == transfer(o%value, 1_c_int64_t), &
            'value bits of ' // trim(cols(1)))
      end if
      if (index(seen, ' ' // trim(cols(1)) // ' ') == 0) seen = seen // ' ' // trim(cols(1)) // ' '
      rows = rows + 1
    end do
    close (unit)
    call expect(rows > 90, 'all rows of the table were read')
    call expect(count_words(seen) == 46, 'every in-scope function has a generic interface')
  end subroutine reference_table

  integer function count_words(text)
    character(*), intent(in) :: text
    integer :: i
    count_words = 0
    do i = 2, len(text)
      if (text(i:i) == ' ' .and. text(i - 1:i - 1) /= ' ') count_words = count_words + 1
    end do
    ! Each name is written between two blanks, so the blanks count twice per name.
    count_words = count_words / 2 + merge(0, 0, .true.)
  end function count_words

  ! Scenario: Optional correlation matrix.
  subroutine optional_correlation()
    type(measured_out) :: a, b, c
    real(c_double) :: id(2, 2), r(2, 2), var
    integer(c_int32_t) :: code
    id = reshape([1.0_c_double, 0.0_c_double, 0.0_c_double, 1.0_c_double], [2, 2])
    r = reshape([1.0_c_double, 0.5_c_double, 0.5_c_double, 1.0_c_double], [2, 2])
    code = rm_viewfactor_parallel_strips(measured(1.0_c_double, 0.01_c_double), &
        measured(2.0_c_double, 0.02_c_double), a)
    call expect(code == 0, 'strips without matrix')
    code = rm_viewfactor_parallel_strips(measured(1.0_c_double, 0.01_c_double), &
        measured(2.0_c_double, 0.02_c_double), b, corr=id)
    call expect(code == 0 .and. a%std_dev == b%std_dev .and. a%value == b%value, &
        'identity matrix equals no matrix')
    code = rm_viewfactor_parallel_strips(measured(1.0_c_double, 0.01_c_double), &
        measured(2.0_c_double, 0.02_c_double), c, corr=r)
    var = (a%gradient(1) * 0.01_c_double)**2 + (a%gradient(2) * 0.02_c_double)**2 &
        + 2 * 0.5_c_double * a%gradient(1) * a%gradient(2) * 0.01_c_double * 0.02_c_double
    call expect(code == 0 .and. close(c%std_dev, sqrt(var)), 'correlation follows the formula')
    code = rm_viewfactor_parallel_strips(measured(1.0_c_double, 0.01_c_double), &
        measured(2.0_c_double, 0.02_c_double), c, corr=reshape([1.0_c_double], [1, 1]))
    call expect(code /= 0, 'a matrix of the wrong size is rejected')
  end subroutine optional_correlation

  ! Scenario: Exact inputs give zero uncertainty.
  subroutine exact_inputs()
    type(measured_out) :: o
    real(c_double) :: y
    real(c_float) :: z
    type(rm_viewfactor_error_detail) :: detail
    logical :: known
    integer(c_int32_t) :: code
    code = rm_viewfactor_concentric_spheres(measured(1.0_c_double, 0.0_c_double), &
        measured(2.0_c_double, 0.0_c_double), o)
    call expect(code == 0 .and. o%std_dev == 0 .and. o%note == 0, 'exact: std_dev 0')
    code = rm_viewfactor_concentric_spheres(1.0_c_double, 2.0_c_double, y)
    call expect(code == 0 .and. transfer(y, 1_c_int64_t) == transfer(o%value, 1_c_int64_t), &
        'exact: same bits as the plain call')
    call call_f32('concentric_spheres', [1.0_c_float, 2.0_c_float, 0.0_c_float, 0.0_c_float, &
        0.0_c_float, 0.0_c_float, 0.0_c_float, 0.0_c_float, 0.0_c_float], 2, z, code, detail, known)
    call expect(known .and. code == 0 .and. z == 0.25_c_float, 'the plain f32 call is unchanged')
  end subroutine exact_inputs

  ! Scenario: Near limit gives a result and a note.
  subroutine near_limit()
    type(measured_out) :: o
    integer(c_int32_t) :: code
    code = rm_viewfactor_concentric_spheres(measured(1.0_c_double, 0.6_c_double), &
        measured(2.0_c_double, 0.0_c_double), o)
    call expect(code == 0 .and. o%value > 0, 'near limit: success and a value')
    call expect(rm_viewfactor_note_kind(o%note) == RM_VIEWFACTOR_NOTE_NEAR_LIMIT, &
        'near limit: kind')
    call expect(index(rm_viewfactor_note_text(o%note), 'near_limit') > 0 .and. &
        index(rm_viewfactor_note_text(o%note), 'r_inner') > 0, 'near limit: text names the input')
  end subroutine near_limit

  ! Scenario: Fortran errors name the reason.
  subroutine errors()
    type(measured_out) :: o
    type(rm_viewfactor_error_detail) :: detail
    integer(c_int32_t) :: code
    real(c_double) :: bad(3)
    integer :: i
    bad = [-1.0_c_double, ieee_value(1.0_c_double, ieee_positive_inf), &
        ieee_value(1.0_c_double, ieee_quiet_nan)]
    do i = 1, 3
      detail = rm_viewfactor_error_detail()
      code = rm_viewfactor_concentric_spheres(measured(1.0_c_double, bad(i)), &
          measured(2.0_c_double, 0.0_c_double), o, detail)
      call expect(code /= 0 .and. rm_viewfactor_text(detail%field) == 'std_dev', &
          'bad std_dev names std_dev')
    end do
    code = rm_viewfactor_concentric_spheres(measured(-1.0_c_double, 0.1_c_double), &
        measured(2.0_c_double, 0.0_c_double), o, detail)
    call expect(code /= 0 .and. len(rm_viewfactor_text(detail%field)) > 0, &
        'a nominal value outside the range is an error')
  end subroutine errors

  subroutine numbers(text, out, n)
    character(*), intent(in) :: text
    real(c_double), intent(inout) :: out(:)
    integer, intent(out) :: n
    integer :: first, comma
    n = 0
    first = 1
    do
      n = n + 1
      comma = index(text(first:), ',')
      if (comma == 0) then
        read (text(first:), *) out(n)
        return
      end if
      read (text(first:first + comma - 2), *) out(n)
      first = first + comma
    end do
  end subroutine numbers

  subroutine split(line, cols)
    character(*), intent(in) :: line
    character(*), intent(out) :: cols(:)
    integer :: first, tab, n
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
  include 'uncertain_dispatch.inc'

end program test_uncertain
