package main;

use strict;
use warnings;
use Test2::V0;
use FindBin qw($Bin);
use lib "$Bin/lib";
use Replay;

my $skip = Replay::library_skip_reason();
plan( skip_all => $skip ) if defined $skip;
require Math::RiceMath::Viewfactor;

# Given each cone and frustum sub, then f32 agrees with f64 (10-replay.t checks f64 vs Rust).
for my $case (
    [ 'cone_lateral_to_base',       0.5 ],
    [ 'cone_lateral_to_lateral',    0.5 ],
    [ 'frustum_end_to_lateral',     1, 2, 1 ],
    [ 'frustum_lateral_to_end',     1, 2, 1 ],
    [ 'frustum_lateral_to_lateral', 1, 2, 1 ],
    )
{
    my ( $name, @args ) = @{$case};
    my $reason = Replay::missing_function_reason($name);
    SKIP: {
        skip( $reason, 2 ) if defined $reason;
        my $double = Math::RiceMath::Viewfactor->can($name);
        my $single = Math::RiceMath::Viewfactor->can("${name}_f32");
        ok( abs( $double->(@args) - $single->(@args) ) < 1e-6, "$name f32 agrees with f64" );
        my $error = dies { $single->( (-1) x @args ) };
        isa_ok( $error, ['Math::RiceMath::Viewfactor::Error::InvalidInput'], "$name refuses -1" );
    }
}

done_testing;

1;
