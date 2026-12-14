package Math::RiceMath::Viewfactor;

use strict;
use warnings;

use Exporter 'import';
use Carp qw(croak);
use Math::RiceMath::Viewfactor::FFI;

our $VERSION   = 'v0.1.1';
our @EXPORT_OK = ();

# Without FFI::Platypus the module still compiles; each function then croaks when called.
my $ffi
    = Math::RiceMath::Viewfactor::FFI::available()
    ? Math::RiceMath::Viewfactor::FFI::create()
    : undef;
my $kind_name = $ffi && $ffi->function( 'rm_viewfactor_error_kind_name', ['sint32'], 'string' );
my @functions = (
    [ 'cylinder_end_to_end',                       'r h' ],
    [ 'cylinder_end_to_side',                      'r h' ],
    [ 'cylinder_side_to_end',                      'r h' ],
    [ 'cylinder_side_to_self',                     'r h' ],
    [ 'coaxial_cylinders_outer_to_inner',          'r_inner r_outer l' ],
    [ 'coaxial_cylinders_inner_to_outer',          'r_inner r_outer l' ],
    [ 'coaxial_cylinders_outer_to_self',           'r_inner r_outer l' ],
    [ 'coaxial_cylinders_outer_to_end',            'r_inner r_outer l' ],
    [ 'coaxial_disks',                             'r1 r2 h' ],
    [ 'disk_to_coaxial_annulus',                   'r1 r_inner r_outer h' ],
    [ 'annulus_to_coaxial_disk',                   'r_inner r_outer r2 h' ],
    [ 'annulus_to_coaxial_annulus',                'r1_inner r1_outer r2_inner r2_outer h' ],
    [ 'element_to_parallel_rectangle',             'a b c' ],
    [ 'element_to_perpendicular_rectangle',        'a b c' ],
    [ 'element_to_coaxial_disk',                   'r h' ],
    [ 'element_to_sphere',                         'r d' ],
    [ 'element_to_parallel_rectangle_offset',      'x0 x1 y0 y1 c' ],
    [ 'element_to_perpendicular_rectangle_offset', 'd y0 y1 z0 z1' ],
    [ 'element_to_parallel_disk_offset',           'r h e' ],
    [ 'element_to_parallel_annulus_offset',        'r_inner r_outer h e' ],
    [ 'parallel_rectangles_offset',                'r1 r2 z' ],
    [ 'perpendicular_rectangles_offset',           'r1 r2' ],
    [ 'parallel_rectangles',                       'a b c' ],
    [ 'perpendicular_rectangles',                  'w h l' ],
    [ 'reciprocity',                               'f12 a1 a2' ],
    [ 'summation_remainder',                       'known' ],
    [ 'two_surface_exchange',                      'e1 e2 a1 a2 f12' ],
    [ 'reradiating_exchange',                      'e1 e2 a1 a2 f12' ],
    [ 'shielded_plates_exchange',                  'e1 e2 e_shield shields' ],
    [ 'gray_enclosure_heat_flows',                 'n f area emissivity eb work q' ],
    [ 'sphere_to_coaxial_disk',                    'r h' ],
    [ 'sphere_to_rectangle_corner',                'a b h' ],
    [ 'concentric_spheres',                        'r_inner r_outer' ],
    [ 'sphere_to_parallel_rectangle_offset',       'x0 x1 y0 y1 h' ],
    [ 'sphere_to_coaxial_annulus',                 'r_inner r_outer h' ],
    [ 'sphere_to_triangle',                        'p0 p1 p2' ],
    [ 'crossed_strings',                           'crossed uncrossed w1' ],
    [ 'parallel_strips',                           'w h' ],
    [ 'strips_common_edge',                        'w1 w2 angle' ],
    [ 'parallel_strips_offset',                    'w1 w2 s h' ],
    [ 'parallel_cylinders',                        'r d' ],
    [ 'concentric_cylinders',                      'r_inner r_outer' ],
    [ 'plane_to_tube_row',                         'd s' ],
    [ 'strip_to_cylinder',                         'r b1 b2 c' ],
    [ 'parallel_cylinders_unequal',                'r1 r2 d' ],
);

