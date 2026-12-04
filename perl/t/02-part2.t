package main;
use 5.020;
use strict;
use warnings;
use Carp    qw(croak);
use English qw(-no_match_vars);
use FindBin qw($Bin);
require Test2::V0;
Test2::V0->import;
require Math::RiceMath::Paraxial;

sub text {
    my ($path) = @_;
    open my $fh, '<', $path or croak "Cannot read $path: $OS_ERROR";
    local $INPUT_RECORD_SEPARATOR = undef;
    my $value = <$fh>;
    close $fh or croak "Cannot close $path: $OS_ERROR";
    return $value;
}
my $root    = "$Bin/../..";
my $header  = text("$root/capi/include/ricemath_paraxial.h");
my @exports = $header =~ /int32_t\s+rm_paraxial_(\w+)\(/gxms;
@exports = grep { $_ ne 'error_kind' } @exports;
is( [ sort @Math::RiceMath::Paraxial::EXPORT_OK ],
    [ sort @exports ],
    'Given C exports, when bound, then all computations are available'
);
my $source  = text("$root/wasm/src/lib.rs");
my ($names) = $source =~ /FUNCTION_NAMES.*?=\s*\[(.*?)\];/xms;
my @names   = $names =~ /c"(\w+)"/gxms;
my %bound   = map { $_ => 1 } @exports;
my @missing
    = qw(rayleigh_range_m2 divergence_half_angle_m2 gouy_phase_hermite_gauss gouy_phase_laguerre_gauss achromat_powers matrix_power system_seidel);
is( [ sort grep { !$bound{$_} } @names ],
    [ sort @missing ],
    'Exact core functions not yet bound: C exports are missing'
);
my $pod = text("$root/perl/lib/Math/RiceMath/Paraxial.pm");
for my $name (@exports) { like( $pod, qr/\b\Q$name\E\b/xms, "POD covers $name" ); }
my @table;
@table = @Math::RiceMath::Paraxial::FFI::TABLE;
ok( scalar @Math::RiceMath::Paraxial::FFI::TABLE == 42, '42 function table rows' );
my %rows = map { $_->[0] => $_ } @table;
my ( %seen, %errors );

sub replay {

    # Given generated inputs, when called, then bits match one native Rust core run
    # (the gate's fixture_results example), not hand-entered reference values.
    for my $line ( split /\n/xms,
        text( $ENV{RICEMATH_PARAXIAL_RESULTS} // "$root/target/perl/fixture_results.tsv" ) )
    {
        next if $line !~ /^R\t/xms;
        my ( undef, $precision, $id, $case, $input, $output, $status, $field ) = split /\t/xms,
            $line;
        my $base = $names[$id];
        next if !$bound{$base};
        my $suffix = $precision eq 'f32' ? '_f32' : q{};
        my $name   = $base . $suffix;
        my @values = map { unpack 'd>', pack 'H*', $_ } split /;/xms, $input;
        my @args;

        for my $parameter ( split /,/xms, $rows{$base}[1] ) {
            my ( $argument, $kind ) = split /:/xms, $parameter;
            next if $kind eq 'size';
            if ( $argument eq 'elements' ) {
                my @matrices;
                while (@values) {
                    push @matrices, { map { $_ => shift @values } qw(a b c d) };
                }
                push @args, \@matrices;
            }
            elsif ( exists $Math::RiceMath::Paraxial::FFI::FIELDS{$kind} ) {
                push @args,
                    { map { $_ => shift @values }
                        @{ $Math::RiceMath::Paraxial::FFI::FIELDS{$kind} } };
            }
            else { push @args, shift @values; }
        }
        my $function = Math::RiceMath::Paraxial->can($name);
        my $result   = eval { $function->(@args) };
        my $error    = $EVAL_ERROR;
        if ($status) {
            my $kind = $status & 255;
            isa_ok( $error,
                'Math::RiceMath::Paraxial::Error::' . ( $kind == 1 ? 'InvalidInput' : 'NoValue' ) );
            is( [ $error->kind, $error->field ],
                [ $kind,        $field eq '-' ? q{} : $field ],
                "$case core detail"
            );
            is( $error->status,
                $kind + ( defined $error->position ? 256 * ( $error->position + 1 ) : 0 ),
                "$case C status encoding"
            );
            ok( length( $error->reason ) && length("$error"), "$case message" );
            $errors{$base}++;
            next;
        }
        is( $error, q{}, "$case succeeds" );
        my @actual
            = ref $result eq 'HASH'
            ? @{$result}{ @{ $Math::RiceMath::Paraxial::FFI::FIELDS{ $rows{$base}[2] } } }
            : ref $result eq 'ARRAY' ? @{$result}
            :                          ($result);
        my @expected = map { unpack 'd>', pack 'H*', $_ } split /;/xms, $output;
        my $format   = $suffix ? 'f*' : 'd*';
        is( unpack( 'H*', pack( $format, @actual ) ),
            unpack( 'H*', pack( $format, @expected ) ),
            "$name $case Rust bits"
        );
        $seen{$name}{$input} = 1;
    }
    return;
}
replay();
for my $name (@exports) {
    cmp_ok( scalar keys %{ $seen{$name} // {} }, '>=', 2, "$name has two distinct valid inputs" );
}
for my $name (qw(transform_q cardinal_points cavity_waist rayleigh_range)) {
    ok( $errors{$name}, "$name error covered" );
}
my $detail = Math::RiceMath::Paraxial::FFI::Detail->new(
    set            => 31,
    expected       => 64,
    found          => 65,
    index          => 3,
    expected_value => 1.5,
    found_value    => 2.5
);
my $threw = !eval { Math::RiceMath::Paraxial::Error->from_detail( 257, $detail ); 1; };
ok( $threw, 'Marked detail throws' );
my $numeric = $EVAL_ERROR;
is( [   $numeric->expected,       $numeric->found, $numeric->index,
        $numeric->expected_value, $numeric->found_value
    ],
    [ 64, 65, 3, 1.5, 2.5 ],
    'All marked numeric fields survive'
);

# Given each error kind and no argument, when copied, then its typed class survives.
for my $pair ( [ 2, 'NoValue' ], [ 3, 'NullPointer' ], [ 4, 'Panic' ], [ 5, 'UnknownError' ] ) {
    my $failed = !eval {
        Math::RiceMath::Paraxial::Error->from_detail( $pair->[0],
            Math::RiceMath::Paraxial::FFI::Detail->new );
        1;
    };
    ok( $failed, 'Nonzero status throws' );
    isa_ok( $EVAL_ERROR, "Math::RiceMath::Paraxial::Error::$pair->[1]" );
}
my $library_test
    = q{require Math::RiceMath::Paraxial; eval { Math::RiceMath::Paraxial::rayleigh_range(1,1,1) }; my $e = $@; exit(ref($e) eq 'Math::RiceMath::Paraxial::Error::LibraryNotFound' && "$e" =~ /RICEMATH_PARAXIAL_LIB/ && "$e" =~ /target/ ? 0 : 1)};
{
    local $ENV{RICEMATH_PARAXIAL_LIB} = "$root/target/nonexistent-paraxial-library";
    is( system( $EXECUTABLE_NAME, '-I', "$root/perl/lib", '-e', $library_test ),
        0, 'Missing override throws typed error naming both locations' );
}
done_testing();
1;
