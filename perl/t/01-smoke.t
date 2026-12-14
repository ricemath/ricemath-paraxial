package main;
use 5.020;
use strict;
use warnings;
use English qw(-no_match_vars);
use File::Spec;
use File::Temp qw(tempdir);
use FindBin qw($Bin);
use lib "$Bin/../lib";
use version ();
require Test2::V0;
Test2::V0->import;
require Math::RiceMath::Paraxial;

# Given the CPAN version, when parsed strictly, then it is the release version.
is($Math::RiceMath::Paraxial::VERSION, 'v0.1.1', 'release version');
ok(version::is_strict($Math::RiceMath::Paraxial::VERSION), 'strict CPAN version');

# Given each platform, when names are requested, then its native suffix is used.
is([Math::RiceMath::Paraxial::_library_names('MSWin32')],
    [qw(ricemath_paraxial_capi.dll libricemath_paraxial_capi.dll)], 'Windows names');
is([Math::RiceMath::Paraxial::_library_names('darwin')],
    ['libricemath_paraxial_capi.dylib'], 'macOS name');
is([Math::RiceMath::Paraxial::_library_names('linux')],
    ['libricemath_paraxial_capi.so'], 'Linux name');

# Given an invalid override, when discovery runs, then it fails without fallback.
{
    local $ENV{RICEMATH_PARAXIAL_LIB} = File::Spec->catfile(tempdir(CLEANUP => 1), 'missing');
    my $found = eval { Math::RiceMath::Paraxial::_find_library() };
    my $error = $EVAL_ERROR;
    ok(!defined $found, 'missing override has no result');
    isa_ok($error, 'Math::RiceMath::Paraxial::Error::LibraryNotFound');
    like("$error", qr/RICEMATH_PARAXIAL_LIB/xms, 'names override');
    like("$error", qr{https://github[.]com/ricemath/ricemath-paraxial/releases}xms, 'release help');
}

# Given an installed library, when public functions run, then optical identities hold.
my $library = eval { Math::RiceMath::Paraxial::_find_library() };
my $error = $EVAL_ERROR;
SKIP: {
    if (!defined $library) {
        isa_ok($error, 'Math::RiceMath::Paraxial::Error::LibraryNotFound');
        diag("Native smoke calls skipped: $error");
        skip('native library is not installed', 3);
    }
    my $matrix = Math::RiceMath::Paraxial::propagation(2);
    is($matrix, {a => 1, b => 2, c => 0, d => 1}, 'free propagation');
    is(Math::RiceMath::Paraxial::determinant($matrix), 1, 'unit determinant');
    is(Math::RiceMath::Paraxial::trace_ray($matrix, {height => 1, slope => 0}),
        {height => 1, slope => 0}, 'parallel ray keeps height');
}
done_testing();
1;