for my $row (@functions) {
    for my $suffix ( q{}, '_f32' ) {
        my ( $name, $arguments ) = @{$row};
        $name .= $suffix;
        if ( !$ffi ) {
            ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Install table-defined public functions.
            no strict 'refs';
            *{$name} = sub { croak "$name needs FFI::Platypus, which is not installed" };
            push @EXPORT_OK, $name;
            next;
        }
        my @args      = split /\s+/msx, $arguments;
        my $rectangle = $name =~ /rectangles_offset/msx;
        my $type      = $suffix ? 'float' : 'double';
        my @types     = argument_types( $type, $suffix, $rectangle, @args );
        my $enclosure = $args[0] eq 'n';
        my $call
            = $ffi->function( "rm_viewfactor_$name",
            [ @types, ( $enclosure ? () : ("$type*") ), 'detail' ], 'sint32' );
        ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Install table-defined public functions.
        no strict 'refs';
        *{$name} = sub {
            croak "$name expects: $arguments" if @_ != @args;
            my @values = prepare_values( \@args, \@_ );
            if ($rectangle) {
                my $record_class
                    = 'Math::RiceMath::Viewfactor::FFI::' . ( $suffix ? 'RectF32' : 'Rect' );
                @values[ 0, 1 ] = map { $record_class->new( %{$_} ) } @values[ 0, 1 ];
            }
            my $detail = Math::RiceMath::Viewfactor::FFI::Detail->new();
            my $out    = 0;
            my $status = $call->call( @values, ( $enclosure ? () : ( \$out ) ), $detail );
            croak(
                Math::RiceMath::Viewfactor::Error->from_detail(
                    $status, $detail, $kind_name->call($status)
                )
            ) if $status;
            return $enclosure ? undef : $out;
        };
        push @EXPORT_OK, $name;
    }
}

sub argument_types {
    my ( $type, $suffix, $rectangle, @args ) = @_;
    my @types;
    for my $arg (@args) {
        if ( $rectangle && $arg =~ /\Ar[12]\z/msx ) {
            push @types, "rect$suffix";
            next;
        }
        if ( $arg eq 'shields' || $arg eq 'n' ) {
            push @types, $arg eq 'shields' ? 'uint32' : 'size_t';
            next;
        }
        if ( $arg =~ /\Ap[012]\z/msx ) {
            push @types, $type . '[3]';
            next;
        }
        if ( $arg =~ /\A(?:known|f|area|emissivity|eb|work|q)\z/msx ) {
            push @types, $type . '[]', 'size_t';
            next;
        }
        push @types, $type;
    }
    return @types;
}

sub prepare_values {
    my ( $names, $values ) = @_;
    my @prepared;
    for my $i ( 0 .. $#{$names} ) {
        my ( $name, $value ) = ( $names->[$i], $values->[$i] );
        if ( $name eq 'shields' || $name eq 'n' ) {
            croak "$name must be a non-negative integer"
                if !defined $value || $value !~ /\A[0-9]+\z/msx;
            croak 'shields must fit uint32' if $name eq 'shields' && $value > 4_294_967_295;
        }
        if ( $name =~ /\A(?:known|f|area|emissivity|eb|work|q|p[012])\z/msx ) {
            croak "$name must be an array reference" if ref $value ne 'ARRAY';
            if ( $name =~ /\Ap[012]\z/msx ) {
                croak "$name needs three coordinates" if @{$value} != 3;
                push @prepared, [ @{$value} ];
            }
            else {
                # Keep a non-null pointer even for a valid empty slice.
                my $buffer = $name eq 'work' || $name eq 'q' ? $value : [ @{$value} ];
                push @prepared, ( @{$buffer} ? $buffer : [0] ), scalar @{$value};
            }
        }
        else { push @prepared, $value; }
    }
    return @prepared;
}

