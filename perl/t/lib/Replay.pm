package Replay;

use strict;
use warnings;
use Carp           qw(croak);
use Cwd            ();
use File::Basename qw(dirname);
use File::Spec;
use Scalar::Util qw(blessed);

# Native function numbers, public sub names, and zero-based integer positions.
my @table = (
    [ 'reciprocity',                               [] ],
    [ 'parallel_rectangles',                       [] ],
    [ 'perpendicular_rectangles',                  [] ],
    [ 'coaxial_disks',                             [] ],
    [ 'disk_to_coaxial_annulus',                   [] ],
    [ 'cylinder_end_to_end',                       [] ],
    [ 'cylinder_end_to_side',                      [] ],
    [ 'cylinder_side_to_end',                      [] ],
    [ 'cylinder_side_to_self',                     [] ],
    [ 'sphere_to_coaxial_disk',                    [] ],
    [ 'sphere_to_rectangle_corner',                [] ],
    [ 'concentric_spheres',                        [] ],
    [ 'crossed_strings',                           [] ],
    [ 'parallel_strips',                           [] ],
    [ 'strips_common_edge',                        [] ],
    [ 'parallel_strips_offset',                    [] ],
    [ 'parallel_cylinders',                        [] ],
    [ 'concentric_cylinders',                      [] ],
    [ 'plane_to_tube_row',                         [] ],
    [ 'strip_to_cylinder',                         [] ],
    [ 'element_to_parallel_rectangle',             [] ],
    [ 'element_to_perpendicular_rectangle',        [] ],
    [ 'element_to_coaxial_disk',                   [] ],
    [ 'element_to_sphere',                         [] ],
    [ 'parallel_rectangles_offset',                [] ],
    [ 'summation_remainder',                       [] ],
    [ 'coaxial_cylinders_outer_to_inner',          [] ],
    [ 'coaxial_cylinders_inner_to_outer',          [] ],
    [ 'coaxial_cylinders_outer_to_self',           [] ],
    [ 'coaxial_cylinders_outer_to_end',            [] ],
    [ 'annulus_to_coaxial_disk',                   [] ],
    [ 'annulus_to_coaxial_annulus',                [] ],
    [ 'element_to_parallel_rectangle_offset',      [] ],
    [ 'element_to_perpendicular_rectangle_offset', [] ],
    [ 'element_to_parallel_disk_offset',           [] ],
    [ 'element_to_parallel_annulus_offset',        [] ],
    [ 'perpendicular_rectangles_offset',           [] ],
    [ 'two_surface_exchange',                      [] ],
    [ 'reradiating_exchange',                      [] ],
    [ 'shielded_plates_exchange',                  [3] ],
    [ 'gray_enclosure_heat_flows',                 [0] ],
    [ 'sphere_to_parallel_rectangle_offset',       [] ],
    [ 'sphere_to_coaxial_annulus',                 [] ],
    [ 'sphere_to_triangle',                        [] ],
    [ 'parallel_cylinders_unequal',                [] ],
    [ 'cone_lateral_to_base',                      [] ],
    [ 'cone_lateral_to_lateral',                   [] ],
    [ 'frustum_end_to_lateral',                    [] ],
    [ 'frustum_lateral_to_end',                    [] ],
    [ 'frustum_lateral_to_lateral',                [] ],
);

# Why a test that needs the C library must skip, or nothing when it can run.
sub library_skip_reason {
    require Math::RiceMath::Viewfactor::FFI;
    return 'FFI::Platypus is not installed'
        if !Math::RiceMath::Viewfactor::FFI::available();
    return if eval { Math::RiceMath::Viewfactor::FFI::library(); 1 };
    return 'C library not found: set RICEMATH_VIEWFACTOR_LIB; get the library from '
        . 'https://github.com/ricemath/ricemath-viewfactor/releases';
}

# Why a test of one function must skip: the C library lacks it and is not the repository build.
# In the repository build (target/release) a missing function stays a failure.
sub missing_function_reason {
    my ($name) = @_;
    require Math::RiceMath::Viewfactor;
    return if Math::RiceMath::Viewfactor::function_available($name);
    my $lib  = Cwd::abs_path( Math::RiceMath::Viewfactor::FFI::library() );
    my $repo = Cwd::abs_path(
        File::Spec->catdir( dirname(__FILE__), ( File::Spec->updir ) x 3, 'target', 'release' ) );
    return if defined $lib && defined $repo && index( $lib, "$repo/" ) == 0;
    return "$name is not in the installed C library: it is too old, and a newer one is needed";
}

sub names {
    return map { $_->[0] } @table;
}

