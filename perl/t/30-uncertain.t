package main;
use 5.020;
use strict;
use warnings;
use Carp    qw(croak);
use FindBin qw($Bin);
use lib "$Bin/../lib";
use Test2::V0;
require Math::RiceMath::Paraxial;
Math::RiceMath::Paraxial->import(
    qw(thin_lens thin_lens_image rayleigh_range rayleigh_range_m2 gouy_phase_hermite_gauss gouy_phase_laguerre_gauss)
);
my $U     = 'Math::RiceMath::Paraxial::Uncertain';
my $input = 'Math::RiceMath::Paraxial::Error::InvalidInput';

# Given plain numbers and records, when the plain check runs, then only a measured record is slow.
ok( !$U->can('needs_uncertainty')->( ['f'],          0.1 ), 'plain number is plain' );
ok( !$U->can('needs_uncertainty')->( ['ray_matrix'], { a => 1, b => 0, c => 0, d => 1 } ),
    'plain record is plain' );
ok( $U->can('needs_uncertainty')->( ['f'], { value => 0.1, std_dev => 0 } ), 'measured number' );
ok( $U->can('needs_uncertainty')
        ->( ['ray_matrix'], { a => { value => 1, std_dev => 0 }, b => 0, c => 0, d => 1 } ),
    'measured field'
);

# Given an Uncertain object, a bad std_dev or a bad value, when read, then the error names the cause.
my $object = bless { nominal => 1, sigma => 0.1 }, 'RiceMath::Uncertain';
like( dies { thin_lens($object) }, qr/correlation/, 'Uncertain object' );
for my $bad ( -1, 9**9**9, -sin( 9**9**9 ) ) {
    my $e = dies { thin_lens( { value => 0.1, std_dev => $bad } ) };
    ok( ref $e && $e->isa($input), 'invalid std_dev' );
    like( $e->field . $e->reason, qr/std_dev/, 'names std_dev' );
}
ok( dies { thin_lens( { value => 'x', std_dev => 0 } ) }, 'non-number value' );
ok( dies { thin_lens( { value => 0.1 } ) },               'missing std_dev' );

# Given a plain call, when it runs, then the result is the plain result.
is( thin_lens(0.1)->{c}, -10, 'plain call' );

# Given a measured focal length, when the call runs, then value, std_dev and gradient agree.
my $r = thin_lens( { value => 0.1, std_dev => 0.001 } );
ok( abs( $r->{value}{c} + 10 ) < 1e-9,        'value' );
ok( abs( $r->{std_dev}{c} - 0.1 ) < 1e-9,     'std_dev' );
ok( abs( $r->{gradient}[2][0] - 100 ) < 1e-6, 'gradient c by focal_length' );
my $exact = thin_lens( { value => 0.1, std_dev => 0 } );
is( $exact->{std_dev}{c}, 0, 'all-exact result has zero deviation' );

# Given the reference table, when each function runs, then the gradient agrees at 1e-9.
my @rows = do {
    my @all;
    if ( open my $fh, '<', "$Bin/../../tests/data/uncertain_reference.tsv" ) {
        @all = <$fh>;
        close $fh or croak "reference table: $!";
    }
    @all;
};
my %table = map { $_->[0] => $_ } @Math::RiceMath::Paraxial::FFI::TABLE;
for my $line (@rows) {
    chomp $line;
    my ( $function, $output, $x, $grad ) = split /\t/x, $line;
    my $row    = $table{$function} or next;
    my $layout = $U->can('layout')->( $function, $row );
    my @x      = split /;/x, $x;
    my @args;
    for my $param ( @{ $layout->{params} } ) {
        my ( $name, $kind ) = @{$param};
        if ( $kind eq 'f' ) { push @args, { value => shift(@x), std_dev => 0.001 }; next }
        push @args,
            { map { $_ => { value => shift(@x), std_dev => 0.001 } }
                @{ $Math::RiceMath::Paraxial::FFI::FIELDS{$kind} } };
    }
    my $got     = Math::RiceMath::Paraxial->can($function)->(@args);
    my ($index) = grep { $layout->{names}[$_] eq $output } 0 .. $#{ $layout->{names} };
    my @want    = split /;/x, $grad;
    for my $j ( 0 .. $#want ) {
        my $g = $got->{gradient}[$index][$j];
        ok( abs( $g - $want[$j] ) <= 1e-9 * ( abs( $want[$j] ) + 1e-12 ) + 1e-12,
            "$function $output $j" );
    }
}

# Given two correlated inputs, when the gradient is used, then the correlated deviation follows from it.
my $img = thin_lens_image( { value => 0.1, std_dev => 0.001 }, { value => 0.2, std_dev => 0.001 } );
my @g   = @{ $img->{gradient}[0] };
ok( abs( abs( $g[0] * 0.001 + $g[1] * 0.001 ) - 0.003 ) < 1e-9, 'correlated deviation' );

# Given a measured input and exact mode orders, when called, then the value has the plain bits and orders stay exact.
my $hg = gouy_phase_hermite_gauss( 0.5, { value => 1, std_dev => 0.01 }, 2, 1 );
is( $hg->{value},
    gouy_phase_hermite_gauss( 0.5, 1, 2, 1 ),
    'hermite_gauss measured value equals plain'
);
ok( abs( $hg->{std_dev} - 0.016 ) < 1e-12, 'hermite_gauss measured std_dev' );
my $lg = gouy_phase_laguerre_gauss( { value => 0.5, std_dev => 0.01 }, 1, 1, -2 );
is( $lg->{value},
    gouy_phase_laguerre_gauss( 0.5, 1, 1, -2 ),
    'laguerre_gauss measured value equals plain'
);
my $m2 = rayleigh_range_m2( { value => 0.001, std_dev => 1e-5 }, 1e-6, 1, 2 );
is( $m2->{value}, rayleigh_range_m2( 0.001, 1e-6, 1, 2 ), 'm2 measured value equals plain' );

# Given an invalid input, when a new function is called, then it throws InvalidInput naming the field.
my $low = dies { rayleigh_range_m2( 0.001, 1e-6, 1, 0.5 ) };
ok( ref $low && $low->isa($input) && $low->field eq 'm2', 'm2 below 1 names m2' );
$low = dies { gouy_phase_hermite_gauss( -1, 1, 2, 1 ) };
ok( ref $low && $low->isa($input) && $low->field eq 'rayleigh_range',
    'negative range names rayleigh_range' );
$low = dies { gouy_phase_laguerre_gauss( { value => -1, std_dev => 0.1 }, 1, 1, 2 ) };
ok( ref $low && $low->isa($input), 'measured invalid range throws InvalidInput' );
done_testing;
1;
