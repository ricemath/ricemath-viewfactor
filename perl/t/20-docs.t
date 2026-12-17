package main;

use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use File::Spec;
use FindBin qw($Bin);
use lib "$Bin/lib";
use Replay;

plan( skip_all => 'repository checkout required' )
    if !-e File::Spec->catfile( $Bin, File::Spec->updir, File::Spec->updir, '.git' );
my $skip = Replay::library_skip_reason();
plan( skip_all => $skip ) if defined $skip;
require Math::RiceMath::Viewfactor;

sub read_text {
    my ($path) = @_;
    open my $fh, '<', $path or croak "$path: $!";
    my $text = do { local $/ = undef; <$fh> };
    close $fh or croak "$path: $!";
    return $text;
}

my $root   = File::Spec->catdir( $Bin, File::Spec->updir, File::Spec->updir );
my $doc    = read_text( File::Spec->catfile( $root, 'docs', 'perl.md' ) );
my $script = File::Spec->catfile( $root, 'perl', 'examples', 'example.pl' );

# Given the document, when compared with the example, then its Perl block is exact.
my $mark = qr/<!--\ expected\ output\ of\ perl\/examples\/example.pl\ -->/msx;
my ($code) = $doc =~ / ^```perl\n ((?:(?!```).)*) ^```\n\n $mark /msx;
is( $code, read_text($script), 'document Perl block equals the example script' );

# Given each optional export, when reading the Functions section, then its name is present.
my ($api) = $doc =~ / ^\#\#\ Functions\n (.*?) ^\#\#\ Errors /gmsx;
for my $name (@Math::RiceMath::Viewfactor::EXPORT_OK) {
    like( $api, qr/`\Q$name\E`/msx, "API documents $name" );
}

# Given a run, when checking the marked text block, then every output line agrees.
my $marker = q{<!-- expected output of perl/examples/example.pl -->};
my ($expected) = $doc =~ /^\Q$marker\E\n```text\n(.*?)^```\n/msx;
ok( defined $expected, 'marked expected output block exists' );
open my $run, '-|', $^X, '-I' . File::Spec->catdir( $root, 'perl', 'lib' ), $script
    or croak "example: $!";
my @actual = <$run>;
ok( close($run), 'example exits successfully' );
my @expected = split /\n/msx, $expected // q{};
is( scalar @actual, scalar @expected, 'example output line count' );

for my $i ( 0 .. $#expected ) {
    chomp $actual[$i] if defined $actual[$i];
    is( $actual[$i], $expected[$i], 'example output line ' . ( $i + 1 ) );
}

done_testing;

1;
