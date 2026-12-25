package main;

use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use FindBin qw($Bin);
use lib "$Bin/lib";
use Replay;

plan( skip_all => 'repository checkout required' )
    if !-e "$Bin/../../tests/data/uncertain_reference.tsv";
my $skip = Replay::library_skip_reason();
plan( skip_all => $skip ) if defined $skip;
require Math::RiceMath::Viewfactor;
Math::RiceMath::Viewfactor->import;

my $root    = "$Bin/../..";
my $shields = 2;              # the shielded plates rows of the reference use 2 shields

sub rec {
    my ( $value, $std_dev ) = @_;
    return { value => $value, std_dev => $std_dev };
}

sub close_to {
    my ( $got, $want ) = @_;
    return abs( $got - $want ) <= 1e-9 * ( abs($want) > 1e-3 ? abs($want) : 1e-3 );
}

sub call_args {
    my ( $name, $rec ) = @_;    # $rec: array of [value, std_dev] or plain numbers
    my @in = map { ref $_ ? rec( @{$_} ) : $_ } @{$rec};
    if ( $name =~ /rectangles_offset\z/msx ) {
        my @k  = qw(x0 x1 y0 y1);
        my %r1 = map { ( $k[$_] => $in[$_] ) } 0 .. 3;
        my %r2 = map { ( $k[$_] => $in[ 4 + $_ ] ) } 0 .. 3;
        return ( \%r1, \%r2, ( $name =~ /\Aperpendicular/msx ? () : $in[8] ) );
    }
    push @in, $shields if $name eq 'shielded_plates_exchange';
    return @in;
}

sub plain_call {
    my ( $name, @x ) = @_;
    my $code = Math::RiceMath::Viewfactor->can($name);
    return $code->( call_args( $name, \@x ) );
}

sub uncertain_call {
    my ( $name, @pairs ) = @_;
    my $code = Math::RiceMath::Viewfactor->can($name);
    return $code->( call_args( $name, \@pairs ) );
}

my @rows;
open my $fh, '<', "$root/tests/data/uncertain_reference.tsv" or croak "reference: $!";
my $header = <$fh>;
while ( my $line = <$fh> ) {
    chomp $line;
    my ( $name, $x, $u, $g, $s ) = split /\t/msx, $line;
    push @rows, [ $name, [ split /,/msx, $x ], [ split /,/msx, $u ], [ split /,/msx, $g ], $s ];
}
close $fh;

subtest 'plain calls do not change' => sub {
    my $v = Math::RiceMath::Viewfactor::cylinder_end_to_end( 1, 2 );
    is( ref $v, q{}, 'a plain number' );
    my $err = dies { Math::RiceMath::Viewfactor::cylinder_end_to_end( -1, 2 ) };
    isa_ok( $err, ['Math::RiceMath::Viewfactor::Error::InvalidInput'] );
    my $wrong = dies { Math::RiceMath::Viewfactor::cylinder_end_to_end(1) };
    like( $wrong, qr/expects:\s+r\s+h/msx, 'argument count message' );
};

subtest 'records agree with the reference' => sub {
    for my $row (@rows) {
        my ( $name, $x, $u, $g, $s ) = @{$row};
        next if !Math::RiceMath::Viewfactor->can($name);
        my @pairs = map { [ $x->[$_], $u->[$_] ] } 0 .. $#{$x};
        my $r;
        my @warn;
        {
            local $SIG{__WARN__} = sub { push @warn, @_ };
            $r = eval { uncertain_call( $name, @pairs ) } or croak "$name: $@";
        }
        ok( close_to( $r->{std_dev},      $s ), "$name std_dev" ) or diag "$r->{std_dev} vs $s";
        ok( close_to( $r->{gradient}[$_], $g->[$_] ), "$name gradient $_" ) for 0 .. $#{$g};
        is( pack( 'd', $r->{value} ), pack( 'd', plain_call( $name, @{$x} ) ), "$name value bits" );
    }
};

subtest 'records mix with plain numbers' => sub {
    my $r = Math::RiceMath::Viewfactor::cylinder_end_to_end( rec( 1, 0.01 ), 2 );
    is( pack( 'd', $r->{value} ),
        pack( 'd', Math::RiceMath::Viewfactor::cylinder_end_to_end( 1, 2 ) ), 'bits' );
    my $exact = Math::RiceMath::Viewfactor::cylinder_end_to_end( rec( 1, 0 ), rec( 2, 0 ) );
    is( $exact->{std_dev}, 0,  'all inputs exact gives 0' );
    is( $r->{unavailable}, {}, 'no unavailable output' );
};

subtest 'unsupported input gives a clear error' => sub {
    my $object = bless {}, 'Math::RiceMath::Uncertain';
    like( dies { Math::RiceMath::Viewfactor::cylinder_end_to_end( $object, 2 ) },
        qr/Uncertain\s+object.*correlations/msx, 'object' );
    for my $bad ( -1, 9**9**9, 9**9**9 - 9**9**9 ) {
        like( dies { Math::RiceMath::Viewfactor::cylinder_end_to_end( rec( 1, $bad ), 2 ) },
            qr/std_dev/msx, "std_dev $bad" );
    }
};

subtest 'near limit gives a result and a warning' => sub {
    my $reason = Replay::missing_function_reason('cone_lateral_to_base');
SKIP: {
        skip( $reason, 2 ) if defined $reason;
        my $half = 3.14159265358979 / 2 - 0.01;
        my @warn;
        my $r;
        {
            local $SIG{__WARN__} = sub { push @warn, @_ };
            $r = Math::RiceMath::Viewfactor::cone_lateral_to_base( rec( $half, 0.01 ) );
        }
        ok( defined $r->{value}, 'full result' );
        like( $warn[0], qr/near_limit.*half_angle/msx, 'warning names the input' );
    }
};

subtest 'no wrong uncertainty at a jump' => sub {
    my $err = dies { Math::RiceMath::Viewfactor::cylinder_end_to_end( rec( -1, 0.01 ), 2 ) };
    isa_ok( $err, ['Math::RiceMath::Viewfactor::Error::InvalidInput'] );
};

done_testing;

1;
