package Math::RiceMath::Viewfactor;

use strict;
use warnings;

use Exporter 'import';
use Carp qw(croak);
use Math::RiceMath::Viewfactor::FFI;
use Math::RiceMath::Viewfactor::Uncertain;

our $VERSION   = 'v0.1.2';
our @EXPORT_OK = ();

# Without FFI::Platypus the module still compiles; each function then croaks when called.
my $ffi
    = Math::RiceMath::Viewfactor::FFI::available()
    ? Math::RiceMath::Viewfactor::FFI::create()
    : undef;
my $kind_name = $ffi && $ffi->function( 'rm_viewfactor_error_kind_name', ['sint32'], 'string' );
my %available;    # name => true when the installed C library has its function
my @functions = (
    [ 'polygon_view_factor',   'vertices_a vertices_b work flat_tol rel_tol max_depth max_leaves' ],
    [ 'cylinder_end_to_end',   'r h' ],
    [ 'cylinder_end_to_side',  'r h' ],
    [ 'cylinder_side_to_end',  'r h' ],
    [ 'cylinder_side_to_self', 'r h' ],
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
    [ 'cone_lateral_to_base',                      'half_angle' ],
    [ 'cone_lateral_to_lateral',                   'half_angle' ],
    [ 'frustum_end_to_lateral',                    'r_end r_other h' ],
    [ 'frustum_lateral_to_end',                    'r_end r_other h' ],
    [ 'frustum_lateral_to_lateral',                'r1 r2 h' ],
);

