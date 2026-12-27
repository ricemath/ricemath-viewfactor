package main;

use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use File::Spec;
use FindBin qw($Bin);

# Given the LICENSE of the distribution, when read, then it has the full Apache-2.0 and MIT texts.
my $licence = File::Spec->catfile( $Bin, File::Spec->updir, 'LICENSE' );
open my $fh, '<', $licence or croak "LICENSE: $!";
my $text = do { local $/ = undef; <$fh> };
close $fh or croak "LICENSE: $!";

my @lines = map {s/^\s+|\s+\z//gxr} split /\n/msx, $text;

ok( ( grep { $_ eq 'TERMS AND CONDITIONS FOR USE, REPRODUCTION, AND DISTRIBUTION' } @lines ),
    'LICENSE has the Apache-2.0 terms line' );
ok( ( grep { index( $_, 'Permission is hereby granted, free of charge' ) == 0 } @lines ),
    'LICENSE has the MIT permission line' );

done_testing;

1;
