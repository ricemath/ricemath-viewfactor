package main;

use strict;
use warnings;
use Test2::V0;
use File::Spec;
use FindBin qw($Bin);

# Given the LICENSE of the distribution, when read, then it has the full Apache-2.0 and MIT texts.
my $licence = File::Spec->catfile( $Bin, File::Spec->updir, 'LICENSE' );
open my $fh, '<', $licence or die "LICENSE: $!";
my $text = do { local $/ = undef; <$fh> };
close $fh or die "LICENSE: $!";

like(
    $text,
    qr/^\s*\QTERMS AND CONDITIONS FOR USE, REPRODUCTION, AND DISTRIBUTION\E\s*$/m,
    'LICENSE has the Apache-2.0 terms line'
);
like(
    $text,
    qr/^\QPermission is hereby granted, free of charge\E/m,
    'LICENSE has the MIT permission line'
);

done_testing;

1;
