package Math::RiceMath::Viewfactor::FFI;

## no critic (Modules::ProhibitMultiplePackages) -- ABI record classes belong with the internal loader.
use strict;
use warnings;
use File::Basename qw(basename dirname);
use File::Spec;
use Math::RiceMath::Viewfactor::Error;

sub library_names {
    my ($os) = @_;
    $os //= $^O;
    return ( 'ricemath_viewfactor_capi.dll', 'libricemath_viewfactor_capi.dll' )
        if $os eq 'MSWin32';
    return ('libricemath_viewfactor_capi.dylib') if $os eq 'darwin';
    return ('libricemath_viewfactor_capi.so');
}

sub first_file {
    my ( $names, @dirs ) = @_;
    for my $dir ( grep { defined && length } @dirs ) {
        for my $name ( @{$names} ) {
            my $path = File::Spec->catfile( $dir, $name );
            return $path if -f $path;
        }
    }
    return;
}

sub alien_path {
    my ($names) = @_;
    return eval {
        require Alien::RiceMath;
        my @paths
            = Alien::RiceMath->can('library_for')
            ? ( Alien::RiceMath->library_for('ricemath_viewfactor_capi') )
            : Alien::RiceMath->dynamic_libs();
        my %accepted = map { $_ => 1 } @{$names};
        my ($path) = grep { defined && $accepted{ basename($_) } && -f $_ } @paths;
        $path;
    };
}

sub checklib_path {
    return eval {
        require FFI::CheckLib;
        FFI::CheckLib::find_lib( lib => 'ricemath_viewfactor_capi' );
    };
}

sub search_dirs {
    my ($os) = @_;
    $os //= $^O;
    my $sep  = $os eq 'MSWin32' ? q{;} : q{:};
    my @dirs = map { split /\Q$sep\E/msx, $_ // q{} } $ENV{LD_LIBRARY_PATH},
        $ENV{DYLD_LIBRARY_PATH};
    push @dirs, split /\Q$sep\E/msx, $ENV{PATH} // q{} if $os eq 'MSWin32';
    return ( @dirs, '/usr/local/lib', '/usr/lib', '/opt/homebrew/lib' );
}

sub library {
    my $names = [ library_names() ];
    my $env   = $ENV{RICEMATH_VIEWFACTOR_LIB};
    if ( defined $env && length $env ) {
        return $env if -f $env;
        return Math::RiceMath::Viewfactor::Error::LibraryNotFound->throw(
            { message => "C library not found: RICEMATH_VIEWFACTOR_LIB=$env does not exist" } );
    }
    my $found = alien_path($names);
    my $share = File::Spec->catdir(qw(auto share dist Math-RiceMath-Viewfactor));
    $found //= first_file( $names, map { File::Spec->catdir( $_, $share ) } @INC );
    $found //= checklib_path();
    $found //= first_file( $names, search_dirs() );
    my $root = dirname( dirname( dirname( dirname( dirname( dirname(__FILE__) ) ) ) ) );
    $found //= first_file( $names,
        File::Spec->rel2abs( File::Spec->catdir( $root, 'target', 'release' ) ) );
    return $found if defined $found;
    my $url     = 'https://github.com/ricemath/ricemath-viewfactor/releases';
    my $message = "C library not found: set RICEMATH_VIEWFACTOR_LIB to the path of $names->[0]; "
        . "prebuilt archives: $url";
    return Math::RiceMath::Viewfactor::Error::LibraryNotFound->throw( { message => $message } );
}

sub available {
    return eval { require FFI::Platypus; 1 } ? 1 : 0;
}

my $records_done;

sub records {
    return 1 if $records_done;
    require FFI::Platypus::Record;
    {

        package Math::RiceMath::Viewfactor::FFI::Detail;
        FFI::Platypus::Record::record_layout_1(
            'sint32'      => 'code',
            'uint32'      => 'set',
            'uint64'      => 'expected',
            'uint64'      => 'found',
            'uint64'      => 'index',
            'double'      => 'expected_value',
            'double'      => 'found_value',
            'string(32)'  => 'field',
            'string(128)' => 'reason',
        );
    }
    {

        package Math::RiceMath::Viewfactor::FFI::Rect;
        FFI::Platypus::Record::record_layout_1( map { ( 'double', $_ ) } qw(x0 x1 y0 y1) );
    }
    {

        package Math::RiceMath::Viewfactor::FFI::RectF32;
        FFI::Platypus::Record::record_layout_1( map { ( 'float', $_ ) } qw(x0 x1 y0 y1) );
    }
    $records_done = 1;
    return 1;
}

sub create {
    require FFI::Platypus;
    records();
    my $ffi = FFI::Platypus->new( api => 2 );
    $ffi->lib( library() );
    $ffi->type( 'record(Math::RiceMath::Viewfactor::FFI::Detail)*'  => 'detail' );
    $ffi->type( 'record(Math::RiceMath::Viewfactor::FFI::Rect)*'    => 'rect' );
    $ffi->type( 'record(Math::RiceMath::Viewfactor::FFI::RectF32)*' => 'rect_f32' );
    return $ffi;
}

1;

__END__

=head1 NAME

Math::RiceMath::Viewfactor::FFI - internal C library loader and ABI records

=head1 DESCRIPTION

Uses C<RICEMATH_VIEWFACTOR_LIB> when set. Otherwise it searches Alien::RiceMath,
shared distribution files, FFI::CheckLib, system paths and the repository release library.
The detail and rectangle records preserve the C header field order and types.
Each call owns its records. This module is internal.

=cut
