package main;

use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use File::Spec;
use File::Temp qw(tempdir);
use Math::RiceMath::Viewfactor::FFI;

my $dir   = tempdir( CLEANUP => 1 );
my @names = Math::RiceMath::Viewfactor::FFI::library_names();
my $own   = File::Spec->catfile( $dir, $names[0] );
my $other = File::Spec->catfile( $dir, 'libricemath_other_capi.so' );
for my $path ( $own, $other ) {
    open my $file, '>', $path or croak "$path: $!";
    close $file or croak "$path: $!";
}

# Given several Alien libraries, when searching, then only viewfactor is selected.
{
    local $INC{'Alien/RiceMath.pm'} = __FILE__;
    local *Alien::RiceMath::dynamic_libs = sub { return ( $other, $own ); };
    is( Math::RiceMath::Viewfactor::FFI::alien_path( \@names ),
        $own, 'dynamic_libs selects viewfactor after another module' );
}

# Given only another module, when loading, then the next loader step is used.
{
    local $INC{'Alien/RiceMath.pm'}                       = __FILE__;
    local $ENV{RICEMATH_VIEWFACTOR_LIB}                   = q{};
    local *Alien::RiceMath::dynamic_libs                  = sub { return ($other); };
    local *Math::RiceMath::Viewfactor::FFI::checklib_path = sub { return $own; };
    is( Math::RiceMath::Viewfactor::FFI::alien_path( \@names ),
        undef, 'another module is rejected' );
    is( Math::RiceMath::Viewfactor::FFI::library(), $own, 'loader continues after rejection' );
}

# Given library_for, when searching, then it receives the exact module name.
{
    local $INC{'Alien/RiceMath.pm'} = __FILE__;
    local *Alien::RiceMath::library_for = sub {
        is( [@_], [ 'Alien::RiceMath', 'ricemath_viewfactor_capi' ], 'library_for arguments' );
        return $own;
    };
    local *Alien::RiceMath::dynamic_libs = sub { croak 'dynamic_libs must not run'; };
    is( Math::RiceMath::Viewfactor::FFI::alien_path( \@names ),
        $own, 'library_for takes precedence' );
}

# Given a wrong or missing library_for result, when searching, then Alien is skipped.
for my $path ( $other, File::Spec->catfile( $dir, 'missing', $names[0] ), undef ) {
    local $INC{'Alien/RiceMath.pm'} = __FILE__;
    local *Alien::RiceMath::library_for = sub { return $path; };
    is( Math::RiceMath::Viewfactor::FFI::alien_path( \@names ),
        undef, 'library_for must name an existing viewfactor library' );
}

# Given an Alien exception, when loading, then the remaining loader steps still run.
for my $method (qw(dynamic_libs library_for)) {
    local $INC{'Alien/RiceMath.pm'}                       = __FILE__;
    local $ENV{RICEMATH_VIEWFACTOR_LIB}                   = q{};
    local *Alien::RiceMath::dynamic_libs                  = sub { croak 'Alien failed'; };
    local *Math::RiceMath::Viewfactor::FFI::checklib_path = sub { return $own; };
    if ( $method eq 'library_for' ) {
        local *Alien::RiceMath::library_for = sub { croak 'Alien failed'; };
        is( Math::RiceMath::Viewfactor::FFI::library(), $own, 'library_for failure continues' );
    }
    else {
        is( Math::RiceMath::Viewfactor::FFI::library(), $own, 'dynamic_libs failure continues' );
    }
}

# Given no Alien module, when an explicit library is set, then it is used directly.
{
    local $INC{'Alien/RiceMath.pm'}     = undef;
    local $ENV{RICEMATH_VIEWFACTOR_LIB} = $own;
    is( Math::RiceMath::Viewfactor::FFI::library(), $own, 'override works without Alien' );
}

done_testing;

1;
