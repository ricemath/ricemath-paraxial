package main;

use 5.020;
use strict;
use warnings;

use Carp       qw(croak);
use English    qw(-no_match_vars);
use File::Temp ();
use FindBin    qw($Bin);
use IPC::Open3 qw(open3);
use Symbol     qw(gensym);
use lib "$Bin/../lib";
require Test2::V0;
Test2::V0->import;
require Math::RiceMath::Paraxial;

my $root   = "$Bin/../..";
my $script = "$root/perl/examples/example.pl";
my $marker = '<!-- expected output of perl/examples/example.pl -->';

sub read_text {
    my ($path) = @_;
    open my $handle, '<', $path or croak "Cannot open $path: $OS_ERROR";
    local $INPUT_RECORD_SEPARATOR = undef;
    my $text = <$handle>;
    close $handle or croak "Cannot close $path: $OS_ERROR";
    return $text;
}

sub capture {
    my (@command) = @_;
    my $err       = gensym;
    my $pid       = open3( my $in, my $out, $err, @command );
    close $in or croak "Cannot close stdin: $OS_ERROR";
    local $INPUT_RECORD_SEPARATOR = undef;
    my $output = <$out>;
    my $errors = <$err>;
    close $out or croak "Cannot close stdout: $OS_ERROR";
    close $err or croak "Cannot close stderr: $OS_ERROR";
    waitpid $pid, 0;
    return ( $output // q{}, $errors // q{}, $CHILD_ERROR );
}

my $document = read_text("$root/docs/perl.md");
my $source   = read_text($script);

# Given the document, when its example blocks are read, then the checked script equals the script.
my $fence    = q{```};
my $perl_pat = qr/\Q$fence\Eperl\n((?:(?!\Q$fence\E).)*)\Q$fence\E\n\n/xms;
my $text_pat = qr/(?:\Q$marker\E\n)?\Q$fence\Etext\n(.*?)\Q$fence\E/xms;
my $pair     = qr/$perl_pat$text_pat/xms;
my @examples = $document =~ /$pair/gxms;
ok( @examples >= 2 * 42, 'the page has an example for each function' );
my @script_blocks = grep { $_ eq $source } @examples;
is( scalar @script_blocks, 1, 'one perl block equals the script' );
my @markers = $document =~ /\Q$marker\E/gxms;
is( scalar @markers, 1, 'one expected-output marker' );

# Given each example block, when it runs, then each output line matches the block after it.
my $tmp   = File::Temp->newdir();
my $count = 0;
while ( my ( $code, $expected ) = splice @examples, 0, 2 ) {
    $count++;
    my $file = "$tmp/example$count.pl";
    open my $out_handle, '>', $file or croak "Cannot write $file: $OS_ERROR";
    print {$out_handle} $code or croak "Cannot write $file: $OS_ERROR";
    close $out_handle         or croak "Cannot close $file: $OS_ERROR";
    my ( $output, $errors, $status ) = capture( $EXECUTABLE_NAME, "-I$root/perl/lib", $file );
    is( $status, 0,   "example $count exits 0" ) or diag($errors);
    is( $errors, q{}, "example $count writes no stderr" );
    my @got  = split /\n/xms, $output   // q{};
    my @want = split /\n/xms, $expected // q{};
    is( scalar @got, scalar @want, "example $count line count" );

    for my $index ( 0 .. $#want ) {
        is( $got[$index], $want[$index], "example $count line " . ( $index + 1 ) );
    }
}

# Given the document, when export names are read, then every @EXPORT_OK name appears.
for my $name (@Math::RiceMath::Paraxial::EXPORT_OK) {
    like( $document, qr/\b\Q$name\E\b/xms, "document names $name" );
}

done_testing();

1;
