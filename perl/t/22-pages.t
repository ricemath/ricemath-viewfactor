package main;

use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use File::Spec;
use FindBin qw($Bin);

plan( skip_all => 'repository checkout required' )
    if !-e File::Spec->catfile( $Bin, File::Spec->updir, File::Spec->updir, '.git' );

sub read_text {
    my ($path) = @_;
    open my $fh, '<', $path or croak "$path: $!";
    my $text = do { local $/ = undef; <$fh> };
    close $fh or croak "$path: $!";
    return $text;
}

my $root = File::Spec->catdir( $Bin,  File::Spec->updir, File::Spec->updir );
my $lib  = File::Spec->catdir( $root, 'perl',            'lib' );
my $page = read_text( File::Spec->catfile( $root, 'docs', 'perl.md' ) );
my $go   = read_text( File::Spec->catfile( $root, 'go',   'README.md' ) );
( $page, undef ) = split /^\#\#\ Technical\ notes$/msx, $page, 2;

# Given the page, when its blocks are paired, then each Perl block has a text block after it.
my @pairs;
my $note = qr/(?:<!--[^\n]*-->\n)?/msx;

# A code block must stop at its own closing fence, including import-only blocks.
while ( $page =~ /^```perl\n((?:(?!^```).)*?)^```\n\n${note}```text\n(.*?)^```\n/gmsx ) {
    push @pairs, [ $1, $2 ];
}
ok( @pairs >= 47, 'two quick start programs and 45 function examples' ) or diag scalar @pairs;

# Given each section, when it is read, then it has the seven parts.
my @names = $page =~ /^\#\#\#\ `(\w+)`$/gmsx;
is( scalar @names, 45, 'one section for each of the 45 functions' );
for my $name (@names) {
    my ($section) = $page =~ /^\#\#\#\ `\Q$name\E`\n(.*?)(?=^\#\#\#\ |^\#\#\ )/msx;
    for my $label ( 'In plain words', 'Call', 'Inputs', 'Result', 'Errors', 'Example', 'Method' ) {
        like( $section, qr/\*\*\Q$label\E:\*\*/msx, "$name has $label" );
    }
}

my $have_ffi = eval { require FFI::Platypus; FFI::Platypus->VERSION('2.00'); 1 };
my $have_lib = $have_ffi
    && eval { require Math::RiceMath::Viewfactor::FFI; Math::RiceMath::Viewfactor::FFI::library(); 1 };

SKIP: {
    skip 'FFI::Platypus 2.00 is not installed',              scalar @pairs if !$have_ffi;
    skip 'C library not found: set RICEMATH_VIEWFACTOR_LIB', scalar @pairs if !$have_lib;

    # Given each example, when it runs, then its output equals the text block after it.
    my $i = 0;
    for my $pair (@pairs) {
        $i++;
        open my $run, '-|', $^X, "-I$lib", '-e', $pair->[0] or croak "run: $!";
        my $out = do { local $/ = undef; <$run> };
        ok( close($run), "example $i exits successfully" );
        is( $out, $pair->[1], "example $i output" );
    }
}

# Given the Go page, when its values are compared, then the Perl page shows the same numbers
# (replay without the C library: the Go package checks its own page by running it).
my %go_out;
while ( $go =~ /^\#\#\#\ `(\w+)`\n.*?```text\n(.*?)```/gmsx ) { $go_out{ lc $1 } = $2 }
for my $name (@names) {
    my ($section) = $page    =~ /^\#\#\#\ `\Q$name\E`\n(.*?)(?=^\#\#\#\ |^\#\#\ )/msx;
    my ($shown)   = $section =~ /```text\n(.*?)```/msx;
    ( my $key = $name ) =~ s/_//gmsx;
    my $want = $go_out{$key};
    ok( defined $want, "$name has a Go value" ) or next;
    my @p = split /\n/msx, $shown;
    my @g = split /\n/msx, $want;
    if ( @p == 1 ) {
        is( $p[0], $g[0], "$name values equal the Go values" );
        next;
    }
    ( my $p64 = $p[0] ) =~ s/^f64/float64/msx;
    is( $p64, $g[0], "$name f64 value equals the Go value" );
    my ($pv) = $p[1] =~ /(\S+)$/msx;
    my ($gv) = $g[1] =~ /(\S+)$/msx;
    ok( abs( $pv - $gv ) < 1e-4, "$name f32 value is within 1e-4 of the Go value" );
}

done_testing;

1;
