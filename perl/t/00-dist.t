package main;

use 5.020;
use strict;
use warnings;

use Carp       qw(croak);
use English    qw(-no_match_vars);
use File::Find qw(find);
use FindBin    qw($Bin);
require Test2::V0;
Test2::V0->import;

my $dist = "$Bin/..";

sub read_text {
    my ($path) = @_;
    open my $handle, '<', $path or croak "Cannot open $path: $OS_ERROR";
    local $INPUT_RECORD_SEPARATOR = undef;
    my $text = <$handle>;
    close $handle or croak "Cannot close $path: $OS_ERROR";
    return $text;
}

# Given the source dist, when inventoried, then MANIFEST lists exactly its files.
my @files;
find(
    {   no_chdir => 1,
        wanted   => sub {
            return if !-f $File::Find::name;
            my $path = $File::Find::name;
            $path =~ s{\A\Q$dist/\E}{}xms;
            push @files, $path;
        },
    },
    $dist,
);
my @manifest = split /\n/xms, read_text("$dist/MANIFEST");
is( [ sort @files ], [ sort @manifest ], 'MANIFEST lists every distribution file once' );
for my $path (@manifest) {
    ok( -f "$dist/$path", "MANIFEST entry exists: $path" );
}

# Given the source module, when loaded, then its version matches the Rust package.
require Math::RiceMath::Paraxial;
pass('module loads');
my ($cargo_version) = read_text("$dist/../Cargo.toml") =~ /^version\s*=\s*"([^"]+)"/xms;
ok( defined $cargo_version, 'Cargo package version found' );
is $Math::RiceMath::Paraxial::VERSION,    $cargo_version, 'version matches Cargo.toml';
is \@Math::RiceMath::Paraxial::EXPORT_OK, [],             'initial export list is empty';

done_testing();

1;
