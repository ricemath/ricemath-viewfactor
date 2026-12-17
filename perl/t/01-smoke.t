package main;

use strict;
use warnings;
use Test2::V0;
use FindBin qw($Bin);
use lib "$Bin/lib";
use Replay;
use Math::RiceMath::Viewfactor::FFI;

# Given each platform name, when listing library files, then the extension matches.
is( [ Math::RiceMath::Viewfactor::FFI::library_names('MSWin32') ],
    [ 'ricemath_viewfactor_capi.dll', 'libricemath_viewfactor_capi.dll' ],
    'Windows names'
);
is( [ Math::RiceMath::Viewfactor::FFI::library_names('darwin') ],
    ['libricemath_viewfactor_capi.dylib'],
    'macOS name'
);
is( [ Math::RiceMath::Viewfactor::FFI::library_names('linux') ],
    ['libricemath_viewfactor_capi.so'],
    'Linux name'
);

# Given a Windows search, when listing directories, then PATH is included.
{
    local $ENV{PATH} = 'C:\\one;C:\\two';
    my @dirs = Math::RiceMath::Viewfactor::FFI::search_dirs('MSWin32');
    ok( ( grep { $_ eq 'C:\\two' } @dirs ), 'Windows search includes PATH' );
}

# Given a missing RICEMATH_VIEWFACTOR_LIB, when loading, then LibraryNotFound names it.
{
    local $ENV{RICEMATH_VIEWFACTOR_LIB} = '/nonexistent/ricemath/library.so';
    my $error = dies { Math::RiceMath::Viewfactor::FFI::library() };
    isa_ok( $error, ['Math::RiceMath::Viewfactor::Error::LibraryNotFound'], 'error class' );
    like( "$error", qr/RICEMATH_VIEWFACTOR_LIB/msx,            'message names the variable' );
    like( "$error", qr{/nonexistent/ricemath/library[.]so}msx, 'message names the missing path' );
}

# Given no library anywhere, when loading, then the message names the release page.
{
    local $ENV{RICEMATH_VIEWFACTOR_LIB} = q{};
    local $ENV{LD_LIBRARY_PATH}         = q{};
    my $found = eval { Math::RiceMath::Viewfactor::FFI::library() };
    if ( !defined $found ) {
        like(
            "$@",
            qr{https://github[.]com/ricemath/ricemath-viewfactor/releases}msx,
            'message names the release page'
        );
    }
}

# Given the native library, when calling public functions, then values are finite.
my $live = Math::RiceMath::Viewfactor::FFI::available() && eval {
    Math::RiceMath::Viewfactor::FFI::library();
    1;
};
if ( !$live ) {
    diag 'live FFI calls skipped: ' . ( Replay::library_skip_reason() // 'library did not load' );
}
else {
    require Math::RiceMath::Viewfactor;
    Math::RiceMath::Viewfactor->import(qw(coaxial_disks parallel_strips reciprocity));
    my $f = Math::RiceMath::Viewfactor::coaxial_disks( 1.0, 1.0, 1.0 );
    ok( $f > 0 && $f < 1, 'coaxial_disks is a view factor' );
    $f = Math::RiceMath::Viewfactor::parallel_strips( 1.0, 1.0 );
    ok( $f > 0 && $f < 1, 'parallel_strips is a view factor' );
    $f = Math::RiceMath::Viewfactor::reciprocity( 0.5, 1.0, 2.0 );
    ok( $f > 0, 'reciprocity is positive' );
}

done_testing;

1;
