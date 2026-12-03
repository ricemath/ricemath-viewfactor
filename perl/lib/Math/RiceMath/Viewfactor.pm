package Math::RiceMath::Viewfactor;

use strict;
use warnings;

use Exporter 'import';
use Carp qw(croak);
use Math::RiceMath::Viewfactor::FFI;

our $VERSION   = '0.1.0';
our @EXPORT_OK = ();

my $ffi       = Math::RiceMath::Viewfactor::FFI::create();
my $kind_name = $ffi->function( 'rm_viewfactor_error_kind_name', ['sint32'], 'string' );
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
);

for my $row (@functions) {
    for my $suffix ( q{}, '_f32' ) {
        my ( $name, $arguments ) = @{$row};
        $name .= $suffix;
        my @args      = split /\s+/msx, $arguments;
        my $rectangle = $name =~ /rectangles_offset/msx;
        my $type      = $suffix ? 'float' : 'double';
        my @types     = map { $rectangle && /^r[12]$/msx ? "rect$suffix" : $type } @args;
        my $call
            = $ffi->function( "rm_viewfactor_$name", [ @types, "$type*", 'detail' ], 'sint32' );
        ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Install table-defined public functions.
        no strict 'refs';
        *{$name} = sub {
            croak "$name expects: $arguments" if @_ != @args;
            my @values = @_;
            if ($rectangle) {
                my $record_class
                    = 'Math::RiceMath::Viewfactor::FFI::' . ( $suffix ? 'RectF32' : 'Rect' );
                @values[ 0, 1 ] = map { $record_class->new( %{$_} ) } @values[ 0, 1 ];
            }
            my $detail = Math::RiceMath::Viewfactor::FFI::Detail->new();
            my $out    = 0;
            my $status = $call->call( @values, \$out, $detail );
            croak(
                Math::RiceMath::Viewfactor::Error->from_detail(
                    $status, $detail, $kind_name->call($status)
                )
            ) if $status;
            return $out;
        };
        push @EXPORT_OK, $name;
    }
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
Functions are optional exports. Each returns a scalar view factor; C<_f32> variants
round inputs and compute in single precision. Lengths use one consistent unit.
Rectangle arguments are hash references with C<x0>, C<x1>, C<y0>, C<y1> fields.

=head1 ERRORS

Nonzero C status throws a L<Math::RiceMath::Viewfactor::Error> subclass with the C
detail fields. Each call has separate detail storage. Missing libraries throw
C<Math::RiceMath::Viewfactor::Error::LibraryNotFound>, naming the environment path
and repository default. Set C<RICEMATH_VIEWFACTOR_LIB> before loading this module.

=head1 FUNCTIONS

=head2 cylinder_end_to_end(r, h)

=head2 cylinder_end_to_end_f32(r, h)

=head2 cylinder_end_to_side(r, h)

=head2 cylinder_end_to_side_f32(r, h)

=head2 cylinder_side_to_end(r, h)

=head2 cylinder_side_to_end_f32(r, h)

=head2 cylinder_side_to_self(r, h)

=head2 cylinder_side_to_self_f32(r, h)

=head2 coaxial_cylinders_outer_to_inner(r_inner, r_outer, l)

=head2 coaxial_cylinders_outer_to_inner_f32(r_inner, r_outer, l)

=head2 coaxial_cylinders_inner_to_outer(r_inner, r_outer, l)

=head2 coaxial_cylinders_inner_to_outer_f32(r_inner, r_outer, l)

=head2 coaxial_cylinders_outer_to_self(r_inner, r_outer, l)

=head2 coaxial_cylinders_outer_to_self_f32(r_inner, r_outer, l)

=head2 coaxial_cylinders_outer_to_end(r_inner, r_outer, l)

=head2 coaxial_cylinders_outer_to_end_f32(r_inner, r_outer, l)

=head2 coaxial_disks(r1, r2, h)

=head2 coaxial_disks_f32(r1, r2, h)

=head2 disk_to_coaxial_annulus(r1, r_inner, r_outer, h)

=head2 disk_to_coaxial_annulus_f32(r1, r_inner, r_outer, h)

=head2 annulus_to_coaxial_disk(r_inner, r_outer, r2, h)

=head2 annulus_to_coaxial_disk_f32(r_inner, r_outer, r2, h)

=head2 annulus_to_coaxial_annulus(r1_inner, r1_outer, r2_inner, r2_outer, h)

=head2 annulus_to_coaxial_annulus_f32(r1_inner, r1_outer, r2_inner, r2_outer, h)

=head2 element_to_parallel_rectangle(a, b, c)

=head2 element_to_parallel_rectangle_f32(a, b, c)

=head2 element_to_perpendicular_rectangle(a, b, c)

=head2 element_to_perpendicular_rectangle_f32(a, b, c)

=head2 element_to_coaxial_disk(r, h)

=head2 element_to_coaxial_disk_f32(r, h)

=head2 element_to_sphere(r, d)

=head2 element_to_sphere_f32(r, d)

=head2 element_to_parallel_rectangle_offset(x0, x1, y0, y1, c)

=head2 element_to_parallel_rectangle_offset_f32(x0, x1, y0, y1, c)

=head2 element_to_perpendicular_rectangle_offset(d, y0, y1, z0, z1)

=head2 element_to_perpendicular_rectangle_offset_f32(d, y0, y1, z0, z1)

=head2 element_to_parallel_disk_offset(r, h, e)

=head2 element_to_parallel_disk_offset_f32(r, h, e)

=head2 element_to_parallel_annulus_offset(r_inner, r_outer, h, e)

=head2 element_to_parallel_annulus_offset_f32(r_inner, r_outer, h, e)

=head2 parallel_rectangles_offset(r1, r2, z)

=head2 parallel_rectangles_offset_f32(r1, r2, z)

=head2 perpendicular_rectangles_offset(r1, r2)

=head2 perpendicular_rectangles_offset_f32(r1, r2)

=head1 LICENSE

MIT OR Apache-2.0

=cut
