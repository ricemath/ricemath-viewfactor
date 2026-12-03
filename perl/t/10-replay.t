package main;

use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use FindBin qw($Bin);
use lib "$Bin/lib";
use Replay;

my $path = $ENV{RICEMATH_VIEWFACTOR_RESULTS}
    or croak 'RICEMATH_VIEWFACTOR_RESULTS is not set: it names the native result file';

# Given native fixture results, when replayed, then status, bits and field agree.
my ( $rows, $end ) = Replay::read_table($path);
my ( $failures, $differences, $seen ) = Replay::compare_rows($rows);
note $_ for @{$differences};
note scalar( @{$rows} ) . " R lines replayed; $failures differences";
is( $failures, 0, 'every R line has equal status kind, result bits and detail field' );

# Given the result file, when counted, then END and every function are covered.
is( scalar @{$rows}, $end, 'R count equals END' );
for my $name ( Replay::names() ) {
    for my $precision (qw(f64 f32)) {
        ok( $seen->{"$precision:$name"}, "$precision $name has an R line" );
    }
}

done_testing;
1;
