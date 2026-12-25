package Math::RiceMath::Paraxial::Uncertain;
use 5.020;
use strict;
use warnings;
use Carp         qw(carp croak);
use Scalar::Util qw(blessed looks_like_number);
use Math::RiceMath::Paraxial::Error;

# Output names of the functions that give a list; every other result is a number or a record.
my %LIST_NAMES = (
    mode_matching_distances => [qw(distance_in distance_out)],
    mirror_spot_radii       => [qw(spot_1 spot_2)],
);

# Mode orders are exact integers: C takes them after the three arrays, with no deviation.
my %INTEGER_KIND     = ( u => 'uint32', i => 'sint32' );
my $NOTE_NEAR_LIMIT  = 1;
my $NOTE_UNAVAILABLE = 2;
my $OUT_BYTES        = 24;                                 # value, std_dev, note, padding
my $UNCERTAIN_TEXT
    = 'a RiceMath Uncertain object loses the correlation between inputs; pass { value => ..., std_dev => ... } records, or use the gradient of the result to propagate correlated inputs';

sub fail {
    my ( $field, $reason ) = @_;
    return Math::RiceMath::Paraxial::Error::InvalidInput->throw(
        { kind_name => 'invalid_input', field => $field, reason => $reason } );
}

# True for an object of the RiceMath Uncertain kind: it holds its own deviation under another name.
sub is_uncertain_object {
    my ($arg) = @_;
    return 0 if !ref $arg;
    return 1 if blessed($arg) && $arg->isa('RiceMath::Uncertain');
    return 1 if blessed($arg) && ref($arg) =~ /Uncertain/xms;
    return 0 if ref $arg ne 'HASH' || exists $arg->{std_dev};
    return scalar grep { exists $arg->{$_} } qw(nominal sigma uncertainty);
}

# True for a measured record: a hash with a value and a std_dev, nothing else.
sub is_record {
    my ($arg) = @_;
    return
        ref $arg eq 'HASH' && !blessed($arg) && ( exists $arg->{std_dev} || exists $arg->{value} );
}

# One input: give the value and the deviation, in argument order. A plain number is exact.
sub measured_pair {
    my ( $arg, $label ) = @_;
    fail( $label, $UNCERTAIN_TEXT ) if is_uncertain_object($arg);
    if ( is_record($arg) ) {
        for my $key ( keys %{$arg} ) {
            fail( $label, "unknown key $key; a measured input has value and std_dev" )
                if $key ne 'value' && $key ne 'std_dev';
        }
        fail( 'std_dev', "$label needs a std_dev" )
            if !defined $arg->{std_dev}
            || ref $arg->{std_dev}
            || !looks_like_number( $arg->{std_dev} );
        fail( $label, 'must be a number' )
            if !defined $arg->{value} || ref $arg->{value} || !looks_like_number( $arg->{value} );
        return ( $arg->{value} + 0, $arg->{std_dev} + 0 );
    }
    fail( $label, 'must be a number' ) if !defined $arg || ref $arg || !looks_like_number($arg);
    return ( $arg + 0, 0 );
}

# True when a measured record or an Uncertain object is in the arguments. Plain numbers end it at once.
sub needs_uncertainty {
    my ( $kinds, @args ) = @_;
    for my $i ( 0 .. $#args ) {
        my $arg = $args[$i];
        next     if !ref $arg && defined $kinds->[$i] && $kinds->[$i] eq 'f';
        next     if !defined $kinds->[$i];
        return 1 if blessed($arg) || ( $kinds->[$i] eq 'f' && ref $arg );
        next     if ref $arg ne 'HASH';
        return 1 if is_record($arg) || is_uncertain_object($arg) || grep {ref} values %{$arg};
    }
    return 0;
}

# The input names in argument order and the output layout of one function of the table.
sub layout {
    my ( $name, $row ) = @_;
    my @params = map { [ split /:/xms ] } split /,/xms, $row->[1];
    my @inputs;
    for my $param (@params) {
        my ( $pname, $kind ) = @{$param};
        next if $INTEGER_KIND{$kind};
        push @inputs, $kind eq 'f' ? $pname : map {"$pname.$_"}
            @{ $Math::RiceMath::Paraxial::FFI::FIELDS{$kind} };
    }
    my @outputs = split /,/xms, $row->[2];
    my @names
        = @outputs > 1       ? @{ $LIST_NAMES{$name} }
        : $outputs[0] eq 'f' ? ('value')
        :                      @{ $Math::RiceMath::Paraxial::FFI::FIELDS{ $outputs[0] } };
    return {
        kinds  => [ map { $_->[1] } @params ],
        params => \@params,
        inputs => \@inputs,
        names  => \@names,
        list   => scalar( @outputs > 1 )
    };
}

