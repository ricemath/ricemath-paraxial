package main;
use 5.020;
use strict;
use warnings;
use Carp    qw(croak);
use FindBin qw($Bin);
use lib "$Bin/lib";
require Test2::V0;
Test2::V0->import;
require Replay;

my $path = $ENV{RICEMATH_PARAXIAL_RESULTS}
    or croak "RICEMATH_PARAXIAL_RESULTS must name the native fixture results file";
my $replay = Replay::run($path);

# Given the catalog, when inspected, then only the owner-listed exports are absent.
is( $replay->{missing},
    [   sort qw(achromat_powers divergence_half_angle_m2
            gouy_phase_hermite_gauss gouy_phase_laguerre_gauss matrix_power rayleigh_range_m2
            system_seidel)
    ],
    'Exact missing public functions'
);
is( [ sort keys %{ $replay->{skipped} } ], $replay->{missing}, 'Only listed functions skipped' );

# Given the transport, when read, then END counts all R lines and every function has both precisions.
is( $replay->{count},  $replay->{end}, 'R count equals END' );
is( $replay->{unseen}, [],             'Every function has a row in both precisions' );

# Given each available row, when called publicly, then status, bits and field match Rust.
note($_) for @{ $replay->{messages} };
note(
    "Rows: $replay->{count}; replayed: $replay->{replayed}; skipped: $replay->{skip_count}; differences: $replay->{differences}"
);
is( $replay->{differences}, 0, 'All available rows have equal status, bits and detail field' );
done_testing();
1;
