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
        no strict 'refs'
            ; ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Install table-defined public functions.
        *{ qualify_to_ref( $name, __PACKAGE__ ) }
            = Math::RiceMath::Paraxial::FFI::binding( $row, $suffix );
        push @EXPORT_OK, $name;
    }
}
1;
__END__
=head1 NAME

Math::RiceMath::Paraxial - Paraxial optics through the RiceMath C library

=head1 SYNOPSIS

    use Math::RiceMath::Paraxial qw(rayleigh_range);
    my $range = rayleigh_range(0.001, 633e-9, 1);

=head1 FUNCTIONS

Functions accept positional arguments in the order below. Lengths share units;
angles are radians, curvature is inverse radius. Structured inputs and outputs
are hash references with C field names. Paired scalar outputs are array references
in C output order. system_matrix accepts an array reference of matrix hashes
(up to 64). Each _f32 twin rounds inputs and results to binary32.

=over 4

=item propagation(distance), propagation_f32

=item thin_lens(focal_length), thin_lens_f32

=item curved_mirror(curvature), curved_mirror_f32

=item curved_interface(curvature, index_before, index_after), curved_interface_f32

=item compose(second, first), compose_f32

=item trace_ray(m, ray), trace_ray_f32

=item determinant(m), determinant_f32

=item rayleigh_range(waist_radius, wavelength, index), rayleigh_range_f32

=item beam_radius(waist_radius, rayleigh_range, z), beam_radius_f32

=item wavefront_curvature(rayleigh_range, z), wavefront_curvature_f32

=item gouy_phase(rayleigh_range, z), gouy_phase_f32

=item divergence_half_angle(waist_radius, wavelength, index), divergence_half_angle_f32

=item waist_from_beam(beam_radius, curvature, wavelength, index), waist_from_beam_f32

=item transform_q(m, q), transform_q_f32

=item waist_after_system(m, waist, wavelength, index_in, index_out), waist_after_system_f32

=item g_parameter(length, curvature), g_parameter_f32

=item cavity_waist(length, curvature_1, curvature_2, wavelength), cavity_waist_f32

=item gouy_phase_one_pass(length, curvature_1, curvature_2), gouy_phase_one_pass_f32

=item thick_lens_matrix(curvature_1, curvature_2, thickness, lens_index, medium_index), thick_lens_matrix_f32

=item thick_lens_focal_length(curvature_1, curvature_2, thickness, lens_index, medium_index), thick_lens_focal_length_f32

=item thin_lens_image(focal_length, object_distance), thin_lens_image_f32

=item cardinal_points(m, index_in, index_out), cardinal_points_f32

=item surface_seidel(curvature, index_before, index_after, marginal, chief), surface_seidel_f32

=item grin_medium(length, gradient), grin_medium_f32

=item real_refract(curvature, index_before, index_after, ray), real_refract_f32

=item real_transfer(distance, ray), real_transfer_f32

=item abbe_number(index_d, index_f, index_c), abbe_number_f32

=item partial_dispersion(index_short, index_long, index_f, index_c), partial_dispersion_f32

=item axial_colour(focal_length, abbe), axial_colour_f32

=item secondary_spectrum(focal_length, partial_1, abbe_1, partial_2, abbe_2), secondary_spectrum_f32

=item stop_shift_seidel(sums, e), stop_shift_seidel_f32

=item thin_lens_seidel(power, lens_index, shape, position, height, lagrange), thin_lens_seidel_f32

=item best_form_shape(lens_index, position), best_form_shape_f32

=item mode_overlap(q1, q2), mode_overlap_f32

=item system_image(m, object_distance), system_image_f32

=item matrix_from_cardinal(power, front_principal_point, back_principal_point, index_in, index_out), matrix_from_cardinal_f32

=item round_trip_stability(m), round_trip_stability_f32

=item round_trip_q(m), round_trip_q_f32

=item round_trip_gouy(m), round_trip_gouy_f32

=item mirror_spot_radii(length, curvature_1, curvature_2, wavelength), mirror_spot_radii_f32

=item mode_matching_distances(waist_in, waist_out, focal_length, wavelength, index), mode_matching_distances_f32

=item system_matrix(elements), system_matrix_f32

=back

=head1 ERRORS

Nonzero C statuses throw L<Math::RiceMath::Paraxial::Error> subclasses, retaining
C detail fields and argument position. Each call owns its detail record.
RICEMATH_PARAXIAL_LIB selects a shared library; otherwise the repository's
target/release library is used (.dylib on macOS, .so elsewhere). Failure throws
Math::RiceMath::Paraxial::Error::LibraryNotFound and names both locations.
The C library does not yet export rayleigh_range_m2, divergence_half_angle_m2,
gouy_phase_hermite_gauss, gouy_phase_laguerre_gauss, achromat_powers, matrix_power
or system_seidel. These functions are not bound.

=head1 LICENSE

MIT OR Apache-2.0.

Copyright Kevin J. Rice.

=cut
