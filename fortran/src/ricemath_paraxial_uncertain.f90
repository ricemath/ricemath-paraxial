! Optional uncertain-number forms of the Gaussian-beam procedures. Handwritten.
! Use this module instead of (or after) ricemath_paraxial: each generic name below also keeps the
! plain procedure of the same name, so a plain call does not change.
module ricemath_paraxial_uncertain
  use, intrinsic :: iso_c_binding
  use ricemath_paraxial, only: rm_paraxial_error_detail, plain_rayleigh_range => rayleigh_range, &
      plain_beam_radius => beam_radius, plain_wavefront_curvature => wavefront_curvature, &
      plain_gouy_phase => gouy_phase
  implicit none
  private
  public :: measured, measured_note, measured_result, note_text
  public :: rayleigh_range, beam_radius, wavefront_curvature, gouy_phase
  public :: NOTE_NONE, NOTE_NEAR_LIMIT, NOTE_UNAVAILABLE
  ! Helpers of ricemath_paraxial_uncertain_forms (generated).
  public :: c_out, finish, pack_corr

  integer, parameter :: NOTE_NONE = 0, NOTE_NEAR_LIMIT = 1, NOTE_UNAVAILABLE = 2

  ! One measured input: nominal value and standard deviation (0 is an exact input).
  type, bind(c) :: measured
    real(c_double) :: value = 0
    real(c_double) :: std_dev = 0
  end type measured

  ! kind is one of the NOTE_ constants; text is blank for no note.
  type :: measured_note
    integer :: kind = NOTE_NONE
    character(len=96) :: text = ' '
  end type measured_note

  ! One output: value (same bits as the plain call), std_dev, partial derivatives for each input.
  type :: measured_result
    real(c_double) :: value = 0
    real(c_double) :: std_dev = 0
    real(c_double), allocatable :: gradient(:)
    type(measured_note) :: note
  end type measured_result

  type, bind(c) :: c_out
    real(c_double) :: value
    real(c_double) :: std_dev
    integer(c_int32_t) :: note
  end type c_out

  interface rayleigh_range
    module procedure plain_rayleigh_range, rayleigh_range_u
  end interface rayleigh_range
  interface beam_radius
    module procedure plain_beam_radius, beam_radius_u
  end interface beam_radius
  interface wavefront_curvature
    module procedure plain_wavefront_curvature, wavefront_curvature_u
  end interface wavefront_curvature
  interface gouy_phase
    module procedure plain_gouy_phase, gouy_phase_u
  end interface gouy_phase

  interface
    function c_rayleigh_range_propagate(values, std_dev, corr, out, out_grad, detail) &
        bind(c, name='rm_paraxial_rayleigh_range_propagate') result(r)
      import :: c_double, c_int32_t, c_ptr, c_out
      real(c_double), intent(in) :: values(*), std_dev(*)
      type(c_ptr), value :: corr
      type(c_out), intent(out) :: out
      real(c_double), intent(out) :: out_grad(*)
      type(c_ptr), value :: detail
      integer(c_int32_t) :: r
    end function c_rayleigh_range_propagate
    function c_beam_radius_propagate(values, std_dev, corr, out, out_grad, detail) &
        bind(c, name='rm_paraxial_beam_radius_propagate') result(r)
      import :: c_double, c_int32_t, c_ptr, c_out
      real(c_double), intent(in) :: values(*), std_dev(*)
      type(c_ptr), value :: corr
      type(c_out), intent(out) :: out
      real(c_double), intent(out) :: out_grad(*)
      type(c_ptr), value :: detail
      integer(c_int32_t) :: r
    end function c_beam_radius_propagate
    function c_wavefront_curvature_propagate(values, std_dev, corr, out, out_grad, detail) &
        bind(c, name='rm_paraxial_wavefront_curvature_propagate') result(r)
      import :: c_double, c_int32_t, c_ptr, c_out
      real(c_double), intent(in) :: values(*), std_dev(*)
      type(c_ptr), value :: corr
      type(c_out), intent(out) :: out
      real(c_double), intent(out) :: out_grad(*)
      type(c_ptr), value :: detail
      integer(c_int32_t) :: r
    end function c_wavefront_curvature_propagate
    function c_gouy_phase_propagate(values, std_dev, corr, out, out_grad, detail) &
        bind(c, name='rm_paraxial_gouy_phase_propagate') result(r)
      import :: c_double, c_int32_t, c_ptr, c_out
      real(c_double), intent(in) :: values(*), std_dev(*)
      type(c_ptr), value :: corr
      type(c_out), intent(out) :: out
      real(c_double), intent(out) :: out_grad(*)
      type(c_ptr), value :: detail
      integer(c_int32_t) :: r
    end function c_gouy_phase_propagate
  end interface