# Put the flat outputs back in the shape of the plain result.
sub shape {
    my ( $layout, $flat ) = @_;
    my $names = $layout->{names};
    return $flat->[0]   if @{$names} == 1 && !$layout->{list} && $names->[0] eq 'value';
    return [ @{$flat} ] if $layout->{list};
    return { map { $names->[$_] => $flat->[$_] } 0 .. $#{$names} };
}

sub run {
    my ( $name, $layout, $native, @args ) = @_;
    croak "Wrong argument count for $name" if @args != @{ $layout->{params} };
    my ( @values, @devs, @integers );
    for my $i ( 0 .. $#args ) {
        my ( $pname, $kind ) = @{ $layout->{params}[$i] };
        if ( $INTEGER_KIND{$kind} ) {

            # A mode order is exact: it goes to C as an integer and has no deviation.
            fail( $pname, 'must be an integer' )
                if !defined $args[$i] || ref $args[$i] || !looks_like_number( $args[$i] );
            push @integers, int $args[$i];
            next;
        }
        if ( $kind eq 'f' ) {
            my ( $v, $s ) = measured_pair( $args[$i], $pname );
            push @values, $v;
            push @devs,   $s;
            next;
        }
        fail( $pname, 'must be a record' ) if ref $args[$i] ne 'HASH' || blessed( $args[$i] );
        for my $field ( @{ $Math::RiceMath::Paraxial::FFI::FIELDS{$kind} } ) {
            my ( $v, $s ) = measured_pair( $args[$i]{$field}, "$pname.$field" );
            push @values, $v;
            push @devs,   $s;
        }
    }
    my ( $n, $m ) = ( scalar @values, scalar @{ $layout->{names} } );
    my $values = pack 'd*', @values;
    my $devs   = pack 'd*', @devs;
    my @out    = $layout->{list} ? ( ( "\0" x $OUT_BYTES ) x $m ) : ( "\0" x ( $OUT_BYTES * $m ) );
    my $grad   = "\0" x ( 8 * $m * $n );
    my $detail = Math::RiceMath::Paraxial::FFI::Detail->new;
    my @pointers = map { ( Math::RiceMath::Paraxial::FFI::scalar_to_buffer($_) )[0] } $values,
        $devs;
    my $null = 0;
    my $status
        = $native->call( @pointers, $null, @integers,
        ( map { ( Math::RiceMath::Paraxial::FFI::scalar_to_buffer($_) )[0] } @out, $grad ),
        $detail );
    Math::RiceMath::Paraxial::Error->from_detail( $status, $detail ) if $status;
    my @cells = unpack '(d d l x4)*', join q{}, @out;
    my ( @value, @std, @gradient, %unavailable, @near );

    for my $i ( 0 .. $m - 1 ) {
        my ( $v, $s, $note ) = @cells[ 3 * $i .. 3 * $i + 2 ];
        my @row  = unpack "x@{[ 8 * $i * $n ]} d$n", $grad;
        my $kind = $note & 255;
        my $pos  = ( $note >> 8 ) - 1;
        my $from = $pos >= 0 && $pos < $n ? $layout->{inputs}[$pos] : 'input';
        if ( $kind == $NOTE_UNAVAILABLE ) {
            $unavailable{ $layout->{names}[$i] } = "unavailable: jump near $from";
            ( $v, $s, @row ) = ( undef, undef, (undef) x $n );
        }
        elsif ( $kind == $NOTE_NEAR_LIMIT ) {
            push @near, "near_limit: $from (output $layout->{names}[$i])";
        }
        push @value,    $v;
        push @std,      $s;
        push @gradient, \@row;
    }
    carp "$name: $_" for @near;
    return {
        value       => shape( $layout, \@value ),
        std_dev     => shape( $layout, \@std ),
        gradient    => \@gradient,
        unavailable => \%unavailable,
        near_limit  => \@near
    };
}

# Wrap a plain binding: plain numbers keep the plain code, a measured record takes the shared calculation.
sub wrap {
    my ( $name, $row, $plain ) = @_;
    my $layout = layout( $name, $row );
    my $kinds  = $layout->{kinds};
    my $native;
    return sub {
        goto &{$plain} if !needs_uncertainty( $kinds, @_ );
        $native //= Math::RiceMath::Paraxial::FFI::library()->function(
            "rm_paraxial_${name}_propagate",
            [   ('opaque') x 3,
                ( map { $INTEGER_KIND{$_} } grep { $INTEGER_KIND{$_} } @{$kinds} ),
                ('opaque') x ( ( $layout->{list} ? scalar @{ $layout->{names} } : 1 ) + 1 ),
                'record(Math::RiceMath::Paraxial::FFI::Detail)*'
            ],
            'sint32'
        );
        return run( $name, $layout, $native, @_ );
    };
}
1;
__END__
=head1 NAME

Math::RiceMath::Paraxial::Uncertain - Measured inputs for the functions of Math::RiceMath::Paraxial

=head1 DESCRIPTION

Internal. Each plain function accepts C<< { value => $v, std_dev => $s } >> records mixed with plain
numbers. The record call returns a hash reference with C<value>, C<std_dev>, C<gradient>,
C<unavailable> and C<near_limit>. See F<docs/perl.md>.

=cut