sub read_table {
    my ($path) = @_;
    open my $fh, '<:raw', $path or croak "native results $path: $!";
    my @lines = <$fh>;
    close $fh or croak "native results $path: $!";
    my ( @rows, $end );
    my $line_number = 0;
    for my $line (@lines) {
        $line_number++;
        chomp $line;
        next if $line eq q{};
        if ( $line =~ /\AEND\s([0-9]+)\z/msx ) {
            croak 'duplicate END' if defined $end;
            $end = 0 + $1;
            next;
        }
        my @fields = split /\t/msx, $line, -1;
        croak "bad native result line $line_number"
            if defined $end || @fields != 8 || $fields[0] ne 'R';
        croak "bad native precision at $line_number" if $fields[1] !~ /\Af(?:32|64)\z/msx;
        croak "bad native function at $line_number"  if $fields[2] !~ /\A[0-9]+\z/msx;
        croak "bad native status at $line_number"    if $fields[6] !~ /\A[0-9]+\z/msx;
        push @rows, \@fields;
    }
    croak 'native results have no END' if !defined $end;
    return ( \@rows, $end );
}

sub decode {
    my ($text) = @_;
    return () if $text eq '-';
    my @values;
    for my $hex ( split /,/msx, $text, -1 ) {
        croak 'bad native float bits' if $hex !~ /\A[0-9a-f]{16}\z/msx;
        my $word = unpack 'Q>', pack 'H*', $hex;
        push @values, unpack 'd<', pack 'Q<', $word;
    }
    return @values;
}

sub bits {
    my ( $precision, @values ) = @_;

    # f32 results in the native file are promoted to f64. Compare those bits too,
    # so signed zero and NaN representations are never compared numerically.
    return join q{,}, map { bit_pattern( $precision, $_ ) } @values;
}

sub bit_pattern {
    my ( $precision, $value ) = @_;
    my $wide = sprintf '%016x', unpack 'Q<', pack 'd<', $value;
    return $precision eq 'f32'
        ? $wide . q{/} . sprintf '%08x', unpack 'L<', pack 'f<', $value
        : $wide;
}

sub arguments {
    my ( $entry, @values ) = @_;
    my ($name) = @{$entry};
    $values[$_] = int $values[$_] for @{ $entry->[1] };
    return [ [@values] ]                               if $name eq 'summation_remainder';
    return [ map { [ splice @values, 0, 3 ] } 1 .. 3 ] if $name eq 'sphere_to_triangle';
    if ( $name =~ /\A(?:parallel|perpendicular)_rectangles_offset\z/msx ) {
        my @rects;
        for ( 1 .. 2 ) {
            my %rect;
            @rect{qw(x0 x1 y0 y1)} = splice @values, 0, 4;
            push @rects, \%rect;
        }
        return [ @rects, @values ];
    }
    if ( $name eq 'gray_enclosure_heat_flows' ) {
        my $n     = shift @values;
        my @lists = map { [ splice @values, 0, $_ ] } ( $n * $n, $n, $n, $n );
        return [ $n, @lists, [ (0) x ( $n * ( $n + 1 ) ) ], [ (0) x $n ] ];
    }
    return \@values;
}

sub outcome {
    my ($row) = @_;
    require Math::RiceMath::Viewfactor;
    my ( $precision, $number ) = @{$row}[ 1, 2 ];
    my $entry    = $table[$number];
    my $name     = $entry->[0] . ( $precision eq 'f32' ? '_f32' : q{} );
    my $function = Math::RiceMath::Viewfactor->can($name) or croak "missing public sub $name";
    my $args     = arguments( $entry, decode( $row->[4] ) );
    my $result;
    my $ok    = eval { $result = $function->( @{$args} ); 1 };
    my $error = $@;

    if ( !$ok ) {
        croak $error if !blessed($error) || !$error->isa('Math::RiceMath::Viewfactor::Error');

        # Native and C argument positions differ. The kind byte and core field
        # identify the same error independently of the calling convention.
        return ( $error->status & 255, q{}, $error->field || '-' );
    }
    my @results = $entry->[0] eq 'gray_enclosure_heat_flows' ? @{ $args->[-1] } : ($result);
    return ( 0, bits( $precision, @results ), '-' );
}

sub compare_rows {
    my ($rows) = @_;
    my ( $failures, @differences, %seen );
    $failures = 0;
    for my $row ( @{$rows} ) {
        my ( $precision, $number, $case ) = @{$row}[ 1 .. 3 ];
        my $name = $table[$number][0];
        $seen{"$precision:$name"}++;
        my @got  = outcome($row);
        my @want = ( $row->[6] & 255, bits( $precision, decode( $row->[5] ) ), $row->[7] );
        next if join( q{\t}, @got ) eq join q{\t}, @want;
        $failures++;
        push @differences, "$case $precision $name: native [@want], Perl [@got]"
            if @differences < 10;
    }
    return ( $failures, \@differences, \%seen );
}

1;

__END__

=head1 NAME

Replay - native fixture result replay through the public Perl API

=head1 DESCRIPTION

Reads the native example's R and END records, decodes floating point bits,
adapts flat arguments, and compares error kinds, result bits and core fields.
Diagnostics retain the first ten differences and the total difference count.

=cut