1;

__END__

=head1 NAME

Math::RiceMath::Viewfactor - radiation view factors over the ricemath-viewfactor C library

=head1 SYNOPSIS

    use Math::RiceMath::Viewfactor ();
    print "version $Math::RiceMath::Viewfactor::VERSION\n";

=head1 DESCRIPTION

This module binds the C library built by the C<capi/> crate with L<FFI::Platypus>.
Functions are optional exports. Except for the enclosure solver, each returns a scalar; C<_f32> variants
round inputs and compute in single precision. Lengths use one consistent unit.
Rectangle arguments are hash references with C<x0>, C<x1>, C<y0>, C<y1> fields.

=head1 ERRORS

Nonzero C status throws a L<Math::RiceMath::Viewfactor::Error> subclass with the C
detail fields. Each call has separate detail storage. Missing libraries throw
C<Math::RiceMath::Viewfactor::Error::LibraryNotFound>, naming the environment path
and repository default. Set C<RICEMATH_VIEWFACTOR_LIB> before loading this module.

=head1 FUNCTIONS

=head2 Cylinder enclosure

Closed cylinder ends and side; coaxial cylinder enclosure surfaces. Both precisions return one scalar.

    cylinder_end_to_end(r, h); cylinder_end_to_end_f32(r, h)
    cylinder_end_to_side(r, h); cylinder_end_to_side_f32(r, h)
    cylinder_side_to_end(r, h); cylinder_side_to_end_f32(r, h)
    cylinder_side_to_self(r, h); cylinder_side_to_self_f32(r, h)
    coaxial_cylinders_outer_to_inner(r_inner, r_outer, l); coaxial_cylinders_outer_to_inner_f32(r_inner, r_outer, l)
    coaxial_cylinders_inner_to_outer(r_inner, r_outer, l); coaxial_cylinders_inner_to_outer_f32(r_inner, r_outer, l)
    coaxial_cylinders_outer_to_self(r_inner, r_outer, l); coaxial_cylinders_outer_to_self_f32(r_inner, r_outer, l)
    coaxial_cylinders_outer_to_end(r_inner, r_outer, l); coaxial_cylinders_outer_to_end_f32(r_inner, r_outer, l)

=head2 Disk pairs

Coaxial disk and annulus pairs. Both precisions return one scalar.

    coaxial_disks(r1, r2, h); coaxial_disks_f32(r1, r2, h)
    disk_to_coaxial_annulus(r1, r_inner, r_outer, h); disk_to_coaxial_annulus_f32(r1, r_inner, r_outer, h)
    annulus_to_coaxial_disk(r_inner, r_outer, r2, h); annulus_to_coaxial_disk_f32(r_inner, r_outer, r2, h)
    annulus_to_coaxial_annulus(r1_inner, r1_outer, r2_inner, r2_outer, h); annulus_to_coaxial_annulus_f32(r1_inner, r1_outer, r2_inner, r2_outer, h)

=head2 Element views

Differential element facing rectangles, disks, annuli, or a sphere. Both precisions return one scalar.

    element_to_parallel_rectangle(a, b, c); element_to_parallel_rectangle_f32(a, b, c)
    element_to_perpendicular_rectangle(a, b, c); element_to_perpendicular_rectangle_f32(a, b, c)
    element_to_coaxial_disk(r, h); element_to_coaxial_disk_f32(r, h)
    element_to_sphere(r, d); element_to_sphere_f32(r, d)
    element_to_parallel_rectangle_offset(x0, x1, y0, y1, c); element_to_parallel_rectangle_offset_f32(x0, x1, y0, y1, c)
    element_to_perpendicular_rectangle_offset(d, y0, y1, z0, z1); element_to_perpendicular_rectangle_offset_f32(d, y0, y1, z0, z1)
    element_to_parallel_disk_offset(r, h, e); element_to_parallel_disk_offset_f32(r, h, e)
    element_to_parallel_annulus_offset(r_inner, r_outer, h, e); element_to_parallel_annulus_offset_f32(r_inner, r_outer, h, e)

