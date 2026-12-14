package main;

use strict;
use warnings;

use Carp qw(croak);
use Test2::V0;
use File::Find;
use version ();
use File::Spec;
use FindBin qw($Bin);

my $root = File::Spec->catdir( $Bin, File::Spec->updir );

my %on_disk;
find(
    {   no_chdir => 1,
        wanted   => sub {
            return if !-f $_;
            my $rel = File::Spec->abs2rel( $_, $root );
            $on_disk{$rel} = 1;
        },
    },
    $root
);

my %listed;
open my $fh, '<', File::Spec->catfile( $root, 'MANIFEST' ) or croak "MANIFEST: $!";
while ( my $line = <$fh> ) {
    chomp $line;
    next if $line eq q{};
    $line =~ s{\s.*}{}msx;
    $listed{$line} = 1;
}
close $fh or croak "MANIFEST: $!";

# Build output and test scratch files are not part of the dist.
my $scratch = qr{^(?:blib|pm_to_blib|Makefile$|MYMETA|META[.](?:yml|json)$)}msx;
my @missing = grep { !$listed{$_} && $_ !~ $scratch } sort keys %on_disk;
is( \@missing, [], 'every file of perl/ is in MANIFEST' );

my @gone = grep { $_ !~ m{\AMETA[.](?:yml|json)\z}msx && !-e File::Spec->catfile( $root, $_ ) }
    sort keys %listed;
is( \@gone, [], 'every MANIFEST line exists' );

my $cargo = File::Spec->catfile( $root, File::Spec->updir, 'Cargo.toml' );
my $version;
if ( -f $cargo ) {
    open my $cfh, '<', $cargo or croak "Cargo.toml: $!";
    while ( my $line = <$cfh> ) {
        if ( $line =~ m{^version\s*=\s*"([^"]+)"}msx ) { $version = $1; last; }
    }
    close $cfh or croak "Cargo.toml: $!";
    ok( defined $version, 'Cargo.toml has a version' );
}

ok( lives { require Math::RiceMath::Viewfactor; 1 },          'Math::RiceMath::Viewfactor loads' );
ok( version::is_strict($Math::RiceMath::Viewfactor::VERSION), 'VERSION is strict' );
is( $Math::RiceMath::Viewfactor::VERSION, "v$version", 'VERSION equals Cargo.toml' )
    if defined $version;

done_testing;

1;
