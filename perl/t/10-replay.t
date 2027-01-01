package main;

use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use File::Spec;
use FindBin    qw($Bin);
use IPC::Open3 qw(open3);
use Symbol     qw(gensym);
use lib "$Bin/lib";
use Replay;

my $skip = Replay::library_skip_reason();
plan( skip_all => $skip ) if defined $skip;
plan( skip_all => 'RICEMATH_VIEWFACTOR_RESULTS is not set: native results file absent' )
    if !defined $ENV{RICEMATH_VIEWFACTOR_RESULTS};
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

    # cones.tsv has no f32 file; 23-cones.t checks the f32 subs.
    for my $precision ( $name =~ /\A(?:cone|frustum)_/msx ? qw(f64) : qw(f64 f32) ) {
        ok( $seen->{"$precision:$name"}, "$precision $name has an R line" );
    }
}

my @public = sort @Math::RiceMath::Viewfactor::EXPORT_OK;
my @mapped = sort map { ( $_, "${_}_f32" ) } ( Replay::names(), 'polygon_view_factor' );
is( \@mapped, \@public, 'native and polygon oracle replays cover exactly the public functions' );

# Given an unset path variable, when this test runs, then it skips with a reason that names it.
{
    local %ENV = %ENV;
    delete $ENV{RICEMATH_VIEWFACTOR_RESULTS};
    my $stderr = gensym;
    my $pid    = open3( undef, my $stdout, $stderr, $^X, '-I', "$Bin/../lib", "$Bin/10-replay.t" );
    my @output = <$stdout>;
    close $stdout or croak "child stdout: $!";
    my @errors = <$stderr>;
    close $stderr or croak "child stderr: $!";
    waitpid $pid, 0;
    is( $?, 0, 'missing results variable skips without failing' );
    like(
        join( q{}, @output, @errors ),
        qr/RICEMATH_VIEWFACTOR_RESULTS/msx,
        'missing variable diagnostic names RICEMATH_VIEWFACTOR_RESULTS'
    );
}

# Given altered outcomes, when compared, then all differences count but only ten are retained.
my @altered = map { [ @{ $rows->[0] } ] } 1 .. 12;
$_->[7] .= '_different' for @altered;
my ( $bad_count, $reported ) = Replay::compare_rows( \@altered );
is( $bad_count,          12, 'every detail field difference is counted' );
is( scalar @{$reported}, 10, 'only the first ten differences are reported' );
for my $column ( 5, 6 ) {
    my @row = @{ $rows->[0] };
    $row[$column] = $column == 5 ? '-' : ( $row[$column] ^ 1 );
    my ($count) = Replay::compare_rows( [ \@row ] );
    is( $count, 1, "changed result or status in column $column is detected" );
}

# Given malformed records, when read, then truncated and invalid streams are rejected.
for my $bad ( "END 0\nEND 0\n", "END 0\nR\n", "R\tbad\n", q{} ) {
    ok( dies { Replay::read_table( \$bad ) }, 'malformed native stream fails' );
}

done_testing;
1;
