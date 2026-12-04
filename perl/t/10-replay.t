package main;
use 5.020;
use strict;
use warnings;
use Carp qw(croak);
use FindBin qw($Bin);
use lib "$Bin/lib";
require Test2::V0;
Test2::V0->import;
require Replay;

my $path = $ENV{RICEMATH_PARAXIAL_RESULTS}
    or croak "RICEMATH_PARAXIAL_RESULTS must name the native fixture results file";
my $replay = Replay::run($path);

# Given the native catalog, when bindings are inspected, then only these exports are absent.
is( $replay->{missing}, [ sort qw(achromat_powers divergence_half_angle_m2
    gouy_phase_hermite_gauss gouy_phase_laguerre_gauss matrix_power rayleigh_range_m2
    system_seidel) ], Exact
