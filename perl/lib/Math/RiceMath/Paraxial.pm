package Math::RiceMath::Paraxial;
use 5.020;
use strict;
use warnings;
use Symbol   qw(qualify_to_ref);
use Exporter qw(import);
use Math::RiceMath::Paraxial::FFI;
our $VERSION = '0.1.0';
our @EXPORT_OK;

for my $row (@Math::RiceMath::Paraxial::FFI::TABLE) {
    for my $suffix ( '', '_f32' ) {
        my $name = $row->[0] . $suffix;
        *{ qualify_to_ref( $name, __PACKAGE__ ) }
            = Math::RiceMath::Paraxial::FFI::binding( $row, $suffix );
        push @EXPORT_OK, $name;
    }
}
1;
__END__
=head1 NAME

Math::RiceMath::Paraxial - Paraxial optics through the RiceMath C library

=head1 FUNCTIONS

Import functions with C<use Math::RiceMath::Paraxial qw(rayleigh_range)>.
Arguments are positional; _f32 uses binary32. Lengths share units, angles are
radians and curvature is inverse radius. Structures use C-named hash fields;
paired outputs use array references. system_matrix accepts up to 64 matrix hashes.

    propagation(distance), propagation_f32;     thin_lens(focal_length), thin_lens_f32
    curved_mirror(curvature), curved_mirror_f32;     curved_interface(curvature, index_before, index_after), curved_interface_f32
    compose(second, first), compose_f32;     trace_ray(m, ray), trace_ray_f32
    determinant(m), determinant_f32;     rayleigh_range(waist_radius, wavelength, index), rayleigh_range_f32
    beam_radius(waist_radius, rayleigh_range, z), beam_radius_f32;     wavefront_curvature(rayleigh_range, z), wavefront_curvature_f32
    gouy_phase(rayleigh_range, z), gouy_phase_f32;     divergence_half_angle(waist_radius, wavelength, index), divergence_half_angle_f32
    waist_from_beam(beam_radius, curvature, wavelength, index), waist_from_beam_f32;     transform_q(m, q), transform_q_f32
    waist_after_system(m, waist, wavelength, index_in, index_out), waist_after_system_f32;     g_parameter(length, curvature), g_parameter_f32
    cavity_waist(length, curvature_1, curvature_2, wavelength), cavity_waist_f32;     gouy_phase_one_pass(length, curvature_1, curvature_2), gouy_phase_one_pass_f32
    thick_lens_matrix(curvature_1, curvature_2, thickness, lens_index, medium_index), thick_lens_matrix_f32;     thick_lens_focal_length(curvature_1, curvature_2, thickness, lens_index, medium_index), thick_lens_focal_length_f32
    thin_lens_image(focal_length, object_distance), thin_lens_image_f32;     cardinal_points(m, index_in, index_out), cardinal_points_f32
    surface_seidel(curvature, index_before, index_after, marginal, chief), surface_seidel_f32;     grin_medium(length, gradient), grin_medium_f32
    real_refract(curvature, index_before, index_after, ray), real_refract_f32;     real_transfer(distance, ray), real_transfer_f32
    abbe_number(index_d, index_f, index_c), abbe_number_f32;     partial_dispersion(index_short, index_long, index_f, index_c), partial_dispersion_f32
    axial_colour(focal_length, abbe), axial_colour_f32;     secondary_spectrum(focal_length, partial_1, abbe_1, partial_2, abbe_2), secondary_spectrum_f32
    stop_shift_seidel(sums, e), stop_shift_seidel_f32;     thin_lens_seidel(power, lens_index, shape, position, height, lagrange), thin_lens_seidel_f32
    best_form_shape(lens_index, position), best_form_shape_f32;     mode_overlap(q1, q2), mode_overlap_f32
    system_image(m, object_distance), system_image_f32;     matrix_from_cardinal(power, front_principal_point, back_principal_point, index_in, index_out), matrix_from_cardinal_f32
    round_trip_stability(m), round_trip_stability_f32;     round_trip_q(m), round_trip_q_f32
    round_trip_gouy(m), round_trip_gouy_f32;     mirror_spot_radii(length, curvature_1, curvature_2, wavelength), mirror_spot_radii_f32
    mode_matching_distances(waist_in, waist_out, focal_length, wavelength, index), mode_matching_distances_f32;     system_matrix(elements), system_matrix_f32

=head2 Lens, matrix and Seidel records

Matrix inputs and outputs use C<a>, C<b>, C<c>, C<d>; rays use C<height>
and C<slope>. C<thin_lens_image> returns C<distance> and C<magnification>.
Seidel sums use C<spherical>, C<coma>, C<astigmatism>, C<petzval> and
C<distortion>. The same hash keys apply to every C<_f32> twin.

C<compose(second, first)> applies C<first> before C<second>.
C<system_matrix(elements)> takes an array reference in light-travel order;
an empty array returns the identity. More than 64 elements throws
C<InvalidInput> with field C<elements_len>, expected 64 and found equal to
the array length, before inspecting any matrix. No input hash is modified.

C<achromat_powers>, C<matrix_power> and C<system_seidel> (including their
C<_f32> twins) are unavailable because the C library does not export them.
The part 3 test asserts this exact list and skips only their replay rows.

=head1 ERRORS

Nonzero statuses throw L<Math::RiceMath::Paraxial::Error> subclasses with C details.
RICEMATH_PARAXIAL_LIB selects the library, else target/release under the repository
root (.dylib on macOS, .so elsewhere). Missing libraries throw LibraryNotFound
on first call, naming both locations. Each call owns its detail record.

=head1 LICENSE

MIT OR Apache-2.0.

Copyright Kevin J. Rice.

=cut
