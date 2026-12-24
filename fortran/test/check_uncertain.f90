! Checks of the uncertain-number generics: one name for plain and measured calls, the reference
! table, the optional correlation matrix, notes and errors. The table folder is in
! RICEMATH_DATA (default ../tests/data).
program check_uncertain
  use, intrinsic :: iso_c_binding
  use, intrinsic :: ieee_arithmetic
  use ricemath_paraxial, only: rm_paraxial_error_detail, detail_field, detail_reason
  use ricemath_paraxial_uncertain
  implicit none
  integer :: failures, rows
  failures = 0
  rows = 0
  call check_plain_and_bits()
  call check_reference()
  call check_correlation()
  call check_near_limit()
  call check_errors()
  print '(a,i0,a,i0,a)', 'uncertain: ', rows, ' reference rows, ', failures, ' failures'
  if (failures /= 0 .or. rows < 8) error stop 'uncertain check failed'

contains

  subroutine expect(ok, what)
    logical, intent(in) :: ok
    character(len=*), intent(in) :: what
    if (.not. ok) then
      failures = failures + 1
      print '(2a)', 'FAIL: ', what
    end if
  end subroutine expect

  logical function same_bits(a, b)
    real(c_double), intent(in) :: a, b
    same_bits = transfer(a, 0_c_int64_t) == transfer(b, 0_c_int64_t)
  end function same_bits

  logical function near(a, b, tol)
    real(c_double), intent(in) :: a, b, tol
    near = abs(a - b) <= tol * max(abs(b), 1.0e-300_c_double)
  end function near

  ! One name takes plain reals and measured values; the value has the plain bits.
  subroutine check_plain_and_bits()
    real(c_double) :: p
    type(measured_result) :: u
    integer(c_int32_t) :: st
    call rayleigh_range(0.001_c_double, 1.0e-6_c_double, 1.0_c_double, p, st)
    call expect(st == 0, 'plain rayleigh_range status')
    call rayleigh_range(measured(0.001_c_double, 1.0e-5_c_double), measured(1.0e-6_c_double, 0.0_c_double), &
        measured(1.0_c_double, 0.0_c_double), u, st)
    call expect(st == 0, 'measured rayleigh_range status')
    call expect(same_bits(u%value, p), 'rayleigh_range value has the plain bits')
    call beam_radius(0.001_c_double, 0.5_c_double, 0.3_c_double, p, st)
    call beam_radius(measured(0.001_c_double, 1.0e-5_c_double), measured(0.5_c_double, 0.01_c_double), &
        measured(0.3_c_double, 0.0_c_double), u, st)
    call expect(same_bits(u%value, p), 'beam_radius value has the plain bits')
    call wavefront_curvature(0.5_c_double, 0.3_c_double, p, st)
    call wavefront_curvature(measured(0.5_c_double, 0.01_c_double), measured(0.3_c_double, 0.0_c_double), u, st)
    call expect(same_bits(u%value, p), 'wavefront_curvature value has the plain bits')
    call gouy_phase(0.5_c_double, 0.3_c_double, p, st)
    call gouy_phase(measured(0.5_c_double, 0.01_c_double), measured(0.3_c_double, 0.0_c_double), u, st)
    call expect(same_bits(u%value, p), 'gouy_phase value has the plain bits')
    call expect(size(u%gradient) == 2, 'gradient has one entry for each input')
  end subroutine check_plain_and_bits

  subroutine check_reference()
    character(len=512) :: dir
    character(len=4096) :: line
    integer :: unit, ios, rc
    call get_environment_variable('RICEMATH_DATA', dir, status=rc)
    if (rc /= 0) dir = '../tests/data'
    open (newunit=unit, file=trim(dir) // '/uncertain_reference.tsv', status='old', action='read', iostat=ios)
    call expect(ios == 0, 'open the reference table')
    if (ios /= 0) return
    do
      read (unit, '(a)', iostat=ios) line
      if (ios /= 0) exit
      call one_row(trim(line))
    end do
    close (unit)
  end subroutine check_reference

  subroutine one_row(line)
    character(len=*), intent(in) :: line
    integer :: t1, t2, t3, n_in, i
    character(len=:), allocatable :: fn, ins, outs
    real(c_double) :: x(3), ref(4), ust(3), expect_sd, plain
    type(measured_result) :: u
    type(measured) :: m(3)
    integer(c_int32_t) :: st
    t1 = index(line, char(9))
    if (t1 == 0) return
    fn = line(1:t1 - 1)
    t2 = t1 + index(line(t1 + 1:), char(9))
    t3 = t2 + index(line(t2 + 1:), char(9))
    ins = line(t2 + 1:t3 - 1)
    outs = line(t3 + 1:)
    select case (fn)
    case ('rayleigh_range', 'beam_radius')
      n_in = 3
    case ('wavefront_curvature', 'gouy_phase')
      n_in = 2
    case default
      return
    end select
    ins = semis_to_spaces(ins)
    outs = semis_to_spaces(outs)
    x = 0
    ref = 0
    read (ins, *) x(1:n_in)
    read (outs, *) ref(1:n_in)
    rows = rows + 1
    do i = 1, n_in
      ust(i) = 0.01_c_double * abs(x(i))
      m(i) = measured(x(i), ust(i))
    end do
    select case (fn)
    case ('rayleigh_range')
      call rayleigh_range(x(1), x(2), x(3), plain, st)
    case ('beam_radius')
      call beam_radius(x(1), x(2), x(3), plain, st)
    case ('wavefront_curvature')
      call wavefront_curvature(x(1), x(2), plain, st)
    case ('gouy_phase')
      call gouy_phase(x(1), x(2), plain, st)
    end select
    select case (fn)
    case ('rayleigh_range')
      call rayleigh_range(m(1), m(2), m(3), u, st)
    case ('beam_radius')
      call beam_radius(m(1), m(2), m(3), u, st)
    case ('wavefront_curvature')
      call wavefront_curvature(m(1), m(2), u, st)
    case ('gouy_phase')
      call gouy_phase(m(1), m(2), u, st)
    end select
    call expect(st == 0, fn // ' status')
    if (st /= 0) return
    call expect(same_bits(u%value, plain), fn // ' value has the plain bits')
    expect_sd = 0
    do i = 1, n_in
      call expect(near(u%gradient(i), ref(i), 1.0e-9_c_double) .or. abs(ref(i)) < 1.0e-300_c_double, &
          fn // ' gradient agrees with the table')
      expect_sd = expect_sd + (ref(i) * ust(i))**2
    end do
    call expect(near(u%std_dev, sqrt(expect_sd), 1.0e-8_c_double), fn // ' std_dev follows the variance formula')
  end subroutine one_row

  function semis_to_spaces(s) result(r)
    character(len=*), intent(in) :: s
    character(len=len(s)) :: r
    integer :: i
    r = s
    do i = 1, len(s)
      if (r(i:i) == ';') r(i:i) = ' '
    end do
  end function semis_to_spaces

  subroutine check_correlation()
    type(measured_result) :: a, b, c
    type(measured) :: w, l, n
    real(c_double) :: ident(3, 3), linked(3, 3), var, u3(3)
    integer(c_int32_t) :: st
    integer :: i, j
    w = measured(0.001_c_double, 1.0e-5_c_double)
    l = measured(1.0e-6_c_double, 1.0e-8_c_double)
    n = measured(1.0_c_double, 0.01_c_double)
    u3 = [w%std_dev, l%std_dev, n%std_dev]
    ident = 0
    do i = 1, 3
      ident(i, i) = 1
    end do
    call rayleigh_range(w, l, n, a, st)
    call rayleigh_range(w, l, n, b, st, corr=ident)
    call expect(same_bits(a%std_dev, b%std_dev), 'no corr and identity corr give the same std_dev')
    linked = 1
    call rayleigh_range(w, l, n, c, st, corr=linked)
    var = 0
    do i = 1, 3
      do j = 1, 3
        var = var + c%gradient(i) * c%gradient(j) * u3(i) * u3(j) * linked(i, j)
      end do
    end do
    call expect(near(c%std_dev, sqrt(var), 1.0e-12_c_double), 'linked inputs follow the variance formula')
    call rayleigh_range(measured(0.001_c_double, 0.0_c_double), measured(1.0e-6_c_double, 0.0_c_double), &
        measured(1.0_c_double, 0.0_c_double), a, st, corr=linked)
    call expect(st == 0 .and. same_bits(a%std_dev, 0.0_c_double), 'exact inputs give std_dev 0')
  end subroutine check_correlation

  subroutine check_near_limit()
    type(measured_result) :: u
    integer(c_int32_t) :: st
    call rayleigh_range(measured(0.001_c_double, 0.0_c_double), measured(1.0e-6_c_double, 0.6e-6_c_double), &
        measured(1.0_c_double, 0.0_c_double), u, st)
    call expect(st == 0, 'near_limit gives the success status')
    call expect(u%note%kind == NOTE_NEAR_LIMIT, 'near_limit note kind')
    call expect(note_text(u%note) == 'near_limit: wavelength', 'near_limit note names the input')
    call rayleigh_range(measured(0.001_c_double, 0.0_c_double), measured(1.0e-6_c_double, 1.0e-8_c_double), &
        measured(1.0_c_double, 0.0_c_double), u, st)
    call expect(u%note%kind == NOTE_NONE .and. len(note_text(u%note)) == 0, 'no note away from a limit')
  end subroutine check_near_limit

  subroutine check_errors()
    type(measured_result) :: u
    type(rm_paraxial_error_detail) :: d
    integer(c_int32_t) :: st
    real(c_double) :: bad
    call rayleigh_range(measured(0.001_c_double, -1.0_c_double), measured(1.0e-6_c_double, 0.0_c_double), &
        measured(1.0_c_double, 0.0_c_double), u, st, d)
    call expect(st /= 0 .and. index(detail_reason(d) // detail_field(d), 'std_dev') > 0, 'negative std_dev names std_dev')
    bad = ieee_value(bad, ieee_quiet_nan)
    call rayleigh_range(measured(0.001_c_double, bad), measured(1.0e-6_c_double, 0.0_c_double), &
        measured(1.0_c_double, 0.0_c_double), u, st, d)
    call expect(st /= 0 .and. index(detail_reason(d) // detail_field(d), 'std_dev') > 0, 'NaN std_dev names std_dev')
    bad = ieee_value(bad, ieee_positive_inf)
    call rayleigh_range(measured(0.001_c_double, bad), measured(1.0e-6_c_double, 0.0_c_double), &
        measured(1.0_c_double, 0.0_c_double), u, st, d)
    call expect(st /= 0 .and. index(detail_reason(d) // detail_field(d), 'std_dev') > 0, 'infinite std_dev names std_dev')
    call rayleigh_range(measured(-0.001_c_double, 0.0_c_double), measured(1.0e-6_c_double, 0.0_c_double), &
        measured(1.0_c_double, 0.0_c_double), u, st)
    call expect(st /= 0, 'nominal value outside its range is an error')
  end subroutine check_errors

end program check_uncertain
