package main;

use strict;
use warnings;
use Test2::V0;
use Math::RiceMath::Viewfactor ();

my $have_lib = eval {
    require FFI::Platypus;
    require Math::RiceMath::Viewfactor::FFI;
    Math::RiceMath::Viewfactor::FFI::library();
    1;
};
plan( skip_all => 'FFI::Platypus or the C library is not available' ) if !$have_lib;

# Given each cone and frustum sub, when called, then f32 agrees with f64 (which 10-replay.t
# compares with the Rust results).
for my $case (
    [ 'cone_lateral_to_base',       0.5 ],
    [ 'cone_lateral_to_lateral',    0.5 ],
    [ 'frustum_end_to_lateral',     1, 2, 1 ],
    [ 'frustum_lateral_to_end',     1, 2, 1 ],
    [ 'frustum_lateral_to_lateral', 1, 2, 1 ],
    )
{
    my ( $name, @args ) = @{$case};
    my $double = Math::RiceMath::Viewfactor->can($name);
    my $single = Math::RiceMath::Viewfactor->can("${name}_f32");
    ok( abs( $double->(@args) - $single->(@args) ) < 1e-6, "$name f32 agrees with f64" );
    my $error = dies { $double->( (-1) x @args ) };
    isa_ok( $error, ['Math::RiceMath::Viewfactor::Error::InvalidInput'], "$name refuses -1" );
}

done_testing;

1;
