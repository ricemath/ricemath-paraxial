! Replays the reference rows of the functions in ricemath_paraxial_uncertain_forms through the measured
! calls with exact inputs (std_dev 0) at the tolerance of the Rust tests, and gives one invalid input
! (a negative std_dev) to each function. Folders: RICEMATH_FIXTURES (default ../tests/fixtures) and
! RICEMATH_DATA (default ../tests/data).
program check_uncertain_forms
  use, intrinsic :: iso_c_binding
  use uncertain_forms_dispatch
  implicit none
  integer, parameter :: nfun = size(function_names)
  integer :: edge = 0, failures, rows, covered(nfun), bad_done(nfun)
  character(len=512) :: fdir, ddir
  integer :: rc, i
  failures = 0
  rows = 0
  covered = 0
  bad_done = 0
  call get_environment_variable('RICEMATH_FIXTURES', fdir, status=rc)
  if (rc /= 0) fdir = '../tests/fixtures'
  call get_environment_variable('RICEMATH_DATA', ddir, status=rc)
  if (rc /= 0) ddir = '../tests/data'
  call replay(trim(fdir) // '/values.tsv')
  call replay(trim(ddir) // '/chromatic.tsv')
  call replay(trim(ddir) // '/grin_power.tsv')
  call replay(trim(ddir) // '/m2_beam.tsv')
  call replay(trim(ddir) // '/mode_matching.tsv')
  call replay(trim(ddir) // '/real_ray.tsv')
  call replay(trim(ddir) // '/system_image.tsv')
  call replay(trim(ddir) // '/system_seidel.tsv')
  call replay(trim(ddir) // '/thin_lens_seidel.tsv')
  call replay(trim(ddir) // '/round_trip.tsv')
  do i = 1, nfun
    if (covered(i) == 0) then
      print '(2a)', 'FAIL: no reference row for ', trim(function_names(i))
      failures = failures + 1
    end if
    if (bad_done(i) == 0) then
      print '(2a)', 'FAIL: no invalid-input check for ', trim(function_names(i))
      failures = failures + 1
    end if
  end do
  print '(a,i0,a,i0,a)', 'uncertain forms: ', rows, ' rows, ', failures, ' failures'
  print '(a,i0,a)', 'uncertain forms: ', edge, ' rows with no finite derivative'
  if (failures /= 0 .or. rows < 100) error stop 'uncertain forms check failed'

contains

  subroutine split_tabs(line, fields, nf)
    character(len=*), intent(in) :: line
    character(len=4096), intent(out) :: fields(12)
    integer, intent(out) :: nf
    integer :: j, start
    nf = 0
    fields = ''
    start = 1
    do j = 1, len_trim(line) + 1
      if (j > len_trim(line) .or. line(min(j, len(line)):min(j, len(line))) == char(9)) then
        if (nf < 12) then
          nf = nf + 1
          fields(nf) = line(start:j - 1)
        end if
        start = j + 1
      end if
    end do
  end subroutine split_tabs

  subroutine parse_numbers(text, v, nv)
    character(len=*), intent(in) :: text
    real(c_double), intent(out) :: v(:)
    integer, intent(out) :: nv
    integer :: j, start, ios
    nv = 0
    v = 0
    if (trim(text) == '-') return
    start = 1
    do j = 1, len_trim(text) + 1
      if (j > len_trim(text) .or. text(min(j, len(text)):min(j, len(text))) == ';' .or. &
          text(min(j, len(text)):min(j, len(text))) == ',') then
        nv = nv + 1
        read (text(start:j - 1), *, iostat=ios) v(nv)
        if (ios /= 0) error stop 'bad number in reference data'
        start = j + 1
      end if
    end do
  end subroutine parse_numbers

  integer function find_name(name)
    character(len=*), intent(in) :: name
    integer :: j
    find_name = 0
    do j = 1, nfun
      if (trim(function_names(j)) == name) find_name = j
    end do
  end function find_name

  subroutine replay(path)
    character(len=*), intent(in) :: path
    character(len=16384) :: line
    character(len=4096) :: f(12)
    character(len=4096) :: args, variant, errcol, ocol, scol, kcol
    real(c_double) :: x(64), y(16), want(16), sc(16), kv(16), tol, eps
    character(len=24) :: names(16)
    integer(c_int32_t) :: status
    integer :: u, ios, dot, iv, nf, nx, ny, nw, ns, nk, idx, j, fi
    logical :: known
    open (newunit=u, file=path, status='old', action='read', iostat=ios)
    if (ios /= 0) then
      print '(2a)', 'FAIL: cannot open ', path
      failures = failures + 1
      return
    end if
    eps = 2.0_c_double**(-52)
    do
      read (u, '(a)', iostat=ios) line
      if (ios /= 0) exit
      if (len_trim(line) == 0 .or. line(1:1) == '#') cycle
      call split_tabs(line, f, nf)
      if (trim(f(1)) == 'function') cycle
      fi = find_name(trim(f(1)))
      if (fi == 0) cycle
      if (nf == 7) then
        ! system_image: function, args, error, o, scale, k, x
        args = f(2); variant = ''; errcol = f(3); ocol = f(4); scol = f(5); kcol = f(6)
      else if (nf >= 9) then
        args = f(3); variant = f(2); errcol = f(4); ocol = f(5); scol = f(7); kcol = f(8)
      else if (index(f(2), ';') > 0) then
        ! grin_power: function, args, n, error, o, scale, k, x
        args = f(2); variant = f(3); errcol = f(4); ocol = f(5); scol = f(6); kcol = f(7)
      else
        ! mode_matching: function, variant, args, error, o, scale, k, x
        args = f(3); variant = f(2); errcol = f(4); ocol = f(5); scol = f(6); kcol = f(7)
      end if
      call parse_numbers(args, x, nx)
      if (nf == 8 .and. index(f(2), ';') > 0) then
        nx = nx + 1
        read (variant, *) x(nx)
      end if
      ! The Fortran integer is 32 bit and signed: skip a row with a mode order above that range.
      if (index(trim(f(1)), 'hermite') > 0 .or. index(trim(f(1)), 'laguerre') > 0) then
        if (any(abs(x(1:nx)) > 2.0e9_c_double .and. abs(x(1:nx)) < 1.0e300_c_double)) cycle
      end if
      call call_measured(trim(f(1)), x, nx, y, ny, names, status, known, .false.)
      if (.not. known) cycle
      rows = rows + 1
      if (trim(errcol) /= '-') then
        if (status == 0) then
          print '(4a)', 'FAIL: error row gave status 0: ', trim(f(1)), ' ', trim(args)
          failures = failures + 1
        end if
        cycle
      end if
      covered(fi) = covered(fi) + 1
      call parse_numbers(ocol, want, nw)
      call parse_numbers(scol, sc, ns)
      call parse_numbers(kcol, kv, nk)
      if (iand(status, 255_c_int32_t) == 2) then
        ! NoValue: the value is fine but its derivative is not finite (edge of a stability range or
        ! an overflow). The measured call gives no output then, by design.
        edge = edge + 1
        cycle
      end if
      if (status /= 0) then
        print '(4a,i0)', 'FAIL: value row gave an error: ', trim(f(1)), ' ', trim(args), status
        failures = failures + 1
        cycle
      end if
      if (nw > 1) then
        do j = 1, min(nw, ny)
          tol = kv(min(j, max(nk, 1))) * eps * sc(min(j, max(ns, 1)))
          if (abs(y(j) - want(j)) > tol) call differs(trim(f(1)), j, y(j), want(j))
        end do
      else
        idx = 1
        dot = index(trim(variant), '.', back=.true.)
        do j = 1, ny
          if (trim(names(j)) == trim(variant(dot + 1:))) idx = j
        end do
        read (variant, *, iostat=ios) iv
        if (ios == 0 .and. iv >= 1 .and. iv <= ny .and. ny > 1 .and. dot == 0) idx = iv
        tol = kv(1) * eps * sc(1)
        if (abs(y(idx) - want(1)) > tol) call differs(trim(f(1)), idx, y(idx), want(1))
      end if
      if (bad_done(fi) == 0) then
        call call_measured(trim(f(1)), x, nx, y, ny, names, status, known, .true.)
        bad_done(fi) = 1
        if (status == 0) then
          print '(2a)', 'FAIL: a negative std_dev was accepted by ', trim(f(1))
          failures = failures + 1
        end if
      end if
    end do
    close (u)
  end subroutine replay

  subroutine differs(name, j, got, expected)
    character(len=*), intent(in) :: name
    integer, intent(in) :: j
    real(c_double), intent(in) :: got, expected
    print '(a,a,a,i0,2es24.16)', 'FAIL: value differs: ', name, ' field ', j, got, expected
    failures = failures + 1
  end subroutine differs

end program check_uncertain_forms
