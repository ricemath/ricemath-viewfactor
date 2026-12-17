package main;

use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use FindBin                    qw($Bin);
use Math::RiceMath::Viewfactor ();

sub native_skip_reason {
    return 'RICEMATH_VIEWFACTOR_RESULTS is not set: native results file absent'
        if !defined $ENV{RICEMATH_VIEWFACTOR_RESULTS};
    require Math::RiceMath::Viewfactor::FFI;
    return 'FFI::Platypus is not installed'
        if !Math::RiceMath::Viewfactor::FFI::available();
    return if eval { Math::RiceMath::Viewfactor::FFI::library(); 1 };
    return 'C library not found: set RICEMATH_VIEWFACTOR_LIB';
}
my $skip = native_skip_reason();
plan( skip_all => $skip ) if defined $skip;

my @names = qw(
    cylinder_end_to_end cylinder_end_to_side cylinder_side_to_end cylinder_side_to_self
    coaxial_cylinders_outer_to_inner coaxial_cylinders_inner_to_outer
    coaxial_cylinders_outer_to_self coaxial_cylinders_outer_to_end
    coaxial_disks disk_to_coaxial_annulus annulus_to_coaxial_disk annulus_to_coaxial_annulus
    element_to_parallel_rectangle element_to_perpendicular_rectangle element_to_coaxial_disk
    element_to_sphere element_to_parallel_rectangle_offset
    element_to_perpendicular_rectangle_offset element_to_parallel_disk_offset
    element_to_parallel_annulus_offset parallel_rectangles_offset perpendicular_rectangles_offset
);
my @numbers = ( 5 .. 8, 26 .. 29, 3, 4, 30, 31, 20 .. 23, 32 .. 35, 24, 36 );
my %name_for;
@name_for{@numbers} = @names;
is( [ sort @Math::RiceMath::Viewfactor::EXPORT_OK ],
    [   sort map { ( $_, "${_}_f32" ) } (
            @names, qw(
                parallel_rectangles
                perpendicular_rectangles
                reciprocity
                summation_remainder
                two_surface_exchange
                reradiating_exchange
                shielded_plates_exchange
                gray_enclosure_heat_flows
                sphere_to_coaxial_disk
                sphere_to_rectangle_corner
                concentric_spheres
                sphere_to_parallel_rectangle_offset
                sphere_to_coaxial_annulus
                sphere_to_triangle
                crossed_strings
                parallel_strips
                strips_common_edge
                parallel_strips_offset
                parallel_cylinders
                concentric_cylinders
                plane_to_tube_row
                strip_to_cylinder
                parallel_cylinders_unequal
                cone_lateral_to_base
                cone_lateral_to_lateral
                frustum_end_to_lateral
                frustum_lateral_to_end
                frustum_lateral_to_lateral
            )
        )
    ],
    'all 100 names are exportable'
);

# Given fixture inputs, when called through Perl, then bits match one native Rust run
# (wasm/examples/fixture_results.rs, invoked by the gate), including f32 rounding.
sub replay {
    my $results = $ENV{RICEMATH_VIEWFACTOR_RESULTS} or croak 'native Rust results are required';
    open my $fh, '<', $results or croak "native results: $!";
    my %seen;
    my @lines = <$fh>;
    close $fh or croak "native results: $!";
    for my $line (@lines) {
        chomp $line;
        my ( $tag, $precision, $number, $case, $args, $expected, $status ) = split /\t/msx, $line;
        next if $tag ne 'R' || $status || !exists $name_for{$number};
        my $name = $name_for{$number} . ( $precision eq 'f32' ? '_f32' : q{} );
        next if ( $seen{$name} // 0 ) >= 2;
        my @args = map { unpack 'd>', pack 'H*', $_ } split /,/msx, $args;
        if ( $number == 24 || $number == 36 ) {
            my @rects;
            for ( 1 .. 2 ) {
                my %rect;
                @rect{qw(x0 x1 y0 y1)} = splice @args, 0, 4;
                push @rects, \%rect;
            }
            unshift @args, @rects;
        }
        my $function = Math::RiceMath::Viewfactor->can($name);
        ok( $function, "$name exists" );
        next if !$function;
        my $actual = $function->(@args);
        my $native = unpack 'd>', pack 'H*', $expected;
        my $format = $precision eq 'f32' ? 'f' : 'd';
        is( pack( $format, $actual ), pack( $format, $native ), "$name Rust bits: $case" );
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
    [ 'cylinder_end_to_end', [ 0, 1 ],    'r',  'must be greater than 0' ],
    [ 'coaxial_disks',       [ 0, 1, 1 ], 'r1', 'must be greater than 0' ],
    [ 'element_to_sphere',   [ 0, 1 ],    'r',  'must be greater than 0' ],
    [   'parallel_rectangles_offset', [ { x0 => 1, x1 => 0, y0 => 0, y1 => 1 }, {}, 1 ],
        'r1',                         'x0 must be less than x1 and y0 less than y1'
    ],
    )
{
    for my $suffix ( q{}, '_f32' ) {
        my $function = Math::RiceMath::Viewfactor->can( $case->[0] . $suffix );
        my $error    = dies { $function->( @{ $case->[1] } ) };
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

# Given explicit set bits and each C kind, when decoded, then only marked numbers exist.
for my $kind ( 1 .. 5 ) {
    my @classes = qw(InvalidInput NoValue NullPointer Panic UnknownError);
    my @fields  = qw(set expected found index expected_value found_value field reason);
    my %values;
    @values{@fields} = ( 21, 4, 8, 2, 1.5, 2.5, 'x', 'bad' );
    my $detail = Math::RiceMath::Viewfactor::FFI::Detail->new(%values);
    my $error  = Math::RiceMath::Viewfactor::Error->from_detail( $kind, $detail, 'test' );
    isa_ok( $error, [ 'Math::RiceMath::Viewfactor::Error::' . $classes[ $kind - 1 ] ] );
    is( [ map { $error->$_() } qw(expected found index expected_value found_value position) ],
        [ 4, undef, 2, undef, 2.5, undef ],
        'set mask and absent position'
    );
}

# Given a missing override, when locating the library, then both search paths appear.
{
    local $ENV{RICEMATH_VIEWFACTOR_LIB} = '/missing-viewfactor-library';
    my $error = dies { Math::RiceMath::Viewfactor::FFI::library() };
    isa_ok( $error, ['Math::RiceMath::Viewfactor::Error::LibraryNotFound'] );
    like( "$error", qr{missing-viewfactor-library}msx, 'missing override is named' );
    like( "$error", qr{RICEMATH_VIEWFACTOR_LIB}msx,    'override variable is named' );
}
done_testing;
1;
