package main;

use 5.020;
use strict;
use warnings;

use Carp       qw(croak);
use English    qw(-no_match_vars);
use File::Find qw(find);
use FindBin    qw($Bin);
use File::Spec;
use File::Temp qw(tempdir);
use Pod::Checker;
require Test2::V0;
Test2::V0->import;

my $root = File::Spec->catdir( $Bin, File::Spec->updir );
my $lib  = File::Spec->catdir( $root, 'lib' );
my $main = File::Spec->catfile( $lib, qw(Math RiceMath Paraxial.pm) );

sub read_text {
    my ($path) = @_;
    open my $handle, '<', $path or croak "Cannot open $path: $OS_ERROR";
    local $INPUT_RECORD_SEPARATOR = undef;
    my $text = <$handle>;
    close $handle or croak "Cannot close $path: $OS_ERROR";
    return $text;
}

# Given every .pm file under lib, when Pod::Checker runs, then it finds 0 errors and 0 warnings.
my @modules;
find( { wanted => sub { push @modules, $File::Find::name if /[.]pm\z/xms }, no_chdir => 1 },
    $lib );
ok( scalar @modules, 'found modules under lib' );
for my $file ( sort @modules ) {
    my $checker = Pod::Checker->new( -warnings => 2 );
    open my $null, '>', File::Spec->devnull or croak "Cannot open null device: $OS_ERROR";
    $checker->parse_from_file( $file, $null );
    close $null or croak "Cannot close null device: $OS_ERROR";
    is( [ $checker->num_errors, $checker->num_warnings ], [ 0, 0 ], "podchecker clean: $file" );
}

# Given the main module, when its headings are read, then the 13 sections are in order.
my $source = read_text($main);
my @want   = (
    'NAME',        'VERSION',                    'SYNOPSIS',
    'DESCRIPTION', 'INSTALLATION',               'EXPORTS',
    'FUNCTIONS',   'ERRORS',                     'NUMBER TYPES AND ACCURACY',
    'SEE ALSO',    'SUPPORT',                    'AUTHOR',
    'COPYRIGHT AND LICENSE',
);
my @have = $source =~ /^=head1[ ]+(.+?)[ ]*$/xmsg;
is( \@have, \@want, 'the 13 head1 sections are in order' );
like( $source, qr{https://justanyone[.]com}xms, 'the copyright names the author site' );

# Given the export list, when the POD is read, then each function has a documented head2.
require Math::RiceMath::Paraxial;
my ($functions) = $source =~ /^=head1[ ]+FUNCTIONS\n(.*?)^=head1[ ]/xmsg;
my %doc;
while ( $functions =~ /^=head2[ ]+(\w+)[ ]*\n(.*?)(?=^=head[12][ ]|\z)/xmsg ) { $doc{$1} = $2; }
my @exports = @Math::RiceMath::Paraxial::EXPORT_OK;
ok( scalar @exports, 'the module has exports' );
for my $name ( sort @exports ) {
    ok( defined $doc{$name} && $doc{$name} =~ /\S/xms, "documented: $name" );
}

# Given the SYNOPSIS code, when it runs with this perl, then it exits 0 and prints text.
my ($synopsis) = $source =~ /^=head1[ ]+SYNOPSIS\n(.*?)^=head1[ ]/xmsg;
my $code = join "\n", map { s/\A[ ]{4}//xmsr } grep { /\A[ ]{4}|\A\z/xms } split /\n/xms, $synopsis;
like( $code, qr/\bprintf?\b/xms, 'the SYNOPSIS prints' );
unlike( $code, qr/\$VERSION/xms, 'the SYNOPSIS does not only print the version' );
my $dir    = tempdir( CLEANUP => 1 );
my $script = File::Spec->catfile( $dir, 'synopsis.pl' );
open my $out, '>', $script or croak "Cannot write $script: $OS_ERROR";
print {$out} $code, "\n" or croak "Cannot write $script: $OS_ERROR";
close $out or croak "Cannot close $script: $OS_ERROR";

my $have_lib = eval { Math::RiceMath::Paraxial::find_library(); 1 };
SKIP: {
    skip( 'no native library on this machine', 2 ) if !$have_lib;
    my $output = qx{"$EXECUTABLE_NAME" "-I$lib" "$script" 2>&1};
    is( $CHILD_ERROR, 0, 'the SYNOPSIS exits 0' );
    like( $output, qr/\S/xms, 'the SYNOPSIS prints non-empty output' );
}

# Given the distribution, when Changes is read, then it names the current version.
my $changes = File::Spec->catfile( $root, 'Changes' );
ok( -f $changes, 'Changes exists' );
my $version = $Math::RiceMath::Paraxial::VERSION =~ s/\Av//xmsr;
like( read_text($changes), qr/\bv?\Q$version\E\b/xms, 'Changes mentions the version' );

done_testing();
