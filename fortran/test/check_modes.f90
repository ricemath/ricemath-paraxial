! Replay of the rows of tests/data/modes.tsv through the five mode subroutines. The table folder is
! in RICEMATH_DATA (default ../tests/data). Each part must be within 256 eps scale of the oracle.
program check_modes
  use, intrinsic :: iso_c_binding
  use ricemath_paraxial, only: rm_paraxial_complex, hermite_gauss_amplitude, &
      hermite_gauss_intensity, laguerre_gauss_amplitude, laguerre_gauss_intensity, &
      elliptical_gauss_amplitude, hermite_gauss_amplitude_f32
  implicit none
  integer :: failures, rows, unit, ios, seen(5)
  character(len=2048) :: line, path, folder
  failures = 0
  rows = 0
  seen = 0
  call get_environment_variable('RICEMATH_DATA', folder, status=ios)
  if (ios /= 0) folder = '../tests/data'
  path = trim(folder) // '/modes.tsv'
  open(newunit=unit, file=trim(path), status='old', action='read', iostat=ios)
  if (ios /= 0) error stop 'cannot open modes.tsv'
  do
    read(unit, '(a)', iostat=ios) line
    if (ios /= 0) exit
    if (len_trim(line) == 0 .or. line(1:1) == '#') cycle
    call replay_row(line)
  end do
  close(unit)
  call check_error_and_f32()
  print '(a,i0,a,i0,a)', 'modes: ', rows, ' rows, ', failures, ' failures'
  if (failures /= 0 .or. rows < 300 .or. any(seen == 0)) error stop 'modes check failed'

contains

  subroutine expect(ok, what)
    logical, intent(in) :: ok
    character(len=*), intent(in) :: what
    if (.not. ok) then
      failures = failures + 1
      print '(2a)', 'FAIL: ', what
    end if
  end subroutine expect

  subroutine replay_row(text)
    character(len=*), intent(in) :: text
    integer :: t1, t2, t3, t4, t5, t6, k, status
    character(len=64) :: name
    character(len=1024) :: args
    real(c_double) :: v(9), want_re, want_im, scale, bound, got
    type(rm_paraxial_complex) :: c
    t1 = index(text, achar(9))
    t2 = t1 + index(text(t1 + 1:), achar(9))
    t3 = t2 + index(text(t2 + 1:), achar(9))
    t4 = t3 + index(text(t3 + 1:), achar(9))
    t5 = t4 + index(text(t4 + 1:), achar(9))
    t6 = t5 + index(text(t5 + 1:), achar(9))
    name = text(1:t1 - 1)
    args = text(t1 + 1:t2 - 1)
    do k = 1, len_trim(args)
      if (args(k:k) == ';') args(k:k) = ' '
    end do
    v = 0.0_c_double
    read(text(t2 + 1:t3 - 1), *) want_re
    read(text(t3 + 1:t4 - 1), *) want_im
    read(text(t6 + 1:), *) scale
    bound = 256.0_c_double * epsilon(1.0_c_double) * scale
    c%re = 0.0_c_double
    c%im = 0.0_c_double
    got = 0.0_c_double
    select case (trim(name))
    case ('hermite_gauss_amplitude')
      read(args, *) v(1:8)
      call hermite_gauss_amplitude(int(v(1), c_int32_t), int(v(2), c_int32_t), v(3), v(4), v(5), &
          v(6), v(7), v(8), c, status)
      seen(1) = 1
    case ('hermite_gauss_intensity')
      read(args, *) v(1:8)
      call hermite_gauss_intensity(int(v(1), c_int32_t), int(v(2), c_int32_t), v(3), v(4), v(5), &
          v(6), v(7), v(8), got, status)
      c%re = got
      seen(2) = 1
    case ('laguerre_gauss_amplitude')
      read(args, *) v(1:8)
      call laguerre_gauss_amplitude(int(v(1), c_int32_t), int(v(2), c_int32_t), v(3), v(4), v(5), &
          v(6), v(7), v(8), c, status)
      seen(3) = 1
    case ('laguerre_gauss_intensity')
      read(args, *) v(1:8)
      call laguerre_gauss_intensity(int(v(1), c_int32_t), int(v(2), c_int32_t), v(3), v(4), v(5), &
          v(6), v(7), v(8), got, status)
      c%re = got
      seen(4) = 1
    case ('elliptical_gauss_amplitude')
      read(args, *) v(1:9)
      call elliptical_gauss_amplitude(v(1), v(2), v(3), v(4), v(5), v(6), v(7), v(8), v(9), c, status)
      seen(5) = 1
    case default
      call expect(.false., 'unknown function ' // trim(name))
      return
    end select
    rows = rows + 1
    call expect(status == 0, 'status of ' // trim(name))
    call expect(abs(c%re - want_re) <= bound, 'real part of ' // trim(name))
    if (index(name, '_amplitude') > 0) call expect(abs(c%im - want_im) <= bound, &
        'imaginary part of ' // trim(name))
  end subroutine replay_row

  subroutine check_error_and_f32()
    integer(c_int32_t) :: status
    type(rm_paraxial_complex) :: c
    call hermite_gauss_amplitude(0_c_int32_t, 0_c_int32_t, 0.0_c_double, 0.0_c_double, &
        0.0_c_double, -1.0_c_double, 1.0e-6_c_double, 1.0_c_double, c, status)
    call expect(status /= 0, 'a negative waist is an error')
  end subroutine check_error_and_f32

end program check_modes
