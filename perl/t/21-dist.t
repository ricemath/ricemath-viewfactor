package main;

use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use Archive::Tar;
use Config;
use JSON::PP           qw(decode_json);
use Cwd                qw(getcwd);
use ExtUtils::Manifest qw(manicheck filecheck);
use File::Copy         qw(copy);
use File::Find;
use File::Path qw(make_path);
use File::Spec;
use File::Temp qw(tempdir);
use FindBin    qw($Bin);

plan( skip_all => 'repository checkout required' )
    if !-e File::Spec->catfile( $Bin, File::Spec->updir, File::Spec->updir, '.git' );

my $make         = $Config{make} || 'make';
my @paths        = File::Spec->path();
my ($executable) = grep { -x $_ && !-d $_ }
    map { File::Spec->catfile( $_, $make ) } @paths;
plan skip_all => 'make is not installed; cannot check the distribution' if !$executable;

# Given the dist, when built outside the checkout, then no build files enter the tree.
my $source  = File::Spec->rel2abs( File::Spec->catdir( $Bin, File::Spec->updir ) );
my $scratch = tempdir( CLEANUP => 1, DIR => File::Spec->tmpdir );
find(
    {   no_chdir => 1,
        wanted   => sub {
            my $relative = File::Spec->abs2rel( $_, $source );
            my $target   = File::Spec->catfile( $scratch, $relative );
            if    ( -d $_ ) { make_path($target); }
            elsif ( -f $_ ) { copy( $_, $target ) or croak "copy $relative: $!"; }
            return;
        },
    },
    $source
);
my $original = getcwd();
chdir $scratch or croak "temporary dist: $!";

# Given a complete MANIFEST, when packaging, then all files and the example ship.
is( [ manicheck() ], [], 'every MANIFEST entry exists in the temporary copy' );
is( [ filecheck() ], [], 'every dist source is in MANIFEST' );
ok( -f 'examples/example.pl', 'distribution includes the checked example' );
is( system( $^X,         'Makefile.PL' ), 0, 'perl Makefile.PL succeeds' );
is( system( $executable, 'distcheck' ),   0, 'make distcheck succeeds' );
is( system( $executable, 'dist' ),        0, 'make dist succeeds' );

# Given generated metadata, when read, then Alien is a runtime prerequisite.
open my $metadata, '<', 'MYMETA.json' or croak "MYMETA.json: $!";
my $meta = decode_json( do { local $/ = undef; <$metadata> } );
close $metadata or croak "MYMETA.json: $!";
is( $meta->{prereqs}{runtime}{requires}{'Alien::RiceMath'},
    0, 'Alien::RiceMath is a runtime prerequisite' );

my @archives = glob '*.tar.gz';
is( \@archives, ['Math-RiceMath-Viewfactor-v0.1.2.tar.gz'], 'one distribution tarball' );

if (@archives) {
    my $archive  = Archive::Tar->new( $archives[0], 1 );
    my @examples = grep {m{ /examples/example[.]pl\z }msx} $archive->list_files();
    is( scalar @examples, 1, 'tarball contains the example script' );
    my $text = @examples ? $archive->get_content( $examples[0] ) : undef;
    like( $text, qr/use\sstrict;/msx, 'packaged example has source content' );
}
chdir $original or croak "restore directory: $!";

done_testing;

1;
