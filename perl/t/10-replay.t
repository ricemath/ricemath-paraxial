package main;
use 5.020;
use strict;
use warnings;
use Carp    qw(croak);
use English qw(-no_match_vars);
use FindBin qw($Bin);
use lib "$Bin/lib";
require Test2::V0;
Test2::V0->import;
require Replay;

my $path = $ENV{RICEMATH_PARAXIAL_RESULTS}
    or croak "RICEMATH_PARAXIAL_RESULTS must name the native fixture results file";

# Given no results variable, when this test runs, then it fails and names the variable.
{
    local $ENV{RICEMATH_PARAXIAL_RESULTS} = undef;
    delete $ENV{RICEMATH_PARAXIAL_RESULTS};
    my $returned = do "$Bin/10-replay.t";
    my $error    = $EVAL_ERROR;
    ok( !defined $returned, 'Unset results variable fails' );
    like( $error, qr/RICEMATH_PARAXIAL_RESULTS/xms, 'Failure names the results variable' );
}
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
    "Status differences: $replay->{status_differences}; bit differences: $replay->{bit_differences}; field differences: $replay->{field_differences}"
);
note(
    "Rows: $replay->{count}; replayed: $replay->{replayed}; skipped: $replay->{skip_count}; differences: $replay->{differences}"
);
is( $replay->{differences}, 0, 'All available rows have equal status, bits and detail field' );

# Given changed transport results, when compared, then each mismatch kind is reported.
open my $fh, '<', $path or croak "Cannot read $path: $OS_ERROR";
my %examples;
while ( my $line = <$fh> ) {
    chomp $line;
    my @cells = split /\t/xms, $line;
    next if $cells[0] ne 'R' || $cells[2] ne '0';
    $examples{ $cells[1] }{ $cells[6] ? 'error' : 'success' } //= \@cells;
}
close $fh or croak "Cannot close $path: $OS_ERROR";
for my $precision (qw(f64 f32)) {
    for my $kind (qw(bit status field)) {
        my @cells = @{ $examples{$precision}{ $kind eq 'bit' ? 'success' : 'error' } };
        if ( $kind eq 'bit' ) {
            my @values  = Replay::decode_values( $cells[5] );
            my $format  = $precision eq 'f32' ? 'f<' : 'd<';
            my $integer = $precision eq 'f32' ? 'L<' : 'Q<';
            $values[0] = unpack $format, pack $integer,
                ( unpack $integer, pack $format, $values[0] ) ^ 1;
            $cells[5] = join ';', map { Replay::bits( $_, 'f64' ) } @values;
        }
        elsif ( $kind eq 'status' ) {
            $cells[6] += 256;
        }
        else {
            $cells[7] = 'incorrect_field';
        }
        my %changed = ( %{$replay}, seen => {}, messages => [] );
        Replay::check_row( \%changed, join "\t", @cells );
        is( $changed{differences},              1, "$precision detects changed $kind" );
        is( $changed{ $kind . '_differences' }, 1, "$precision counts changed $kind" );
        like( $changed{messages}[0], qr/\Q$cells[3]\E/xms, 'Difference names the fixture row' );
    }
}
done_testing();
1;
