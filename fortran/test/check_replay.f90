! Replays every row of the fixture files through the Fortran binding.
! The path of the fixture folder is in RICEMATH_FIXTURES (default ../tests/fixtures).
program check_replay
  use, intrinsic :: iso_c_binding
  use replay_dispatch
  implicit none
  character(len=512) :: dir
  integer :: n, failures, total
  integer :: rc
  call get_environment_variable('RICEMATH_FIXTURES', dir, status=rc)
  if (rc /= 0) dir = '../tests/fixtures'
  failures = 0
  total = 0
  call replay(trim(dir) // '/values.tsv', .false., total, failures)
  call replay(trim(dir) // '/values_f32.tsv', .true., total, failures)
  n = total
  print '(a,i0,a,i0,a)', 'replay: ', n, ' rows, ', failures, ' failures'
  if (n < 1000 .or. failures /= 0) error stop 'replay failed'

contains

  subroutine split_tabs(line, fields, nf)
    character(len=*), intent(in) :: line
    character(len=4096), intent(out) :: fields(12)
    integer, intent(out) :: nf
    integer :: i, start
    nf = 0
    fields = ''
    start = 1
    do i = 1, len_trim(line) + 1
      if (i > len_trim(line) .or. line(min(i, len(line)):min(i, len(line))) == char(9)) then
        if (nf < 12) then
          nf = nf + 1
          fields(nf) = line(start:i - 1)
        end if
        start = i + 1
      end if
    end do
  end subroutine split_tabs

  subroutine parse_numbers(text, v, nv)
    character(len=*), intent(in) :: text
    real(c_double), intent(out) :: v(:)
    integer, intent(out) :: nv
    integer :: i, start, ios
    nv = 0
    v = 0
    if (trim(text) == '-') return
    start = 1
    do i = 1, len_trim(text) + 1
      if (i > len_trim(text) .or. text(min(i, len(text)):min(i, len(text))) == ';') then
        nv = nv + 1
        read (text(start:i - 1), *, iostat=ios) v(nv)
        if (ios /= 0) error stop 'bad number in fixture'
        start = i + 1
      end if
    end do
  end subroutine parse_numbers

  subroutine replay(path, single, total, failures)
    character(len=*), intent(in) :: path
    logical, intent(in) :: single
    integer, intent(inout) :: total, failures
    character(len=16384) :: line
    character(len=4096) :: f(12)
    real(c_double) :: x(400), y(16), expected, scale, k, eps, tol
    character(len=20) :: names(16)
    integer(c_int32_t) :: status
    integer :: u, ios, nf, nx, ny, idx, j, want
    logical :: known
    open (newunit=u, file=path, status='old', action='read', iostat=ios)
    if (ios /= 0) error stop 'cannot open fixture file'
    eps = merge(2.0_c_double**(-23), 2.0_c_double**(-52), single)
    do
      read (u, '(a)', iostat=ios) line
      if (ios /= 0) exit
      if (len_trim(line) == 0 .or. line(1:1) == '#') cycle
      call split_tabs(line, f, nf)
      if (trim(f(1)) == 'function') cycle
      call parse_numbers(f(3), x, nx)
      if (single) then
        call call_function_f32(trim(f(1)), x, nx, y, ny, names, status, known)
      else
        call call_function(trim(f(1)), x, nx, y, ny, names, status, known)
      end if
      if (.not. known) then
        print '(a,a)', 'unknown function in fixture: ', trim(f(1))
        failures = failures + 1
        cycle
      end if
      total = total + 1
      if (trim(f(4)) /= '-') then
        want = merge(2, 1, index(f(4), 'NoValue') > 0)
        if (status == 0 .or. error_kind(status) /= want) then
          print '(a,a,a,a,i0)', 'error row failed: ', trim(f(1)), ' ', trim(f(3)), status
          failures = failures + 1
        end if
      else
        idx = 0
        do j = 1, ny
          if (trim(names(j)) == trim(f(2)) .or. (trim(f(2)) == '-' .and. j == 1)) idx = j
        end do
        read (f(5), *) expected
        read (f(7), *) scale
        read (f(8), *) k
        tol = k * eps * scale
        if (status /= 0 .or. idx == 0) then
          print '(a,a,a,i0)', 'value row failed: ', trim(f(1)), ' status ', status
          failures = failures + 1
        else if (abs(y(idx) - expected) > tol) then
          print '(a,a,a,a,2es24.16)', 'value row differs: ', trim(f(1)), ' ', trim(f(2)), y(idx), expected
          failures = failures + 1
        end if
      end if
    end do
    close (u)
  end subroutine replay

end program check_replay
