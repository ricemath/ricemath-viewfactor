package main;

use strict;
use warnings;

use Carp qw(croak);
use Test2::V0;
use File::Find;
use version ();
use File::Spec;
use FindBin qw($Bin);
use lib "$Bin/lib";
use Replay;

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
open my $fh, '<', File::Spec->catfile( $root, 'MANIFEST' )
    or croak "MANIFEST: $!";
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

my $workflow_path
    = File::Spec->catfile( $root, File::Spec->updir, '.github', 'workflows', 'cpan.yml' );
if ( -f $workflow_path ) {
    open my $wfh, '<', $workflow_path or croak "CPAN workflow: $!";
    my $workflow = do { local $/ = undef; <$wfh> };
    close $wfh or croak "CPAN workflow: $!";
    like(
        $workflow,
        qr/tags:\s*\['v\*',\s*'perl-v\*'\]/msx,
        'workflow publishes from v* and perl-v* tags'
    );
    like( $workflow, qr/^\s*workflow_dispatch:\s*$/msx, 'workflow supports manual test runs' );
    like( $workflow, qr/^\s*name:\s*cpan\s*$/msx,       'publish job uses the cpan environment' );
    like( $workflow, qr/fastapi\.metacpan\.org/msx,     'workflow checks MetaCPAN for duplicates' );
    like(
        $workflow,
        qr/if:\s*github\.event_name\s*==\s*'push'/msx,
        'upload is gated on push events'
    );
    like(
        $workflow,
        qr/startsWith\(github\.ref,\s*'refs\/tags\//msx,
        'upload is gated on tag refs'
    );
    like(
        $workflow,
        qr/cpan-upload\s+-u\s+"\$PAUSE_USER"/msx,
        'workflow uploads with the PAUSE user'
    );
    like(
        $workflow,
        qr/\s-p\s+"\$PAUSE_PASSWORD"/msx,
        'workflow uploads with CPAN::Uploader credentials'
    );
}
elsif ( -e File::Spec->catfile( $root, File::Spec->updir, '.git' ) ) {
    fail('CPAN workflow exists');
}

# Without the C library the module loads with its functions stubbed, so VERSION is still checked.
{
    no warnings 'redefine';    ## no critic (TestingAndDebugging::ProhibitNoWarnings) -- Test stub.
    my $native = !defined Replay::library_skip_reason();
    local *Math::RiceMath::Viewfactor::FFI::available
        = $native ? \&Math::RiceMath::Viewfactor::FFI::available : sub { return 0; };
    ok( lives { require Math::RiceMath::Viewfactor; 1 }, 'Math::RiceMath::Viewfactor loads' );
}
ok( version::is_strict($Math::RiceMath::Viewfactor::VERSION), 'VERSION is strict' );
is( $Math::RiceMath::Viewfactor::VERSION, "v$version", 'VERSION equals Cargo.toml' )
    if defined $version;

done_testing;

1;