contains

  ! The text of a note: blank, 'near_limit: <input name>' or 'unavailable: <reason>'.
  function note_text(note) result(s)
    type(measured_note), intent(in) :: note
    character(len=:), allocatable :: s
    select case (note%kind)
    case (NOTE_NEAR_LIMIT)
      s = 'near_limit: ' // trim(note%text)
    case (NOTE_UNAVAILABLE)
      s = 'unavailable: ' // trim(note%text)
    case default
      s = ''
    end select
  end function note_text

  ! Turn the C output and gradient into a measured_result; names is the comma-free input list.
  subroutine finish(co, grad, names, res)
    type(c_out), intent(in) :: co
    real(c_double), intent(in) :: grad(:)
    character(len=*), intent(in) :: names(:)
    type(measured_result), intent(out) :: res
    integer :: kind, pos
    res%value = co%value
    res%std_dev = co%std_dev
    res%gradient = grad
    kind = iand(co%note, 255)
    pos = co%note / 256
    if (kind == NOTE_NEAR_LIMIT .and. pos >= 1 .and. pos <= size(names)) then
      res%note = measured_note(NOTE_NEAR_LIMIT, trim(names(pos)))
    else if (kind == NOTE_UNAVAILABLE .and. pos >= 1 .and. pos <= size(names)) then
      res%note = measured_note(NOTE_UNAVAILABLE, trim(names(pos)) // ' is within 2 std_dev of an excluded value')
    else if (kind /= NOTE_NONE) then
      res%note = measured_note(kind, 'see std_dev and the inputs')
    end if
  end subroutine finish

  ! Square matrix of correlations, row-major for the C library; c_null_ptr when absent.
  subroutine pack_corr(corr, n, flat, ptr, bad)
    real(c_double), intent(in), optional :: corr(:, :)
    integer, intent(in) :: n
    real(c_double), intent(out), target :: flat(n * n)
    type(c_ptr), intent(out) :: ptr
    logical, intent(out) :: bad
    integer :: i, j
    ptr = c_null_ptr
    bad = .false.
    if (.not. present(corr)) return
    bad = size(corr, 1) /= n .or. size(corr, 2) /= n
    if (bad) return
    do i = 1, n
      do j = 1, n
        flat((i - 1) * n + j) = corr(i, j)
      end do
    end do
    ptr = c_loc(flat)
  end subroutine pack_corr

  subroutine rayleigh_range_u(waist_radius, wavelength, index, out, status, detail, corr)
    type(measured), intent(in) :: waist_radius, wavelength, index
    type(measured_result), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(rm_paraxial_error_detail), intent(out), target, optional :: detail
    real(c_double), intent(in), optional :: corr(:, :)
    type(c_out) :: co
    real(c_double) :: grad(3)
    real(c_double), target :: flat(9)
    type(c_ptr) :: dp, cp
    logical :: bad
    dp = c_null_ptr
    if (present(detail)) dp = c_loc(detail)
    call pack_corr(corr, 3, flat, cp, bad)
    if (bad) then
      status = 1
      return
    end if
    status = c_rayleigh_range_propagate([waist_radius%value, wavelength%value, index%value], &
        [waist_radius%std_dev, wavelength%std_dev, index%std_dev], cp, co, grad, dp)
    if (status == 0) call finish(co, grad, ['waist_radius', 'wavelength  ', 'index       '], out)
  end subroutine rayleigh_range_u

  subroutine beam_radius_u(waist_radius, rayleigh_range, z, out, status, detail, corr)
    type(measured), intent(in) :: waist_radius, rayleigh_range, z
    type(measured_result), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(rm_paraxial_error_detail), intent(out), target, optional :: detail
    real(c_double), intent(in), optional :: corr(:, :)
    type(c_out) :: co
    real(c_double) :: grad(3)
    real(c_double), target :: flat(9)
    type(c_ptr) :: dp, cp
    logical :: bad
    dp = c_null_ptr
    if (present(detail)) dp = c_loc(detail)
    call pack_corr(corr, 3, flat, cp, bad)
    if (bad) then
      status = 1
      return
    end if
    status = c_beam_radius_propagate([waist_radius%value, rayleigh_range%value, z%value], &
        [waist_radius%std_dev, rayleigh_range%std_dev, z%std_dev], cp, co, grad, dp)
    if (status == 0) call finish(co, grad, ['waist_radius  ', 'rayleigh_range', 'z             '], out)
  end subroutine beam_radius_u

  subroutine wavefront_curvature_u(rayleigh_range, z, out, status, detail, corr)
    type(measured), intent(in) :: rayleigh_range, z
    type(measured_result), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(rm_paraxial_error_detail), intent(out), target, optional :: detail
    real(c_double), intent(in), optional :: corr(:, :)
    type(c_out) :: co
    real(c_double) :: grad(2)
    real(c_double), target :: flat(4)
    type(c_ptr) :: dp, cp
    logical :: bad
    dp = c_null_ptr
    if (present(detail)) dp = c_loc(detail)
    call pack_corr(corr, 2, flat, cp, bad)
    if (bad) then
      status = 1
      return
    end if
    status = c_wavefront_curvature_propagate([rayleigh_range%value, z%value], &
        [rayleigh_range%std_dev, z%std_dev], cp, co, grad, dp)
    if (status == 0) call finish(co, grad, ['rayleigh_range', 'z             '], out)
  end subroutine wavefront_curvature_u

  subroutine gouy_phase_u(rayleigh_range, z, out, status, detail, corr)
    type(measured), intent(in) :: rayleigh_range, z
    type(measured_result), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(rm_paraxial_error_detail), intent(out), target, optional :: detail
    real(c_double), intent(in), optional :: corr(:, :)
    type(c_out) :: co
    real(c_double) :: grad(2)
    real(c_double), target :: flat(4)
    type(c_ptr) :: dp, cp
    logical :: bad
    dp = c_null_ptr
    if (present(detail)) dp = c_loc(detail)
    call pack_corr(corr, 2, flat, cp, bad)
    if (bad) then
      status = 1
      return
    end if
    status = c_gouy_phase_propagate([rayleigh_range%value, z%value], &
        [rayleigh_range%std_dev, z%std_dev], cp, co, grad, dp)
    if (status == 0) call finish(co, grad, ['rayleigh_range', 'z             '], out)
  end subroutine gouy_phase_u
end module ricemath_paraxial_uncertain