=head2 Offset rectangles

Parallel or perpendicular rectangles; r1 and r2 are rectangle hash references. Both precisions return one scalar.

    parallel_rectangles_offset(r1, r2, z); parallel_rectangles_offset_f32(r1, r2, z)
    perpendicular_rectangles_offset(r1, r2); perpendicular_rectangles_offset_f32(r1, r2)

=head2 Rectangle pairs, relations, spheres, strips and tubes

Both precisions use the argument order below. Scalar functions return a number.
C<known> is an array reference, including an empty list. Triangle points are array
references with exactly three coordinates. C<shields> is a uint32 integer.
C<n> is a non-negative integer. The enclosure arrays C<f>, C<area>, C<emissivity>,
C<eb>, C<work> and C<q> are array references. C<f> is row-major with n*n entries;
C<area>, C<emissivity>, C<eb> and C<q> have n entries, and C<work> needs at least
n*(n+1) entries. The enclosure function updates C<work> and C<q> in place and
returns undef on success. C<q> holds the heat flows; C<eb> holds blackbody powers.
Input arrays are copied for conversion; C<work> and C<q> are mutable caller buffers.
Non-array inputs and malformed points throw before C is called. Other invalid
inputs throw the typed C error described above.

    parallel_rectangles(a, b, c); parallel_rectangles_f32(a, b, c)
    perpendicular_rectangles(w, h, l); perpendicular_rectangles_f32(w, h, l)
    reciprocity(f12, a1, a2); reciprocity_f32(f12, a1, a2)
    summation_remainder(known); summation_remainder_f32(known)
    two_surface_exchange(e1, e2, a1, a2, f12); two_surface_exchange_f32(e1, e2, a1, a2, f12)
    reradiating_exchange(e1, e2, a1, a2, f12); reradiating_exchange_f32(e1, e2, a1, a2, f12)
    shielded_plates_exchange(e1, e2, e_shield, shields); shielded_plates_exchange_f32(e1, e2, e_shield, shields)
    gray_enclosure_heat_flows(n, f, area, emissivity, eb, work, q); gray_enclosure_heat_flows_f32(n, f, area, emissivity, eb, work, q)
    sphere_to_coaxial_disk(r, h); sphere_to_coaxial_disk_f32(r, h)
    sphere_to_rectangle_corner(a, b, h); sphere_to_rectangle_corner_f32(a, b, h)
    concentric_spheres(r_inner, r_outer); concentric_spheres_f32(r_inner, r_outer)
    sphere_to_parallel_rectangle_offset(x0, x1, y0, y1, h); sphere_to_parallel_rectangle_offset_f32(x0, x1, y0, y1, h)
    sphere_to_coaxial_annulus(r_inner, r_outer, h); sphere_to_coaxial_annulus_f32(r_inner, r_outer, h)
    sphere_to_triangle(p0, p1, p2); sphere_to_triangle_f32(p0, p1, p2)
    crossed_strings(crossed, uncrossed, w1); crossed_strings_f32(crossed, uncrossed, w1)
    parallel_strips(w, h); parallel_strips_f32(w, h)
    strips_common_edge(w1, w2, angle); strips_common_edge_f32(w1, w2, angle)
    parallel_strips_offset(w1, w2, s, h); parallel_strips_offset_f32(w1, w2, s, h)
    parallel_cylinders(r, d); parallel_cylinders_f32(r, d)
    concentric_cylinders(r_inner, r_outer); concentric_cylinders_f32(r_inner, r_outer)
    plane_to_tube_row(d, s); plane_to_tube_row_f32(d, s)
    strip_to_cylinder(r, b1, b2, c); strip_to_cylinder_f32(r, b1, b2, c)
    parallel_cylinders_unequal(r1, r2, d); parallel_cylinders_unequal_f32(r1, r2, d)

=head1 LICENSE

MIT OR Apache-2.0

=cut
