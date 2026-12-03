package main;

use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use Math::RiceMath::Viewfactor ();

my @names = qw(
    reciprocity parallel_rectangles perpendicular_rectangles
    sphere_to_coaxial_disk sphere_to_rectangle_corner concentric_spheres
    crossed_strings parallel_strips strips_common_edge parallel_strips_offset
    parallel_cylinders concentric_cylinders plane_to_tube_row strip_to_cylinder
    summation_remainder two_surface_exchange reradiating_exchange shielded_plates_exchange
    gray_enclosure_heat_flows sphere_to_parallel_rectangle_offset sphere_to_coaxial_annulus
    sphere_to_triangle parallel_cylinders_unequal
);
my @numbers = ( 0 .. 2, 9 .. 19, 25, 37 .. 44 );
my %name_for;
@name_for{@numbers} = @names;

for my $name (@names) {
    for my $suffix ( q{}, '_f32' ) {
        ok( Math::RiceMath::Viewfactor->can( $name . $suffix ), "$name$suffix exists" );
    }
}

# Given generated inputs, when replayed, then bits match one native Rust run
# (wasm/examples/fixture_results.rs, invoked by the gate); f32 uses pack 'f'.
sub replay {
    my $results = $ENV{RICEMATH_VIEWFACTOR_RESULTS} or croak 'native Rust results are required';
    open my $fh, '<', $results or croak "native results: $!";
    my @lines = <$fh>;
    close $fh or croak "native results: $!";
    my %seen;
    for my $line (@lines) {
        chomp $line;
        my ( $tag, $precision, $number, $case, $args, $expected, $status ) = split /\t/msx, $line;
        next if $tag ne 'R' || $status || !exists $name_for{$number};
        my $name = $name_for{$number} . ( $precision eq 'f32' ? '_f32' : q{} );
        next if ( $seen{$name} // 0 ) >= 2;
        my @args = map { unpack 'd>', pack 'H*', $_ } split /,/msx, $args;
        @args = ( [@args] )                           if $number == 25;
        @args = map { [ splice @args, 0, 3 ] } 1 .. 3 if $number == 43;
        my @q;

        if ( $number == 40 ) {
            my $n     = shift @args;
            my @lists = map { [ splice @args, 0, $_ ] } ( $n * $n, $n, $n, $n );
            my @work  = (0) x ( $n * ( $n + 1 ) );
            @q    = (0) x $n;
            @args = ( $n, @lists, \@work, \@q );
        }
        my $function = Math::RiceMath::Viewfactor->can($name);
        next if !$function;
        my $actual = $function->(@args);
        my @actual = $number == 40 ? @q : ($actual);
        my @native = map { unpack 'd>', pack 'H*', $_ } split /,/msx, $expected;
        my $format = $precision eq 'f32' ? 'f*' : 'd*';
        is( pack( $format, @actual ), pack( $format, @native ), "$name Rust bits: $case" );
        $seen{$name}++;
    }
    for my $name (@names) {
        is( $seen{$name},         2, "$name has two native cases" );
        is( $seen{"${name}_f32"}, 2, "${name}_f32 has two native cases" );
    }
    return;
}
replay();

# Given invalid first arguments in each module, when called, then C details survive.
for my $case (
    [ 'parallel_rectangles',    [ 0, 1, 1 ],  'a',   'must be greater than 0' ],
    [ 'reciprocity',            [ -1, 1, 1 ], 'f12', 'must be at least 0' ],
    [ 'sphere_to_coaxial_disk', [ 0, 1 ],     'r',   'must be greater than 0' ],
    [ 'parallel_strips',        [ 0, 1 ],     'w',   'must be greater than 0' ],
    [ 'parallel_cylinders',     [ 0, 1 ],     'r',   'must be greater than 0' ],
    )
{
    for my $suffix ( q{}, '_f32' ) {
        my $function = Math::RiceMath::Viewfactor->can( $case->[0] . $suffix );
        next if !$function;
        my $error = dies { $function->( @{ $case->[1] } ) };
        isa_ok( $error, ['Math::RiceMath::Viewfactor::Error::InvalidInput'] );
        is( $error->status,    257,             'status preserves argument position' );
        is( $error->kind,      1,               'invalid input kind' );
        is( $error->kind_name, 'invalid_input', 'C kind name' );
        is( $error->position,  0,               'zero-based position' );
        is( $error->field,     $case->[2],      'core argument name' );
        is( $error->reason,    $case->[3],      'core reason' );
        ok( !defined $error->expected, 'unset number is absent' );
        like( "$error", qr/\Q$case->[2]\E/msx, 'message names field' );
    }
}

# Given exports, when POD is inspected, then every function is documented.
open my $pod, '<', 'perl/lib/Math/RiceMath/Viewfactor.pm' or croak "POD: $!";
my $text = do { local $/ = undef; <$pod> };
close $pod or croak "POD: $!";
for my $name (@Math::RiceMath::Viewfactor::EXPORT_OK) {
    ok( $text =~ qr/\b\Q$name\E\(/msx, "$name has POD" );
}

done_testing;
1;