for my $row (@functions) {
    for my $suffix ( q{}, '_f32' ) {
        my ( $name, $arguments ) = @{$row};
        my $base = $name;
        $name .= $suffix;
        if ( !$ffi ) {
            ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Install table-defined public functions.
            no strict 'refs';
            *{$name} = sub { croak "$name needs FFI::Platypus, which is not installed" };
            push @EXPORT_OK, $name;
            next;
        }
        my @args  = split /\s+/msx, $arguments;
        my $maybe = $base ne 'polygon_view_factor'
            && grep { $_ !~ /\A(?:n|known|f|area|emissivity|eb|work|q|p[012])\z/msx } @args;
        my $rectangle = $name =~ /rectangles_offset/msx;
        my $type      = $suffix ? 'float' : 'double';
        my @types     = argument_types( $type, $suffix, $rectangle, @args );
        my $enclosure = $args[0] eq 'n';

        # An older C library lacks some functions: a missing one must not stop the load.
        my $call = eval {
            $ffi->function(
                "rm_viewfactor_$name",
                [   @types,
                    (   $enclosure
                        ? ()
                        : output_type( $base, $type )
                    ),
                    'detail'
                ],
                'sint32'
            );
        };
        $available{$name} = $call ? 1 : 0;
        ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Install table-defined public functions.
        no strict 'refs';
        *{$name} = sub {
            croak "$name expects: $arguments" if @_ != @args;
            too_old($name)                    if !$call;
            return Math::RiceMath::Viewfactor::Uncertain::call( $ffi, $kind_name,
                [ $base, $suffix ],
                \@args, \@_ )
                if $maybe
                && Math::RiceMath::Viewfactor::Uncertain::wanted( \@args, \@_, $rectangle );
            my @values = prepare_values( \@args, \@_ );
            if ($rectangle) {
                my $record_class
                    = 'Math::RiceMath::Viewfactor::FFI::' . ( $suffix ? 'RectF32' : 'Rect' );
                @values[ 0, 1 ] = map { $record_class->new( %{$_} ) } @values[ 0, 1 ];
            }
            my $detail  = Math::RiceMath::Viewfactor::FFI::Detail->new();
            my $polygon = $base eq 'polygon_view_factor';
            my $out     = output_buffer($base);
            my $status  = $call->call( @values, ( $enclosure ? () : ( $polygon ? $out : \$out ) ),
                $detail );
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

# The C library lacks the function: throw the error class of a missing library, with the reason.
sub too_old {
    my ($name) = @_;
    return Math::RiceMath::Viewfactor::Error::LibraryNotFound->throw(
        {   message => "$name is not in the installed C library: the installed C library is too "
                . "old, and a newer one is needed (functions newer than v0.1.2 are listed in the POD)"
        }
    );
}

# Internal: true when the installed C library has the function. The tests use it to skip.
sub function_available {
    my ($name) = @_;
    return $available{$name} ? 1 : 0;
}

sub argument_types {
    my ( $type, $suffix, $rectangle, @args ) = @_;
    my @types;
    for my $arg (@args) {
        if ( $rectangle && $arg =~ /\Ar[12]\z/msx ) {
            push @types, "rect$suffix";
            next;
        }
        if ( $arg eq 'shields' || $arg eq 'n' || $arg =~ /\Amax_(?:depth|leaves)\z/msx ) {
            push @types, $arg eq 'n' ? 'size_t' : 'uint32';
            next;
        }
        if ( $arg =~ /\Ap[012]\z/msx ) {
            push @types, $type . '[3]';
            next;
        }
        if ( $arg =~ /\A(?:known|f|area|emissivity|eb|work|q|vertices_[ab])\z/msx ) {
            push @types, $type . '[]', 'size_t';
            next;
        }
        push @types, $type;
    }
    return @types;
}

sub output_type {
    my ( $name, $type ) = @_;
    return $name eq 'polygon_view_factor' ? $type . '[5]' : $type . '*';
}

sub output_buffer {
    my ($name) = @_;
    return $name eq 'polygon_view_factor' ? [ (0) x 5 ] : 0;
}

sub polygon_count {
    my ($values) = @_;
    croak 'polygon arrays need complete x, y, z triples' if @{$values} % 3;
    return @{$values} / 3;
}

sub prepare_values {
    my ( $names, $values ) = @_;
    my @prepared;
    for my $i ( 0 .. $#{$names} ) {
        my ( $name, $value ) = ( $names->[$i], $values->[$i] );
        if ( $name eq 'shields' || $name eq 'n' || $name =~ /\Amax_(?:depth|leaves)\z/msx ) {
            croak "$name must be a non-negative integer"
                if !defined $value || $value !~ /\A[0-9]+\z/msx;
            croak "$name must fit uint32" if $name ne 'n' && $value > 4_294_967_295;
        }
        if (   $name =~ /\A(?:known|f|area|emissivity|eb|work|q|p[012])\z/msx
            || $name =~ /\Avertices_[ab]\z/msx )
        {
            croak "$name must be an array reference" if ref $value ne 'ARRAY';
            if ( $name =~ /\Ap[012]\z/msx ) {
                croak "$name needs three coordinates" if @{$value} != 3;
                push @prepared, [ @{$value} ];
            }
            else {
                # Keep a non-null pointer even for a valid empty slice.
                my $buffer = $name eq 'work' || $name eq 'q' ? $value : [ @{$value} ];
                push @prepared, ( @{$buffer} ? $buffer : [0] ),
                    ( $names->[0] eq 'vertices_a' ? polygon_count($value) : scalar @{$value} );
            }
        }
        else { push @prepared, $value; }
    }
    return @prepared;
}

1;

__END__

=head1 NAME

Math::RiceMath::Viewfactor - radiation view factors and heat exchange between surfaces

=head1 VERSION

Version v0.1.2.

=head1 SYNOPSIS

    use strict;
    use warnings;
    use Math::RiceMath::Viewfactor qw(parallel_rectangles reciprocity coaxial_disks_f32);
    my $f = parallel_rectangles(1, 1, 1);
    printf "opposed squares: %.6f\n", $f;
    printf "reverse direction: %.6f\n", reciprocity($f, 1, 1);
    printf "disks f32: %.6f\n", coaxial_disks_f32(1, 1, 1);

=head1 DESCRIPTION

A view factor is the share of radiation that leaves one surface and lands on another. This module calculates view factors, exchange factors and enclosure heat flows. It calls the verified Rust core through the C<ricemath-viewfactor-capi> C shared library via L<FFI::Platypus>. It provides 50 functions in double and single precision. Use one length unit in each call. Areas use its square. Angles are in radians. View factors and exchange factors have no unit. The functions C<cone_lateral_to_base>, C<cone_lateral_to_lateral>, C<frustum_end_to_lateral>, C<frustum_lateral_to_end> and C<frustum_lateral_to_lateral>, with their C<_f32> forms, need a C library newer than v0.1.2; with an older one they throw C<Math::RiceMath::Viewfactor::Error::LibraryNotFound>.

=head1 INSTALLATION

Use Perl 5.20 or newer and L<FFI::Platypus> 2.00 or newer. Run C<cpanm Math::RiceMath::Viewfactor> to install the module and its runtime prerequisite L<Alien::RiceMath>, which installs the C library. To use your own C<ricemath-viewfactor-capi> shared library, set C<RICEMATH_VIEWFACTOR_LIB> to its absolute path before loading the module. Without that variable, the loader checks Alien::RiceMath, shared distribution files, FFI::CheckLib, system paths and the repository release library, in that order.

=head1 EXPORTS

Nothing is exported by default. Request names from C<@EXPORT_OK> with C<use Math::RiceMath::Viewfactor qw(coaxial_disks coaxial_disks_f32);>.

=head1 FUNCTIONS

Import the names used in each example as shown in L</EXPORTS>, or use fully qualified names. Scalar functions return Perl numbers. The solver returns C<undef>. Base functions calculate in C<double>. The C<_f32> functions round inputs and calculate in C<float>. Their sections refer to the base function for geometry, domains, errors and examples. All calls can throw the loader or Perl errors in L</ERRORS>.

=head2 cylinder_end_to_end

How much of the radiation that leaves one flat end of a can lands on the other flat end? Use it for a can-shaped oven, tank or cavity. Call: C<< cylinder_end_to_end($r, $h) >>. Inputs: C<< r >> (number; length, one unit for all lengths): Radius of the cylinder. Finite and greater than 0. C<< h >> (number; length, one unit for all lengths): Height of the cylinder (distance between the two end disks). Finite and greater than 0. Result: The view factor: a number from 0 to 1 with no unit. The call returns a plain Perl number. Errors: C<< Math::RiceMath::Viewfactor::Error::InvalidInput >> (its C<< field >> gives the first bad input) when an input is not a finite number or is outside the range above. C<< Math::RiceMath::Viewfactor::Error::NoValue >> when the numbers are valid but the result is not a finite number. Example: C<< printf "f64: %.6f\n", cylinder_end_to_end(1, 2); >>.

=head2 cylinder_end_to_end_f32

C<< cylinder_end_to_end_f32($r, $h) >>. Single precision: use the inputs, limits, return type and errors of L</cylinder_end_to_end>. In that example, replace C<cylinder_end_to_end> with C<cylinder_end_to_end_f32>.

=head2 cylinder_end_to_side

How much of the radiation that leaves one flat end of a can lands on the curved side wall? Use it when you need the share of an end that reaches the wall. Call: C<< cylinder_end_to_side($r, $h) >>. Inputs: C<< r >> (number; length, one unit for all lengths): Radius of the cylinder. Finite and greater than 0. C<< h >> (number; length, one unit for all lengths): Height of the cylinder (distance between the two end disks). Finite and greater than 0. Result: The view factor: a number from 0 to 1 with no unit. The call returns a plain Perl number. Errors: C<< Math::RiceMath::Viewfactor::Error::InvalidInput >> (its C<< field >> gives the first bad input) when an input is not a finite number or is outside the range above. C<< Math::RiceMath::Viewfactor::Error::NoValue >> when the numbers are valid but the result is not a finite number. Example: C<< printf "f64: %.6f\n", cylinder_end_to_side(1, 2); >>.

=head2 cylinder_end_to_side_f32

C<< cylinder_end_to_side_f32($r, $h) >>. Single precision: use the inputs, limits, return type and errors of L</cylinder_end_to_side>. In that example, replace C<cylinder_end_to_side> with C<cylinder_end_to_side_f32>.

=head2 cylinder_side_to_end

How much of the radiation that leaves the curved side wall lands on one flat end? Use it when you know the end-to-side value and need the reverse direction. Call: C<< cylinder_side_to_end($r, $h) >>. Inputs: C<< r >> (number; length, one unit for all lengths): Radius of the cylinder. Finite and greater than 0. C<< h >> (number; length, one unit for all lengths): Height of the cylinder (distance between the two end disks). Finite and greater than 0. Result: The view factor: a number from 0 to 1 with no unit. The call returns a plain Perl number. Errors: C<< Math::RiceMath::Viewfactor::Error::InvalidInput >> (its C<< field >> gives the first bad input) when an input is not a finite number or is outside the range above. C<< Math::RiceMath::Viewfactor::Error::NoValue >> when the numbers are valid but the result is not a finite number. Example: C<< printf "f64: %.6f\n", cylinder_side_to_end(1, 2); >>.

=head2 cylinder_side_to_end_f32

C<< cylinder_side_to_end_f32($r, $h) >>. Single precision: use the inputs, limits, return type and errors of L</cylinder_side_to_end>. In that example, replace C<cylinder_side_to_end> with C<cylinder_side_to_end_f32>.

=head2 cylinder_side_to_self

How much of the radiation that leaves the curved side wall lands on the side wall itself? A curved wall can see itself across the inside of the can. Call: C<< cylinder_side_to_self($r, $h) >>. Inputs: C<< r >> (number; length, one unit for all lengths): Radius of the cylinder. Finite and greater than 0. C<< h >> (number; length, one unit for all lengths): Height of the cylinder (distance between the two end disks). Finite and greater than 0. Result: The view factor: a number from 0 to 1 with no unit. The call returns a plain Perl number. Errors: C<< Math::RiceMath::Viewfactor::Error::InvalidInput >> (its C<< field >> gives the first bad input) when an input is not a finite number or is outside the range above. C<< Math::RiceMath::Viewfactor::Error::NoValue >> when the numbers are valid but the result is not a finite number. Example: C<< printf "f64: %.6f\n", cylinder_side_to_self(1, 2); >>.

=head2 cylinder_side_to_self_f32

C<< cylinder_side_to_self_f32($r, $h) >>. Single precision: use the inputs, limits, return type and errors of L</cylinder_side_to_self>. In that example, replace C<cylinder_side_to_self> with C<cylinder_side_to_self_f32>.

=head2 coaxial_cylinders_outer_to_inner

Two round tubes of the same length share one centre line, one inside the other. How much of the radiation that leaves the inner face of the outer tube lands on the outer face of the inner tube? Call: C<< coaxial_cylinders_outer_to_inner($r_inner, $r_outer, $l) >>. Inputs: C<< r_inner >> (number; length): Radius of the inner tube. Finite, greater than 0, and less than C<< r_outer >>. C<< r_outer >> (number; length): Radius of the outer tube. Finite and greater than C<< r_inner >>. C<< l >> (number; length): Length of both tubes. Finite and greater than 0. Result: The view factor: a number from 0 to 1 with no unit. The call returns a plain Perl number. Errors: C<< Math::RiceMath::Viewfactor::Error::InvalidInput >> when an input is not a finite number or is outside its range. C<< Math::RiceMath::Viewfactor::Error::NoValue >> when the numbers are valid but the result is not a finite number. Example: C<< printf "f64: %.6f\n", coaxial_cylinders_outer_to_inner(1, 2, 3); >>.

=head2 coaxial_cylinders_outer_to_inner_f32

C<< coaxial_cylinders_outer_to_inner_f32($r_inner, $r_outer, $l) >>. Single precision: use the inputs, limits, return type and errors of L</coaxial_cylinders_outer_to_inner>. In that example, replace C<coaxial_cylinders_outer_to_inner> with C<coaxial_cylinders_outer_to_inner_f32>.

=head2 coaxial_cylinders_inner_to_outer

Two round tubes of the same length share one centre line, one inside the other. How much of the radiation that leaves the outer face of the inner tube lands on the inner face of the outer tube? Call: C<< coaxial_cylinders_inner_to_outer($r_inner, $r_outer, $l) >>. Inputs: C<< r_inner >> (number; length): Radius of the inner tube. Finite, greater than 0, and less than C<< r_outer >>. C<< r_outer >> (number; length): Radius of the outer tube. Finite and greater than C<< r_inner >>. C<< l >> (number; length): Length of both tubes. Finite and greater than 0. Result: The view factor: a number from 0 to 1 with no unit. The call returns a plain Perl number. Errors: C<< Math::RiceMath::Viewfactor::Error::InvalidInput >> when an input is not a finite number or is outside its range. C<< Math::RiceMath::Viewfactor::Error::NoValue >> when the numbers are valid but the result is not a finite number. Example: C<< printf "f64: %.6f\n", coaxial_cylinders_inner_to_outer(1, 2, 3); >>.

=head2 coaxial_cylinders_inner_to_outer_f32

C<< coaxial_cylinders_inner_to_outer_f32($r_inner, $r_outer, $l) >>. Single precision: use the inputs, limits, return type and errors of L</coaxial_cylinders_inner_to_outer>. In that example, replace C<coaxial_cylinders_inner_to_outer> with C<coaxial_cylinders_inner_to_outer_f32>.

=head2 coaxial_cylinders_outer_to_self

Two round tubes of the same length share one centre line, one inside the other. How much of the radiation that leaves the inner face of the outer tube lands on another part of the same face? Call: C<< coaxial_cylinders_outer_to_self($r_inner, $r_outer, $l) >>. Inputs: C<< r_inner >> (number; length): Radius of the inner tube. Finite, greater than 0, and less than C<< r_outer >>. C<< r_outer >> (number; length): Radius of the outer tube. Finite and greater than C<< r_inner >>. C<< l >> (number; length): Length of both tubes. Finite and greater than 0. Result: The view factor: a number from 0 to 1 with no unit. The call returns a plain Perl number. Errors: C<< Math::RiceMath::Viewfactor::Error::InvalidInput >> when an input is not a finite number or is outside its range. C<< Math::RiceMath::Viewfactor::Error::NoValue >> when the numbers are valid but the result is not a finite number. Example: C<< printf "f64: %.6f\n", coaxial_cylinders_outer_to_self(1, 2, 3); >>.

=head2 coaxial_cylinders_outer_to_self_f32

C<< coaxial_cylinders_outer_to_self_f32($r_inner, $r_outer, $l) >>. Single precision: use the inputs, limits, return type and errors of L</coaxial_cylinders_outer_to_self>. In that example, replace C<coaxial_cylinders_outer_to_self> with C<coaxial_cylinders_outer_to_self_f32>.

=head2 coaxial_cylinders_outer_to_end

Two round tubes of the same length share one centre line, one inside the other. How much of the radiation that leaves the inner face of the outer tube lands on one ring-shaped end between the tubes? Call: C<< coaxial_cylinders_outer_to_end($r_inner, $r_outer, $l) >>. Inputs: C<< r_inner >> (number; length): Radius of the inner tube. Finite, greater than 0, and less than C<< r_outer >>. C<< r_outer >> (number; length): Radius of the outer tube. Finite and greater than C<< r_inner >>. C<< l >> (number; length): Length of both tubes. Finite and greater than 0. Result: The view factor: a number from 0 to 1 with no unit. The call returns a plain Perl number. Errors: C<< Math::RiceMath::Viewfactor::Error::InvalidInput >> when an input is not a finite number or is outside its range. C<< Math::RiceMath::Viewfactor::Error::NoValue >> when the numbers are valid but the result is not a finite number. Example: C<< printf "f64: %.6f\n", coaxial_cylinders_outer_to_end(1, 2, 3); >>.

=head2 coaxial_cylinders_outer_to_end_f32

C<< coaxial_cylinders_outer_to_end_f32($r_inner, $r_outer, $l) >>. Single precision: use the inputs, limits, return type and errors of L</coaxial_cylinders_outer_to_end>. In that example, replace C<coaxial_cylinders_outer_to_end> with C<coaxial_cylinders_outer_to_end_f32>.

=head2 coaxial_disks

How much of the radiation that leaves one round plate lands on a second round plate that faces it, with the same centre line? Use it for two round plates in a furnace, or a lamp and a round target. Call: C<< coaxial_disks($r1, $r2, $h) >>. Inputs: C<< r1 >> (number; length, one unit for all lengths): Radius of the first disk. Finite and greater than 0. C<< r2 >> (number; length, one unit for all lengths): Radius of the second disk. Finite and greater than 0. C<< h >> (number; length, one unit for all lengths): Distance between the two disks. Finite and greater than 0. Result: The view factor: a number from 0 to 1 with no unit. The call returns a plain Perl number. Errors: C<< Math::RiceMath::Viewfactor::Error::InvalidInput >> (its C<< field >> gives the first bad input) when an input is not a finite number or is outside the range above. C<< Math::RiceMath::Viewfactor::Error::NoValue >> when the numbers are valid but the result is not a finite number. Example: C<< printf "f64: %.6f\n", coaxial_disks(1, 1, 1); >>.

=head2 coaxial_disks_f32

C<< coaxial_disks_f32($r1, $r2, $h) >>. Single precision: use the inputs, limits, return type and errors of L</coaxial_disks>. In that example, replace C<coaxial_disks> with C<coaxial_disks_f32>.

=head2 disk_to_coaxial_annulus

How much of the radiation that leaves a round plate lands on a ring that faces it, with the same centre line? Use it when the target has a hole in the middle. Call: C<< disk_to_coaxial_annulus($r1, $r_inner, $r_outer, $h) >>. Inputs: C<< r1 >> (number; length, one unit for all lengths): Radius of the disk. Finite and greater than 0. C<< r_inner >> (number; length, same unit): Inner radius of the ring. Finite and at least 0. C<< r_outer >> (number; length, one unit for all lengths): Outer radius of the ring. Finite, greater than 0 and greater than C<< r_inner >>. C<< h >> (number; length, one unit for all lengths): Distance between the disk and the ring. Finite and greater than 0. Result: The view factor: a number from 0 to 1 with no unit. The call returns a plain Perl number. Errors: C<< Math::RiceMath::Viewfactor::Error::InvalidInput >> (its C<< field >> gives the first bad input) when an input is not a finite number or is outside the range above. C<< Math::RiceMath::Viewfactor::Error::NoValue >> when the numbers are valid but the result is not a finite number. Example: C<< printf "f64: %.6f\n", disk_to_coaxial_annulus(1, 0.5, 1, 2); >>.

=head2 disk_to_coaxial_annulus_f32

C<< disk_to_coaxial_annulus_f32($r1, $r_inner, $r_outer, $h) >>. Single precision: use the inputs, limits, return type and errors of L</disk_to_coaxial_annulus>. In that example, replace C<disk_to_coaxial_annulus> with C<disk_to_coaxial_annulus_f32>.

=head2 annulus_to_coaxial_disk

How much of the radiation that leaves a flat ring lands on a round plate that faces it on the same centre line? Call: C<< annulus_to_coaxial_disk($r_inner, $r_outer, $r2, $h) >>. Inputs: C<< r_inner >> (number; length): Radius of the hole of the ring. Finite, 0 or more, and less than C<< r_outer >>. C<< r_outer >> (number; length): Radius of the outside of the ring. Finite and greater than C<< r_inner >>. C<< r2 >> (number; length): Radius of the round plate. Finite and greater than 0. C<< h >> (number; length): Distance between the two planes. Finite and greater than 0. Result: The view factor: a number from 0 to 1 with no unit. The call returns a plain Perl number. Errors: C<< Math::RiceMath::Viewfactor::Error::InvalidInput >> when an input is not a finite number or is outside its range. C<< Math::RiceMath::Viewfactor::Error::NoValue >> when the numbers are valid but the result is not a finite number. Example: C<< printf "f64: %.6f\n", annulus_to_coaxial_disk(0.5, 1, 1, 2); >>.

=head2 annulus_to_coaxial_disk_f32

C<< annulus_to_coaxial_disk_f32($r_inner, $r_outer, $r2, $h) >>. Single precision: use the inputs, limits, return type and errors of L</annulus_to_coaxial_disk>. In that example, replace C<annulus_to_coaxial_disk> with C<annulus_to_coaxial_disk_f32>.

=head2 annulus_to_coaxial_annulus

How much of the radiation that leaves one flat ring lands on a second flat ring that faces it on the same centre line? Call: C<< annulus_to_coaxial_annulus($r1_inner, $r1_outer, $r2_inner, $r2_outer, $h) >>. Inputs: C<< r1_inner >> (number; length): Radius of the hole of the first ring. Finite, 0 or more, and less than C<< r1_outer >>. C<< r1_outer >> (number; length): Radius of the outside of the first ring. Finite and greater than C<< r1_inner >>. C<< r2_inner >> (number; length): Radius of the hole of the second ring. Finite, 0 or more, and less than C<< r2_outer >>. C<< r2_outer >> (number; length): Radius of the outside of the second ring. Finite and greater than C<< r2_inner >>. C<< h >> (number; length): Distance between the two planes. Finite and greater than 0. Result: The view factor: a number from 0 to 1 with no unit. The call returns a plain Perl number. Errors: C<< Math::RiceMath::Viewfactor::Error::InvalidInput >> when an input is not a finite number or is outside its range. C<< Math::RiceMath::Viewfactor::Error::NoValue >> when the numbers are valid but the result is not a finite number. Example: C<< printf "f64: %.6f\n", annulus_to_coaxial_annulus(0.5, 1, 0.5, 1, 2); >>.

=head2 annulus_to_coaxial_annulus_f32

C<< annulus_to_coaxial_annulus_f32($r1_inner, $r1_outer, $r2_inner, $r2_outer, $h) >>. Single precision: use the inputs, limits, return type and errors of L</annulus_to_coaxial_annulus>. In that example, replace C<annulus_to_coaxial_annulus> with C<annulus_to_coaxial_annulus_f32>.

=head2 element_to_parallel_rectangle

How much of the radiation that leaves a small patch lands on a rectangle that is parallel to the patch? The patch is straight under one corner of the rectangle. Use it for a sensor or a person near a hot wall. Call: C<< element_to_parallel_rectangle($a, $b, $c) >>. Inputs: C<< a >> (number; length, one unit for all lengths): First side of the rectangle. Finite and greater than 0. C<< b >> (number; length, one unit for all lengths): Second side of the rectangle. Finite and greater than 0. C<< c >> (number; length, one unit for all lengths): Distance from the patch to the plane of the rectangle. Finite and greater than 0. Result: The view factor: a number from 0 to 1 with no unit. The call returns a plain Perl number. Errors: C<< Math::RiceMath::Viewfactor::Error::InvalidInput >> (its C<< field >> gives the first bad input) when an input is not a finite number or is outside the range above. C<< Math::RiceMath::Viewfactor::Error::NoValue >> when the numbers are valid but the result is not a finite number. Example: C<< printf "f64: %.6f\n", element_to_parallel_rectangle(1, 1, 1); >>.

=head2 element_to_parallel_rectangle_f32

C<< element_to_parallel_rectangle_f32($a, $b, $c) >>. Single precision: use the inputs, limits, return type and errors of L</element_to_parallel_rectangle>. In that example, replace C<element_to_parallel_rectangle> with C<element_to_parallel_rectangle_f32>.

=head2 element_to_perpendicular_rectangle

How much of the radiation that leaves a small patch lands on a rectangle that stands at a right angle to the patch? Use it for a small spot on a floor and a wall. Call: C<< element_to_perpendicular_rectangle($a, $b, $c) >>. Inputs: C<< a >> (number; length, one unit for all lengths): Length of the rectangle side that lies in the plane of the patch. Finite and greater than 0. C<< b >> (number; length, one unit for all lengths): Height of the rectangle, away from the plane of the patch. Finite and greater than 0. C<< c >> (number; length, one unit for all lengths): Distance from the patch to the plane of the rectangle. Finite and greater than 0. Result: The view factor: a number from 0 to 1 with no unit. The call returns a plain Perl number. Errors: C<< Math::RiceMath::Viewfactor::Error::InvalidInput >> (its C<< field >> gives the first bad input) when an input is not a finite number or is outside the range above. C<< Math::RiceMath::Viewfactor::Error::NoValue >> when the numbers are valid but the result is not a finite number. Example: C<< printf "f64: %.6f\n", element_to_perpendicular_rectangle(1, 1, 1); >>.

=head2 element_to_perpendicular_rectangle_f32

C<< element_to_perpendicular_rectangle_f32($a, $b, $c) >>. Single precision: use the inputs, limits, return type and errors of L</element_to_perpendicular_rectangle>. In that example, replace C<element_to_perpendicular_rectangle> with C<element_to_perpendicular_rectangle_f32>.

=head2 element_to_coaxial_disk

How much of the radiation that leaves a small patch lands on a round plate that faces it, with the plate centre straight above the patch? Use it for a small sensor under a round lamp or window. Call: C<< element_to_coaxial_disk($r, $h) >>. Inputs: C<< r >> (number; length, one unit for all lengths): Radius of the disk. Finite and greater than 0. C<< h >> (number; length, one unit for all lengths): Distance from the patch to the disk. Finite and greater than 0. Result: The view factor: a number from 0 to 1 with no unit. The call returns a plain Perl number. Errors: C<< Math::RiceMath::Viewfactor::Error::InvalidInput >> (its C<< field >> gives the first bad input) when an input is not a finite number or is outside the range above. C<< Math::RiceMath::Viewfactor::Error::NoValue >> when the numbers are valid but the result is not a finite number. Example: C<< printf "f64: %.6f\n", element_to_coaxial_disk(1, 1); >>.

=head2 element_to_coaxial_disk_f32

C<< element_to_coaxial_disk_f32($r, $h) >>. Single precision: use the inputs, limits, return type and errors of L</element_to_coaxial_disk>. In that example, replace C<element_to_coaxial_disk> with C<element_to_coaxial_disk_f32>.

=head2 element_to_sphere

How much of the radiation that leaves a small patch lands on a ball in front of it? The patch faces the ball centre. Use it for a small sensor and a ball-shaped source, such as a tank. Call: C<< element_to_sphere($r, $d) >>. Inputs: C<< r >> (number; length, one unit for all lengths): Radius of the sphere. Finite and greater than 0. C<< d >> (number; length, one unit for all lengths): Distance from the patch to the centre of the sphere. Finite and greater than C<< r >> (the patch is outside the ball). Result: The view factor: a number from 0 to 1 with no unit. The call returns a plain Perl number. Errors: C<< Math::RiceMath::Viewfactor::Error::InvalidInput >> (its C<< field >> gives the first bad input) when an input is not a finite number or is outside the range above. C<< Math::RiceMath::Viewfactor::Error::NoValue >> when the numbers are valid but the result is not a finite number. Example: C<< printf "f64: %.6f\n", element_to_sphere(1, 2); >>.

=head2 element_to_sphere_f32

C<< element_to_sphere_f32($r, $d) >>. Single precision: use the inputs, limits, return type and errors of L</element_to_sphere>. In that example, replace C<element_to_sphere> with C<element_to_sphere_f32>.

=head2 element_to_parallel_rectangle_offset

A very small patch faces a rectangle on a parallel plane, and the rectangle is not straight above the patch. How much of the radiation that leaves the patch lands on the rectangle? Call: C<< element_to_parallel_rectangle_offset($x0, $x1, $y0, $y1, $c) >>. Inputs: C<< x0 >> (number; length): Left edge of the rectangle, measured from the point above the patch. Finite; signed. C<< x1 >> (number; length): Right edge of the rectangle. Finite and greater than C<< x0 >>. C<< y0 >> (number; length): Near edge of the rectangle. Finite; signed. C<< y1 >> (number; length): Far edge of the rectangle. Finite and greater than C<< y0 >>. C<< c >> (number; length): Distance between the patch and the plane of the rectangle. Finite and greater than 0. Result: The view factor: a number from 0 to 1 with no unit. The call returns a plain Perl number. Errors: C<< Math::RiceMath::Viewfactor::Error::InvalidInput >> when an input is not a finite number or is outside its range. C<< Math::RiceMath::Viewfactor::Error::NoValue >> when the numbers are valid but the result is not a finite number. Example: C<< printf "f64: %.6f\n", element_to_parallel_rectangle_offset(0, 1, 0, 1, 1); >>.

=head2 element_to_parallel_rectangle_offset_f32

C<< element_to_parallel_rectangle_offset_f32($x0, $x1, $y0, $y1, $c) >>. Single precision: use the inputs, limits, return type and errors of L</element_to_parallel_rectangle_offset>. In that example, replace C<element_to_parallel_rectangle_offset> with C<element_to_parallel_rectangle_offset_f32>.

=head2 element_to_perpendicular_rectangle_offset

A very small patch faces a rectangle on a plane at a right angle to the patch, and the rectangle can be shifted. How much of the radiation that leaves the patch lands on the rectangle? Call: C<< element_to_perpendicular_rectangle_offset($d, $y0, $y1, $z0, $z1) >>. Inputs: C<< d >> (number; length): Distance from the patch to the plane of the rectangle. Finite and greater than 0. C<< y0 >> (number; length): Near edge of the rectangle along the first direction. Finite; signed. C<< y1 >> (number; length): Far edge of the rectangle along the first direction. Finite and greater than C<< y0 >>. C<< z0 >> (number; length): Near edge of the rectangle along the second direction. Finite and 0 or more. C<< z1 >> (number; length): Far edge of the rectangle along the second direction. Finite and greater than C<< z0 >>. Result: The view factor: a number from 0 to 1 with no unit. The call returns a plain Perl number. Errors: C<< Math::RiceMath::Viewfactor::Error::InvalidInput >> when an input is not a finite number or is outside its range. C<< Math::RiceMath::Viewfactor::Error::NoValue >> when the numbers are valid but the result is not a finite number. Example: C<< printf "f64: %.6f\n", element_to_perpendicular_rectangle_offset(1, 0, 1, 0.5, 1.5); >>.

=head2 element_to_perpendicular_rectangle_offset_f32

C<< element_to_perpendicular_rectangle_offset_f32($d, $y0, $y1, $z0, $z1) >>. Single precision: use the inputs, limits, return type and errors of L</element_to_perpendicular_rectangle_offset>. In that example, replace C<element_to_perpendicular_rectangle_offset> with C<element_to_perpendicular_rectangle_offset_f32>.

=head2 element_to_parallel_disk_offset

A very small patch faces a round plate on a parallel plane, and the centre of the plate is not straight above the patch. How much of the radiation that leaves the patch lands on the plate? Call: C<< element_to_parallel_disk_offset($r, $h, $e) >>. Inputs: C<< r >> (number; length): Radius of the plate. Finite and greater than 0. C<< h >> (number; length): Distance between the patch and the plane of the plate. Finite and greater than 0. C<< e >> (number; length): Sideways distance from the point above the patch to the centre of the plate. Finite and 0 or more. Result: The view factor: a number from 0 to 1 with no unit. The call returns a plain Perl number. Errors: C<< Math::RiceMath::Viewfactor::Error::InvalidInput >> when an input is not a finite number or is outside its range. C<< Math::RiceMath::Viewfactor::Error::NoValue >> when the numbers are valid but the result is not a finite number. Example: C<< printf "f64: %.6f\n", element_to_parallel_disk_offset(1, 1, 0.5); >>.

=head2 element_to_parallel_disk_offset_f32

C<< element_to_parallel_disk_offset_f32($r, $h, $e) >>. Single precision: use the inputs, limits, return type and errors of L</element_to_parallel_disk_offset>. In that example, replace C<element_to_parallel_disk_offset> with C<element_to_parallel_disk_offset_f32>.

=head2 element_to_parallel_annulus_offset

A very small patch faces a flat ring on a parallel plane, and the centre of the ring is not straight above the patch. How much of the radiation that leaves the patch lands on the ring? Call: C<< element_to_parallel_annulus_offset($r_inner, $r_outer, $h, $e) >>. Inputs: C<< r_inner >> (number; length): Radius of the hole of the ring. Finite, greater than 0, and less than C<< r_outer >>. C<< r_outer >> (number; length): Radius of the outside of the ring. Finite and greater than C<< r_inner >>. C<< h >> (number; length): Distance between the patch and the plane of the ring. Finite and greater than 0. C<< e >> (number; length): Sideways distance from the point above the patch to the centre of the ring. Finite and 0 or more. Result: The view factor: a number from 0 to 1 with no unit. The call returns a plain Perl number. Errors: C<< Math::RiceMath::Viewfactor::Error::InvalidInput >> when an input is not a finite number or is outside its range. C<< Math::RiceMath::Viewfactor::Error::NoValue >> when the numbers are valid but the result is not a finite number. Example: C<< printf "f64: %.6f\n", element_to_parallel_annulus_offset(0.5, 1, 1, 0.5); >>.

=head2 element_to_parallel_annulus_offset_f32

C<< element_to_parallel_annulus_offset_f32($r_inner, $r_outer, $h, $e) >>. Single precision: use the inputs, limits, return type and errors of L</element_to_parallel_annulus_offset>. In that example, replace C<element_to_parallel_annulus_offset> with C<element_to_parallel_annulus_offset_f32>.

=head2 parallel_rectangles_offset

How much of the radiation that leaves one rectangle lands on a second parallel rectangle that can be shifted sideways and can have another size? Use it for any two parallel rectangles. Call: C<< parallel_rectangles_offset($r1, $r2, $z) >>. Inputs: C<< r1 >> (hash ref (x0, x1, y0, y1); C<< Rect >>, lengths in one unit): First rectangle, given by the corners C<< x0 >>, C<< x1 >>, C<< y0 >>, C<< y1 >>. All four are finite, with C<< x0 < x1 >> and C<< y0 < y1 >>. C<< r2 >> (hash ref (x0, x1, y0, y1); C<< Rect >>): Second rectangle, with the same rules as C<< r1 >>. It lies in a plane parallel to the first. C<< z >> (number; length, one unit for all lengths): Distance between the two planes. Finite and greater than 0. Result: The view factor: a number from 0 to 1 with no unit. The call returns a plain Perl number. Errors: C<< Math::RiceMath::Viewfactor::Error::InvalidInput >> (its C<< field >> gives the first bad input) when an input is not a finite number or is outside the range above. C<< Math::RiceMath::Viewfactor::Error::NoValue >> when the numbers are valid but the result is not a finite number. Example: C<< printf "f64: %.6f\n", parallel_rectangles_offset({ x0 => 0, x1 => 1, y0 => 0, y1 => 1 }, { x0 => 1, x1 => 2, y0 => 0, y1 => 1 }, 1); >>.

=head2 parallel_rectangles_offset_f32

C<< parallel_rectangles_offset_f32($r1, $r2, $z) >>. Single precision: use the inputs, limits, return type and errors of L</parallel_rectangles_offset>. In that example, replace C<parallel_rectangles_offset> with C<parallel_rectangles_offset_f32>.

=head2 perpendicular_rectangles_offset

How much of the radiation that leaves one rectangle lands on a second rectangle that is at a right angle to it and can be shifted or have another size? Call: C<< perpendicular_rectangles_offset($r1, $r2) >>. Inputs: C<< r1 >> (hash ref (x0, x1, y0, y1); C<< Rect >>, lengths in one unit): First rectangle, in the plane z = 0, given by the corners C<< x0 >>, C<< x1 >>, C<< y0 >>, C<< y1 >>. All four finite, with C<< x0 < x1 >> and C<< y0 < y1 >>. C<< r2 >> (hash ref (x0, x1, y0, y1); C<< Rect >>): Second rectangle, in the plane x = 0. Its C<< x0 >> and C<< x1 >> are positions along z. Same rules as C<< r1 >>. Result: The view factor: a number from 0 to 1 with no unit. The call returns a plain Perl number. Errors: C<< Math::RiceMath::Viewfactor::Error::InvalidInput >> when an input is not a finite number or is outside its range. C<< Math::RiceMath::Viewfactor::Error::NoValue >> when the numbers are valid but the result is not a finite number. Example: C<< printf "f64: %.6f\n", perpendicular_rectangles_offset({ x0 => 0, x1 => 1, y0 => 0, y1 => 1 }, { x0 => 0, x1 => 1, y0 => 0, y1 => 1 }); >>.

=head2 perpendicular_rectangles_offset_f32

C<< perpendicular_rectangles_offset_f32($r1, $r2) >>. Single precision: use the inputs, limits, return type and errors of L</perpendicular_rectangles_offset>. In that example, replace C<perpendicular_rectangles_offset> with C<perpendicular_rectangles_offset_f32>.

=head2 parallel_rectangles

How much of the radiation that leaves one rectangle lands on an equal rectangle that faces it straight on? Use it for two walls, panels or plates of the same size that face each other. Call: C<< parallel_rectangles($a, $b, $c) >>. Inputs: C<< a >> (number; length, one unit for all lengths): First side of both rectangles. Finite and greater than 0. C<< b >> (number; length, one unit for all lengths): Second side of both rectangles. Finite and greater than 0. C<< c >> (number; length, one unit for all lengths): Distance between the two rectangles. Finite and greater than 0. Result: The view factor: a number from 0 to 1 with no unit. The call returns a plain Perl number. Errors: C<< Math::RiceMath::Viewfactor::Error::InvalidInput >> (its C<< field >> gives the first bad input) when an input is not a finite number or is outside the range above. C<< Math::RiceMath::Viewfactor::Error::NoValue >> when the numbers are valid but the result is not a finite number. Example: C<< printf "f64: %.6f\n", parallel_rectangles(1, 1, 1); >>.

=head2 parallel_rectangles_f32

C<< parallel_rectangles_f32($a, $b, $c) >>. Single precision: use the inputs, limits, return type and errors of L</parallel_rectangles>. In that example, replace C<parallel_rectangles> with C<parallel_rectangles_f32>.

=head2 perpendicular_rectangles

How much of the radiation that leaves one rectangle lands on a second rectangle that meets it at a right angle along a shared edge? Use it for a floor and a wall, or two sides of a box. Call: C<< perpendicular_rectangles($w, $h, $l) >>. Inputs: C<< w >> (number; length, one unit for all lengths): Width of the first rectangle, across the shared edge. Finite and greater than 0. C<< h >> (number; length, one unit for all lengths): Height of the second rectangle, away from the shared edge. Finite and greater than 0. C<< l >> (number; length, one unit for all lengths): Length of the shared edge. Finite and greater than 0. Result: The view factor: a number from 0 to 1 with no unit. The call returns a plain Perl number. Errors: C<< Math::RiceMath::Viewfactor::Error::InvalidInput >> (its C<< field >> gives the first bad input) when an input is not a finite number or is outside the range above. C<< Math::RiceMath::Viewfactor::Error::NoValue >> when the numbers are valid but the result is not a finite number. Example: C<< printf "f64: %.6f\n", perpendicular_rectangles(1, 1, 1); >>.

=head2 perpendicular_rectangles_f32

C<< perpendicular_rectangles_f32($w, $h, $l) >>. Single precision: use the inputs, limits, return type and errors of L</perpendicular_rectangles>. In that example, replace C<perpendicular_rectangles> with C<perpendicular_rectangles_f32>.

=head2 reciprocity

You know how much surface 1 sends to surface 2, and you need the reverse: how much surface 2 sends to surface 1. This function gives it when you also know the two areas. Call: C<< reciprocity($f12, $a1, $a2) >>. Inputs: C<< f12 >> (number; no unit): View factor from surface 1 to surface 2. Finite number from 0 to 1. C<< a1 >> (number; area, any unit; same unit as C<< a2 >>): Area of surface 1. Finite and greater than 0. C<< a2 >> (number; area): Area of surface 2. Finite and greater than 0. Result: The view factor from surface 2 to surface 1: a number from 0 to 1 with no unit. The call returns a plain Perl number. Errors: C<< Math::RiceMath::Viewfactor::Error::InvalidInput >> when an input is outside the range above. C<< Math::RiceMath::Viewfactor::Error::NoValue >> when the result is greater than 1, because the three inputs do not fit one real shape. Example: C<< printf "f64: %.6f\n", reciprocity(0.2, 1, 2); >>.

=head2 reciprocity_f32

C<< reciprocity_f32($f12, $a1, $a2) >>. Single precision: use the inputs, limits, return type and errors of L</reciprocity>. In that example, replace C<reciprocity> with C<reciprocity_f32>.

=head2 summation_remainder

You know the view factors from one surface to some other surfaces of a closed space, and you need the last one. This function gives the share that is left. Call: C<< summation_remainder($known) >>. Inputs: C<< known >> (array ref of numbers; list of numbers, no unit): View factors from one surface to the other surfaces, one for each surface that you know. Each is finite and from 0 to 1. The list can be empty. Result: The view factor that is left: one minus the sum of the list, as a number from 0 to 1. A sum that is above 1 only by rounding gives 0. The call returns a plain Perl number. Errors: C<< Math::RiceMath::Viewfactor::Error::InvalidInput >> when a value in the list is outside 0 to 1. C<< Math::RiceMath::Viewfactor::Error::NoValue >> when the sum is clearly greater than 1. Example: C<< printf "f64: %.6f\n", summation_remainder([ 0.2, 0.3 ]); >>.

=head2 summation_remainder_f32

C<< summation_remainder_f32($known) >>. Single precision: use the inputs, limits, return type and errors of L</summation_remainder>. In that example, replace C<summation_remainder> with C<summation_remainder_f32>.

=head2 two_surface_exchange

Two grey surfaces exchange heat by radiation and see only each other. This function gives one number that links their temperatures to the heat flow, with the emissivity of both surfaces taken into account. Call: C<< two_surface_exchange($e1, $e2, $a1, $a2, $f12) >>. Inputs: C<< e1 >> (number; no unit): Emissivity of surface 1. Finite, greater than 0 and at most 1. C<< e2 >> (number; no unit): Emissivity of surface 2. Finite, greater than 0 and at most 1. C<< a1 >> (number; area): Area of surface 1. Finite and greater than 0. C<< a2 >> (number; area, same unit as C<< a1 >>): Area of surface 2. Finite and greater than 0. C<< f12 >> (number; no unit): View factor from surface 1 to surface 2. Finite, greater than 0 and at most 1. Result: The exchange factor: a number with no unit. Heat flow is sigma times C<< a1 >> times this factor times (T1 to the power 4 minus T2 to the power 4). The call returns a plain Perl number. Errors: C<< Math::RiceMath::Viewfactor::Error::InvalidInput >> when an input is not a finite number or is outside its range. C<< Math::RiceMath::Viewfactor::Error::NoValue >> when the numbers are valid but the result is not a finite number. C<< Math::RiceMath::Viewfactor::Error::NoValue >> also when the reverse view factor would be greater than 1. Example: C<< printf "f64: %.6f\n", two_surface_exchange(0.8, 0.5, 1, 1, 0.2); >>.

=head2 two_surface_exchange_f32

C<< two_surface_exchange_f32($e1, $e2, $a1, $a2, $f12) >>. Single precision: use the inputs, limits, return type and errors of L</two_surface_exchange>. In that example, replace C<two_surface_exchange> with C<two_surface_exchange_f32>.

=head2 reradiating_exchange

Two grey surfaces exchange heat by radiation, and a third surface in the same space gives back all it receives (it neither gains nor loses heat). This function gives the exchange factor of the pair. Call: C<< reradiating_exchange($e1, $e2, $a1, $a2, $f12) >>. Inputs: C<< e1 >> (number; no unit): Emissivity of surface 1. Finite, greater than 0 and at most 1. C<< e2 >> (number; no unit): Emissivity of surface 2. Finite, greater than 0 and at most 1. C<< a1 >> (number; area): Area of surface 1. Finite and greater than 0. C<< a2 >> (number; area, same unit as C<< a1 >>): Area of surface 2. Finite and greater than 0. C<< f12 >> (number; no unit): View factor from surface 1 to surface 2. Finite, greater than 0 and at most 1. Result: The exchange factor: a number with no unit. The call returns a plain Perl number. Errors: C<< Math::RiceMath::Viewfactor::Error::InvalidInput >> when an input is not a finite number or is outside its range. C<< Math::RiceMath::Viewfactor::Error::NoValue >> when the numbers are valid but the result is not a finite number. C<< Math::RiceMath::Viewfactor::Error::NoValue >> also when the reverse view factor would be greater than 1. Example: C<< printf "f64: %.6f\n", reradiating_exchange(0.8, 0.5, 1, 1, 0.2); >>.

=head2 reradiating_exchange_f32

C<< reradiating_exchange_f32($e1, $e2, $a1, $a2, $f12) >>. Single precision: use the inputs, limits, return type and errors of L</reradiating_exchange>. In that example, replace C<reradiating_exchange> with C<reradiating_exchange_f32>.

=head2 shielded_plates_exchange

Two very large parallel grey plates exchange heat, and thin shields stand between them. This function gives the exchange factor with the shields. Call: C<< shielded_plates_exchange($e1, $e2, $e_shield, $shields) >>. Inputs: C<< e1 >> (number; no unit): Emissivity of plate 1. Finite, greater than 0 and at most 1. C<< e2 >> (number; no unit): Emissivity of plate 2. Finite, greater than 0 and at most 1. C<< e_shield >> (number; no unit): Emissivity of each shield (the same for all). Finite, greater than 0 and at most 1. C<< shields >> (integer; count): Number of shields. Whole number from 0 to 4,294,967,295. Result: The exchange factor: a number with no unit. The call returns a plain Perl number. Errors: C<< Math::RiceMath::Viewfactor::Error::InvalidInput >> when an input is not a finite number or is outside its range. C<< Math::RiceMath::Viewfactor::Error::NoValue >> when the numbers are valid but the result is not a finite number. Example: C<< printf "f64: %.6f\n", shielded_plates_exchange(0.8, 0.5, 0.1, 2); >>.

=head2 shielded_plates_exchange_f32

C<< shielded_plates_exchange_f32($e1, $e2, $e_shield, $shields) >>. Single precision: use the inputs, limits, return type and errors of L</shielded_plates_exchange>. In that example, replace C<shielded_plates_exchange> with C<shielded_plates_exchange_f32>.

=head2 gray_enclosure_heat_flows

A closed space has n grey walls. You know the view factors, areas, emissivities and the emissive power of each wall. This function gives the heat flow that leaves each wall. Call: C<< gray_enclosure_heat_flows($n, $f, $area, $emissivity, $eb, $work, $q) >>. Inputs: C<< n >> (integer; count): Number of walls. Whole number greater than 0. C<< f >> (array ref of numbers; no unit): View factors, row by row: C<< n >> times C<< n >> numbers. Each row sums to 1 within 2^-10. You must give values that obey reciprocity. C<< area >> (array ref of numbers; area): Area of each wall: C<< n >> numbers. Finite and greater than 0. C<< emissivity >> (array ref of numbers; no unit): Emissivity of each wall: C<< n >> numbers. Finite, greater than 0 and at most 1. C<< eb >> (array ref of numbers; power per area): Emissive power (blackbody) of each wall: C<< n >> numbers. Finite and 0 or more. C<< work >> (array ref of numbers; scratch space): Work area. The function writes it. At least C<< n*(n+1) >> numbers. It must not overlap another argument. C<< q >> (array ref of numbers; power): Output: the heat flow that leaves each wall. The function writes it. Exactly C<< n >> numbers. Result: Nothing. The heat flows are written into C<< q >>. The call returns C<< undef >>. Errors: C<< Math::RiceMath::Viewfactor::Error::InvalidInput >> when a count, an array length or a value is outside its range (the first bad argument in the order of the call is named). C<< Math::RiceMath::Viewfactor::Error::NoValue >> when a pivot is zero or a result is not a finite number. The function may have changed C<< work >> and C<< q >> before it failed. Example: C<< my @f    = ( 0, 1, 1, 0 ); my @work = (0) x 6; my @q    = ( 0, 0 ); gray_enclosure_heat_flows( 2, \@f, [ 1, 1 ], [ 0.8, 0.8 ], [ 100, 50 ], \@work, \@q ); printf "%.4f %.4f\n", @q; >>.

=head2 gray_enclosure_heat_flows_f32

C<< gray_enclosure_heat_flows_f32($n, $f, $area, $emissivity, $eb, $work, $q) >>. Single precision: use the inputs, limits, return type and errors of L</gray_enclosure_heat_flows>. In that example, replace C<gray_enclosure_heat_flows> with C<gray_enclosure_heat_flows_f32>.

=head2 sphere_to_coaxial_disk

How much of the radiation that leaves a ball lands on a round plate that faces it, with the plate centre on the line through the ball centre? Use it for a lamp or a heat source and a round target. Call: C<< sphere_to_coaxial_disk($r, $h) >>. Inputs: C<< r >> (number; length, one unit for all lengths): Radius of the disk. Finite and greater than 0. C<< h >> (number; length, one unit for all lengths): Distance from the centre of the sphere to the plane of the disk. Finite and greater than 0. Result: The view factor: a number from 0 to 1 with no unit. The call returns a plain Perl number. Errors: C<< Math::RiceMath::Viewfactor::Error::InvalidInput >> (its C<< field >> gives the first bad input) when an input is not a finite number or is outside the range above. C<< Math::RiceMath::Viewfactor::Error::NoValue >> when the numbers are valid but the result is not a finite number. Example: C<< printf "f64: %.6f\n", sphere_to_coaxial_disk(1, 2); >>.

=head2 sphere_to_coaxial_disk_f32

C<< sphere_to_coaxial_disk_f32($r, $h) >>. Single precision: use the inputs, limits, return type and errors of L</sphere_to_coaxial_disk>. In that example, replace C<sphere_to_coaxial_disk> with C<sphere_to_coaxial_disk_f32>.

=head2 sphere_to_rectangle_corner

How much of the radiation that leaves a ball lands on a rectangle, when the ball is straight above one corner of the rectangle? Put four such rectangles together to get a rectangle that is under the ball centre. Call: C<< sphere_to_rectangle_corner($a, $b, $h) >>. Inputs: C<< a >> (number; length, one unit for all lengths): First side of the rectangle. Finite and greater than 0. C<< b >> (number; length, one unit for all lengths): Second side of the rectangle. Finite and greater than 0. C<< h >> (number; length, one unit for all lengths): Distance from the centre of the sphere to the plane of the rectangle. Finite and greater than 0. Result: The view factor: a number from 0 to 1 with no unit. The call returns a plain Perl number. Errors: C<< Math::RiceMath::Viewfactor::Error::InvalidInput >> (its C<< field >> gives the first bad input) when an input is not a finite number or is outside the range above. C<< Math::RiceMath::Viewfactor::Error::NoValue >> when the numbers are valid but the result is not a finite number. Example: C<< printf "f64: %.6f\n", sphere_to_rectangle_corner(1, 1, 1); >>.

=head2 sphere_to_rectangle_corner_f32

C<< sphere_to_rectangle_corner_f32($a, $b, $h) >>. Single precision: use the inputs, limits, return type and errors of L</sphere_to_rectangle_corner>. In that example, replace C<sphere_to_rectangle_corner> with C<sphere_to_rectangle_corner_f32>.

=head2 concentric_spheres

How much of the radiation that leaves the inside of a large ball lands on a smaller ball at its centre? Use it for a hot ball in a spherical shell. Call: C<< concentric_spheres($r_inner, $r_outer) >>. Inputs: C<< r_inner >> (number; length, one unit for all lengths): Radius of the inner sphere. Finite and greater than 0. C<< r_outer >> (number; length, one unit for all lengths): Radius of the outer sphere. Finite, greater than 0 and greater than C<< r_inner >>. Result: The view factor: a number from 0 to 1 with no unit. It is the share of the outer sphere that the inner sphere takes. The call returns a plain Perl number. Errors: C<< Math::RiceMath::Viewfactor::Error::InvalidInput >> (its C<< field >> gives the first bad input) when an input is not a finite number or is outside the range above. C<< Math::RiceMath::Viewfactor::Error::NoValue >> when the numbers are valid but the result is not a finite number. Example: C<< printf "f64: %.6f\n", concentric_spheres(1, 2); >>.

=head2 concentric_spheres_f32

C<< concentric_spheres_f32($r_inner, $r_outer) >>. Single precision: use the inputs, limits, return type and errors of L</concentric_spheres>. In that example, replace C<concentric_spheres> with C<concentric_spheres_f32>.

=head2 sphere_to_parallel_rectangle_offset

How much of the radiation that leaves a small ball lands on a rectangle in a plane at some distance from the ball, where the rectangle can be shifted sideways? Call: C<< sphere_to_parallel_rectangle_offset($x0, $x1, $y0, $y1, $h) >>. Inputs: C<< x0 >> (number; length): Left edge of the rectangle, measured from the point nearest to the ball centre. Finite; signed. C<< x1 >> (number; length): Right edge of the rectangle. Finite and greater than C<< x0 >>. C<< y0 >> (number; length): Near edge of the rectangle. Finite; signed. C<< y1 >> (number; length): Far edge of the rectangle. Finite and greater than C<< y0 >>. C<< h >> (number; length): Distance from the ball centre to the plane of the rectangle. Finite and greater than 0. Result: The view factor: a number from 0 to 1 with no unit. The call returns a plain Perl number. Errors: C<< Math::RiceMath::Viewfactor::Error::InvalidInput >> when an input is not a finite number or is outside its range. C<< Math::RiceMath::Viewfactor::Error::NoValue >> when the numbers are valid but the result is not a finite number. Example: C<< printf "f64: %.6f\n", sphere_to_parallel_rectangle_offset(0, 1, 0, 1, 1); >>.

=head2 sphere_to_parallel_rectangle_offset_f32

C<< sphere_to_parallel_rectangle_offset_f32($x0, $x1, $y0, $y1, $h) >>. Single precision: use the inputs, limits, return type and errors of L</sphere_to_parallel_rectangle_offset>. In that example, replace C<sphere_to_parallel_rectangle_offset> with C<sphere_to_parallel_rectangle_offset_f32>.

=head2 sphere_to_coaxial_annulus

How much of the radiation that leaves a ball lands on a flat ring whose centre line goes through the centre of the ball? Call: C<< sphere_to_coaxial_annulus($r_inner, $r_outer, $h) >>. Inputs: C<< r_inner >> (number; length): Radius of the hole of the ring. Finite, 0 or more, and less than C<< r_outer >>. C<< r_outer >> (number; length): Radius of the outside of the ring. Finite and greater than C<< r_inner >>. C<< h >> (number; length): Distance from the ball centre to the plane of the ring. Finite and greater than 0. Result: The view factor: a number from 0 to 1 with no unit. The call returns a plain Perl number. Errors: C<< Math::RiceMath::Viewfactor::Error::InvalidInput >> when an input is not a finite number or is outside its range. C<< Math::RiceMath::Viewfactor::Error::NoValue >> when the numbers are valid but the result is not a finite number. Example: C<< printf "f64: %.6f\n", sphere_to_coaxial_annulus(0.5, 1, 2); >>.

=head2 sphere_to_coaxial_annulus_f32

C<< sphere_to_coaxial_annulus_f32($r_inner, $r_outer, $h) >>. Single precision: use the inputs, limits, return type and errors of L</sphere_to_coaxial_annulus>. In that example, replace C<sphere_to_coaxial_annulus> with C<sphere_to_coaxial_annulus_f32>.

=head2 sphere_to_triangle

How much of the radiation that leaves a ball lands on a flat triangle? You give the three corners of the triangle, measured from the centre of the ball. Call: C<< sphere_to_triangle($p0, $p1, $p2) >>. Inputs: C<< p0 >> (array ref of 3 numbers; array of 3 lengths): First corner of the triangle (x, y, z). Finite numbers. The centre of the ball must not be in the plane of the triangle. C<< p1 >> (array ref of 3 numbers; array of 3 lengths): Second corner. Finite numbers. C<< p2 >> (array ref of 3 numbers; array of 3 lengths): Third corner. Finite numbers. Result: The view factor: a number from 0 to 1 with no unit. The call returns a plain Perl number. Errors: C<< Math::RiceMath::Viewfactor::Error::InvalidInput >> when an input is not a finite number or is outside its range. C<< Math::RiceMath::Viewfactor::Error::NoValue >> when the numbers are valid but the result is not a finite number. Example: C<< printf "f64: %.6f\n", sphere_to_triangle([ 0, 0, 1 ], [ 1, 0, 1 ], [ 0, 1, 1 ]); >>.

=head2 sphere_to_triangle_f32

C<< sphere_to_triangle_f32($p0, $p1, $p2) >>. Single precision: use the inputs, limits, return type and errors of L</sphere_to_triangle>. In that example, replace C<sphere_to_triangle> with C<sphere_to_triangle_f32>.

=head2 crossed_strings

How much of the radiation that leaves one strip lands on another strip, when you can measure the crossed and the uncrossed string lengths between the strip ends? Use it for any long enclosure with flat sides. Call: C<< crossed_strings($crossed, $uncrossed, $w1) >>. Inputs: C<< crossed >> (number; length, one unit for all lengths): Sum of the lengths of the two crossed strings. Finite and greater than 0. C<< uncrossed >> (number; length, one unit for all lengths): Sum of the lengths of the two uncrossed strings. Finite and greater than 0. C<< w1 >> (number; length, one unit for all lengths): Width of the first strip. Finite and greater than 0. Result: The view factor: a number from 0 to 1 with no unit. The call returns a plain Perl number. Errors: C<< Math::RiceMath::Viewfactor::Error::InvalidInput >> when an input is not a finite number greater than 0. C<< Math::RiceMath::Viewfactor::Error::NoValue >> when the result is outside the range 0 to 1 (the lengths do not fit one real shape), or is not finite. Example: C<< printf "f64: %.6f\n", crossed_strings(2.8284, 2, 1); >>.

=head2 crossed_strings_f32

C<< crossed_strings_f32($crossed, $uncrossed, $w1) >>. Single precision: use the inputs, limits, return type and errors of L</crossed_strings>. In that example, replace C<crossed_strings> with C<crossed_strings_f32>.

=head2 parallel_strips

How much of the radiation that leaves one long strip lands on an equal strip that faces it straight on? Use it for two long walls or plates of the same width. Call: C<< parallel_strips($w, $h) >>. Inputs: C<< w >> (number; length, one unit for all lengths): Width of both strips. Finite and greater than 0. C<< h >> (number; length, one unit for all lengths): Distance between the strips. Finite and greater than 0. Result: The view factor: a number from 0 to 1 with no unit. The call returns a plain Perl number. Errors: C<< Math::RiceMath::Viewfactor::Error::InvalidInput >> (its C<< field >> gives the first bad input) when an input is not a finite number or is outside the range above. C<< Math::RiceMath::Viewfactor::Error::NoValue >> when the numbers are valid but the result is not a finite number. Example: C<< printf "f64: %.6f\n", parallel_strips(1, 1); >>.

=head2 parallel_strips_f32

C<< parallel_strips_f32($w, $h) >>. Single precision: use the inputs, limits, return type and errors of L</parallel_strips>. In that example, replace C<parallel_strips> with C<parallel_strips_f32>.

=head2 strips_common_edge

How much of the radiation that leaves one long strip lands on a second long strip that shares one edge with it and meets it at an angle? Use it for two walls of a long duct or a roof. Call: C<< strips_common_edge($w1, $w2, $angle) >>. Inputs: C<< w1 >> (number; length, one unit for all lengths): Width of the first strip. Finite and greater than 0. C<< w2 >> (number; length, one unit for all lengths): Width of the second strip. Finite and greater than 0. C<< angle >> (number; radian): Angle between the two strips. Finite, greater than 0 and less than pi. Result: The view factor: a number from 0 to 1 with no unit. The call returns a plain Perl number. Errors: C<< Math::RiceMath::Viewfactor::Error::InvalidInput >> (its C<< field >> gives the first bad input) when an input is not a finite number or is outside the range above. C<< Math::RiceMath::Viewfactor::Error::NoValue >> when the numbers are valid but the result is not a finite number. Example: C<< printf "f64: %.6f\n", strips_common_edge(1, 1, 1.5708); >>.

=head2 strips_common_edge_f32

C<< strips_common_edge_f32($w1, $w2, $angle) >>. Single precision: use the inputs, limits, return type and errors of L</strips_common_edge>. In that example, replace C<strips_common_edge> with C<strips_common_edge_f32>.

=head2 parallel_strips_offset

How much of the radiation that leaves one long strip lands on a parallel strip that can be shifted sideways and can have another width? Use it for any two parallel strips. Call: C<< parallel_strips_offset($w1, $w2, $s, $h) >>. Inputs: C<< w1 >> (number; length, one unit for all lengths): Width of the first strip. Finite and greater than 0. C<< w2 >> (number; length, one unit for all lengths): Width of the second strip. Finite and greater than 0. C<< s >> (number; length, same unit as the other lengths): Sideways shift of the start of the second strip; it can be negative. Finite number, any sign. C<< h >> (number; length, one unit for all lengths): Distance between the strips. Finite and greater than 0. Result: The view factor: a number from 0 to 1 with no unit. The call returns a plain Perl number. Errors: C<< Math::RiceMath::Viewfactor::Error::InvalidInput >> (its C<< field >> gives the first bad input) when an input is not a finite number or is outside the range above. C<< Math::RiceMath::Viewfactor::Error::NoValue >> when the numbers are valid but the result is not a finite number. Example: C<< printf "f64: %.6f\n", parallel_strips_offset(1, 1, 0.5, 1); >>.

=head2 parallel_strips_offset_f32

C<< parallel_strips_offset_f32($w1, $w2, $s, $h) >>. Single precision: use the inputs, limits, return type and errors of L</parallel_strips_offset>. In that example, replace C<parallel_strips_offset> with C<parallel_strips_offset_f32>.

=head2 parallel_cylinders

How much of the radiation that leaves one long round pipe lands on an equal pipe next to it? Use it for two pipes or wires that run side by side. Call: C<< parallel_cylinders($r, $d) >>. Inputs: C<< r >> (number; length, one unit for all lengths): Radius of both cylinders. Finite and greater than 0. C<< d >> (number; length, one unit for all lengths): Distance between the two axes. Finite and at least C<< 2 r >> (the pipes may touch, but not overlap). Result: The view factor: a number from 0 to 1 with no unit. The call returns a plain Perl number. Errors: C<< Math::RiceMath::Viewfactor::Error::InvalidInput >> (its C<< field >> gives the first bad input) when an input is not a finite number or is outside the range above. C<< Math::RiceMath::Viewfactor::Error::NoValue >> when the numbers are valid but the result is not a finite number. Example: C<< printf "f64: %.6f\n", parallel_cylinders(1, 3); >>.

=head2 parallel_cylinders_f32

C<< parallel_cylinders_f32($r, $d) >>. Single precision: use the inputs, limits, return type and errors of L</parallel_cylinders>. In that example, replace C<parallel_cylinders> with C<parallel_cylinders_f32>.

=head2 concentric_cylinders

How much of the radiation that leaves the inside of a long outer pipe lands on a long inner pipe that has the same axis? Use it for a pipe in a pipe. Call: C<< concentric_cylinders($r_inner, $r_outer) >>. Inputs: C<< r_inner >> (number; length, one unit for all lengths): Radius of the inner cylinder. Finite and greater than 0. C<< r_outer >> (number; length, one unit for all lengths): Radius of the outer cylinder. Finite, greater than 0 and greater than C<< r_inner >>. Result: The view factor: a number from 0 to 1 with no unit. The call returns a plain Perl number. Errors: C<< Math::RiceMath::Viewfactor::Error::InvalidInput >> (its C<< field >> gives the first bad input) when an input is not a finite number or is outside the range above. C<< Math::RiceMath::Viewfactor::Error::NoValue >> when the numbers are valid but the result is not a finite number. Example: C<< printf "f64: %.6f\n", concentric_cylinders(1, 2); >>.

=head2 concentric_cylinders_f32

C<< concentric_cylinders_f32($r_inner, $r_outer) >>. Single precision: use the inputs, limits, return type and errors of L</concentric_cylinders>. In that example, replace C<concentric_cylinders> with C<concentric_cylinders_f32>.

=head2 plane_to_tube_row

How much of the radiation that leaves a large flat wall lands on a row of equal tubes in front of it? Use it for a boiler wall with a row of tubes, or a heat exchanger. Call: C<< plane_to_tube_row($d, $s) >>. Inputs: C<< d >> (number; length, one unit for all lengths): Outer diameter of one tube. Finite and greater than 0. C<< s >> (number; length, one unit for all lengths): Distance between the centres of two next tubes (the pitch). Finite and at least C<< d >>. Result: The view factor: a number from 0 to 1 with no unit. The call returns a plain Perl number. Errors: C<< Math::RiceMath::Viewfactor::Error::InvalidInput >> (its C<< field >> gives the first bad input) when an input is not a finite number or is outside the range above. C<< Math::RiceMath::Viewfactor::Error::NoValue >> when the numbers are valid but the result is not a finite number. Example: C<< printf "f64: %.6f\n", plane_to_tube_row(1, 2); >>.

=head2 plane_to_tube_row_f32

C<< plane_to_tube_row_f32($d, $s) >>. Single precision: use the inputs, limits, return type and errors of L</plane_to_tube_row>. In that example, replace C<plane_to_tube_row> with C<plane_to_tube_row_f32>.

=head2 strip_to_cylinder

How much of the radiation that leaves a strip of a flat wall lands on a long pipe that runs parallel to the wall? Use it to find how much of a wall a pipe sees. Call: C<< strip_to_cylinder($r, $b1, $b2, $c) >>. Inputs: C<< r >> (number; length, one unit for all lengths): Radius of the cylinder. Finite and greater than 0. C<< b1 >> (number; length, same unit as the other lengths): Start of the strip, measured on the plane from the foot of the pipe axis. Finite number, any sign. C<< b2 >> (number; length, same unit as the other lengths): End of the strip. Finite and greater than C<< b1 >>. C<< c >> (number; length, one unit for all lengths): Distance from the pipe axis to the plane. Finite and greater than C<< r >>. Result: The view factor: a number from 0 to 1 with no unit. The call returns a plain Perl number. Errors: C<< Math::RiceMath::Viewfactor::Error::InvalidInput >> (its C<< field >> gives the first bad input) when an input is not a finite number or is outside the range above. C<< Math::RiceMath::Viewfactor::Error::NoValue >> when the numbers are valid but the result is not a finite number. Example: C<< printf "f64: %.6f\n", strip_to_cylinder(1, 0, 1, 2); >>.

=head2 strip_to_cylinder_f32

C<< strip_to_cylinder_f32($r, $b1, $b2, $c) >>. Single precision: use the inputs, limits, return type and errors of L</strip_to_cylinder>. In that example, replace C<strip_to_cylinder> with C<strip_to_cylinder_f32>.

=head2 parallel_cylinders_unequal

Two long parallel round rods have different radii. How much of the radiation that leaves the first rod lands on the second rod? Call: C<< parallel_cylinders_unequal($r1, $r2, $d) >>. Inputs: C<< r1 >> (number; length): Radius of rod 1. Finite and greater than 0. C<< r2 >> (number; length): Radius of rod 2. Finite and greater than 0. C<< d >> (number; length): Distance between the two centre lines. Finite, greater than 0 and at least C<< r1 + r2 >>. The rods may touch. Result: The view factor: a number from 0 to 1 with no unit. The call returns a plain Perl number. Errors: C<< Math::RiceMath::Viewfactor::Error::InvalidInput >> when an input is not a finite number or is outside its range. C<< Math::RiceMath::Viewfactor::Error::NoValue >> when the numbers are valid but the result is not a finite number. Example: C<< printf "f64: %.6f\n", parallel_cylinders_unequal(1, 2, 4); >>.

=head2 parallel_cylinders_unequal_f32

C<< parallel_cylinders_unequal_f32($r1, $r2, $d) >>. Single precision: use the inputs, limits, return type and errors of L</parallel_cylinders_unequal>. In that example, replace C<parallel_cylinders_unequal> with C<parallel_cylinders_unequal_f32>.

=head2 cone_lateral_to_base

From the side wall of a closed cone to its base disk. Call: C<< cone_lateral_to_base($half_angle) >>. C<< half_angle >> is the half angle at the apex in radians, above 0 and below pi/2. Result: the view factor, with no unit. Errors: C<< Math::RiceMath::Viewfactor::Error::InvalidInput >> (its C<< field >> gives the first bad input) and C<< Math::RiceMath::Viewfactor::Error::NoValue >>. Example: C<< printf "f64: %.6f\n", cone_lateral_to_base(0.5); >>.

=head2 cone_lateral_to_base_f32

C<< cone_lateral_to_base_f32($half_angle) >>. Single precision: use the inputs, limits, return type and errors of L</cone_lateral_to_base>.

=head2 cone_lateral_to_lateral

From the side wall of a closed cone to itself. Call: C<< cone_lateral_to_lateral($half_angle) >>. C<< half_angle >> is the half angle at the apex in radians, above 0 and below pi/2. Result: the view factor, with no unit. Errors: C<< Math::RiceMath::Viewfactor::Error::InvalidInput >> (its C<< field >> gives the first bad input) and C<< Math::RiceMath::Viewfactor::Error::NoValue >>. Example: C<< printf "f64: %.6f\n", cone_lateral_to_lateral(0.5); >>.

=head2 cone_lateral_to_lateral_f32

C<< cone_lateral_to_lateral_f32($half_angle) >>. Single precision: use the inputs, limits, return type and errors of L</cone_lateral_to_lateral>.

=head2 frustum_end_to_lateral

From one end disk of a closed frustum to its side wall. Call: C<< frustum_end_to_lateral($r_end, $r_other, $h) >>. The radii and the axial height are lengths in one unit, finite and above 0. Result: the view factor, with no unit. Errors: C<< Math::RiceMath::Viewfactor::Error::InvalidInput >> (its C<< field >> gives the first bad input) and C<< Math::RiceMath::Viewfactor::Error::NoValue >>. Example: C<< printf "f64: %.6f\n", frustum_end_to_lateral(1, 2, 1); >>.

=head2 frustum_end_to_lateral_f32

C<< frustum_end_to_lateral_f32($r_end, $r_other, $h) >>. Single precision: use the inputs, limits, return type and errors of L</frustum_end_to_lateral>.

=head2 frustum_lateral_to_end

From the side wall of a closed frustum to one end disk. Call: C<< frustum_lateral_to_end($r_end, $r_other, $h) >>. The radii and the axial height are lengths in one unit, finite and above 0. Result: the view factor, with no unit. Errors: C<< Math::RiceMath::Viewfactor::Error::InvalidInput >> (its C<< field >> gives the first bad input) and C<< Math::RiceMath::Viewfactor::Error::NoValue >>. Example: C<< printf "f64: %.6f\n", frustum_lateral_to_end(1, 2, 1); >>.

=head2 frustum_lateral_to_end_f32

C<< frustum_lateral_to_end_f32($r_end, $r_other, $h) >>. Single precision: use the inputs, limits, return type and errors of L</frustum_lateral_to_end>.

=head2 frustum_lateral_to_lateral

From the side wall of a closed frustum to itself. Call: C<< frustum_lateral_to_lateral($r1, $r2, $h) >>. The radii and the axial height are lengths in one unit, finite and above 0. Result: the view factor, with no unit. Errors: C<< Math::RiceMath::Viewfactor::Error::InvalidInput >> (its C<< field >> gives the first bad input) and C<< Math::RiceMath::Viewfactor::Error::NoValue >>. Example: C<< printf "f64: %.6f\n", frustum_lateral_to_lateral(1, 2, 1); >>.

=head2 frustum_lateral_to_lateral_f32

C<< frustum_lateral_to_lateral_f32($r1, $r2, $h) >>. Single precision: use the inputs, limits, return type and errors of L</frustum_lateral_to_lateral>.

=head2 polygon_view_factor

Call C<polygon_view_factor(\@a, \@b, \@work, $flat_tol, $rel_tol, $max_depth, $max_leaves)>.
Vertex arrays contain packed x, y, z triples in one length unit. The scratch array
needs at least C<@a + @b + 6> numbers and is changed in place. Both polygons must
be flat. The return array reference contains C<f_ab, f_ba, area_a, area_b,
error_estimate>; areas use squared length units. The tolerances are relative,
and the depth and leaf limits are nonnegative integers that fit uint32.
The usual error classes report invalid geometry and integration controls.
These functions require a C library that exports the polygon entry points.

=head2 polygon_view_factor_f32

Call C<polygon_view_factor_f32(\@a, \@b, \@work, $flat_tol, $rel_tol, $max_depth, $max_leaves)>.
The single precision form of C<polygon_view_factor>, with the same arrays, controls
and five-element result. Inputs are converted to float before the native call.

=head1 ERRORS

Catch exceptions with C<eval>. Save C<$@> at once. Use C<< ->isa >> to test the class. Each class below is under C<Math::RiceMath::Viewfactor::Error>: C<Math::RiceMath::Viewfactor::Error::InvalidInput>: an input is outside its domain. The first bad argument is named. C<Math::RiceMath::Viewfactor::Error::NoValue>: the inputs together give no valid result. Examples are overflow and a sum above one. The solver also throws this for a zero pivot. C<Math::RiceMath::Viewfactor::Error::NullPointer>: the C library received a null pointer. C<Math::RiceMath::Viewfactor::Error::Panic>: the Rust core panicked. C<Math::RiceMath::Viewfactor::Error::UnknownError>: the C library returned an unknown error kind. These faults should not occur with valid use. C<Math::RiceMath::Viewfactor::Error::LibraryNotFound>: the loader did not find the shared library. Its message gives the release page or names the invalid C<RICEMATH_VIEWFACTOR_LIB> path. This error has no C detail fields. Errors stringify to their message. C errors have hash fields and methods named C<status>, C<kind>, C<kind_name>, C<position>, C<field> and C<reason>. C<status> preserves the C status code. C<kind> is its low byte. C<kind_name> is the C error name. C<position> is the C argument position, counted from zero, or C<undef>. C<field> preserves the core input name. C<reason> explains the failure. C<expected>, C<found>, C<index>, C<expected_value> and C<found_value> are present only when the C detail sets them. Otherwise their methods return C<undef>. C<throw> throws a blessed field hash. C<from_detail> builds the subclass from a C status, detail record and kind name. Each call uses separate detail storage. There is no stored last error. Wrong argument counts, non-array inputs, points without three coordinates and invalid whole numbers throw plain text before C runs. Missing FFI::Platypus causes a plain-text error when a function is called. Pass on exceptions that you do not handle.

=head1 NUMBER TYPES AND ACCURACY

Scalar values use Perl numeric conversion through FFI::Platypus. Numeric strings can be converted to numbers. There is no separate exact decimal or arbitrary precision calculation. Use finite numbers in the stated domains. C<n> and C<shields> must match decimal digits only. Integer strings such as C<"2"> are accepted. Signs, fractions and exponent strings such as C<"2e0"> are rejected for these counts. C<shields> must fit uint32 (0 through 4,294,967,295). C<n> uses C<size_t> at the C boundary and must be positive for the solver. Use the documented count range of 1 through 4,294,967,295 for C<n>. The base functions calculate in C<double>. The C<_f32> functions round inputs to C<float>, calculate in C<float> and return Perl numbers. Input arrays are copied for conversion. The solver changes the caller's C<work> and C<q> arrays in place. Lengths and areas are positive unless a function permits zero. Signed coordinates and offsets are allowed where stated. A ring's inner radius is below its outer radius. The L<validation report|https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/validation-report.json> covers 26 functions of the Rust core, not all functions. It compares each function with 1,063 reference rows for each precision: 765 values and 298 error cases. The reference values are closed forms that the Python library mpmath calculates with 70 digits. A result passes when C<< |y - o| <= 16 * eps * scale >>, where C<< y >> is the result, C<< o >> is the reference value and C<< eps >> is the size of one step of the number type. The C<< scale >> term accounts for cancellation, so the bound is not a relative error for all inputs. The Perl module adds no arithmetic: the results have the same bits as the C library and the Rust core.

=head1 SEE ALSO

L<Math::RiceMath::Viewfactor::Error>, L<Math::RiceMath::Viewfactor::FFI>, L<FFI::Platypus>, L<Math::RiceMath>, L<https://github.com/ricemath/ricemath-viewfactor/blob/HEAD/docs/perl.md>, L<https://ricemath.com/>.

=head1 SUPPORT

Report problems at L<https://github.com/ricemath/ricemath-viewfactor/issues>. Read the module page at L<https://metacpan.org/pod/Math::RiceMath::Viewfactor>.

=head1 AUTHOR

Kevin J. Rice E<lt>info@ricemath.comE<gt>.

=head1 COPYRIGHT AND LICENSE

Copyright (c) 2026 Kevin J. Rice. Licensed under MIT OR Apache-2.0, at your choice. L<https://justanyone.com> is the home page of Kevin J. Rice.

=cut
