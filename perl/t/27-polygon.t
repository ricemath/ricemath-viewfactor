package main;

use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use FindBin qw($Bin);
use lib "$Bin/lib";
use Replay;

my $skip = Replay::library_skip_reason();
plan( skip_all => $skip ) if defined $skip;
require Math::RiceMath::Viewfactor;
my $path = "$Bin/../../tests/fixtures/polygon.tsv";
plan( skip_all => 'polygon oracle is only in the source checkout' ) if !-f $path;
open my $fh, '<', $path or croak "$path: $!";
my @lines = <$fh>;
close $fh or croak "$path: $!";
my $rows = 0;

# Given oracle polygons, when both Perl forms run, then values meet the oracle bounds.
for my $line (@lines) {
    next if $line !~ /\Apolygon_view_factor\t/msx;
    my @fields = split /\t/msx,  $line;
    my @a      = split /[ ]/msx, $fields[3];
    my @b      = split /[ ]/msx, $fields[4];
    for my $single ( 0, 1 ) {

        # Disk oracle coordinates are f64; replay other shapes after float rounding.
        next if $single && $fields[1] eq 'disk64';
        my $name = 'polygon_view_factor' . ( $single ? '_f32' : q{} );
        my $call = Math::RiceMath::Viewfactor->can($name);
        ok( $call, "$name is exported" );
        next if !$call;
        my @work = (0) x ( @a + @b + 6 );
        my $out
            = $call->( \@a, \@b, \@work, $single ? 1e-4 : 1e-8, $single ? 1e-5 : 1e-10, 40, 2048 );
        is( scalar @{$out}, 5, 'all C outputs' );
        ok( abs( $out->[0] - $fields[5] ) <= ( $single ? 1e-4 : $fields[2] ),
            "$name $fields[1] oracle" );
        ok( abs( $out->[0] * $out->[2] - $out->[1] * $out->[3] ) < 1e-4, 'reciprocity' );
    }
    $rows++;
}
is( $rows, 22, 'all polygon oracle rows' );
my $call = Math::RiceMath::Viewfactor->can('polygon_view_factor');
if ($call) {
    like( dies { $call->( [ 0, 0 ], [ (0) x 9 ], [ (0) x 20 ], 1e-8, 1e-10, 40, 2048 ) },
        qr/triples/msx, 'incomplete coordinate triples rejected' );
    my $error = dies { $call->( [ (0) x 3 ], [ (0) x 9 ], [ (0) x 18 ], 1e-8, 1e-10, 40, 2048 ) };
    isa_ok( $error, ['Math::RiceMath::Viewfactor::Error::InvalidInput'], 'short polygon' );
}
done_testing;

1;
