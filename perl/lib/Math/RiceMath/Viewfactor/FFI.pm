package Math::RiceMath::Viewfactor::FFI;

use strict;
use warnings;
use File::Basename qw(dirname);
use File::Spec;
use Math::RiceMath::Viewfactor::Error;

sub library {
    my $root = dirname( dirname( dirname( dirname( dirname( dirname(__FILE__) ) ) ) ) );
    my $file
        = $^O eq 'darwin'
        ? 'libricemath_viewfactor_capi.dylib'
        : 'libricemath_viewfactor_capi.so';
    my $default = File::Spec->rel2abs( File::Spec->catfile( $root, 'target', 'release', $file ) );
    my $path    = $ENV{RICEMATH_VIEWFACTOR_LIB} // $default;
    return $path if -f $path;
    return Math::RiceMath::Viewfactor::Error::LibraryNotFound->throw(
        {   message =>
                "C library not found: RICEMATH_VIEWFACTOR_LIB=$path; repository default=$default"
        }
    );
}

sub available {
    return eval { require FFI::Platypus; 1 } ? 1 : 0;
}

my $records_done;

sub records {
    return 1 if $records_done;
    require FFI::Platypus::Record;
    ## no critic (Modules::ProhibitMultiplePackages) -- ABI record classes belong with the internal loader.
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

Uses C<RICEMATH_VIEWFACTOR_LIB> when set, otherwise the repository release library.
The detail and rectangle records preserve the C header field order and types.
Each call owns its records. This module is internal.

=cut
