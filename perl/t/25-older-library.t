package main;

use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use File::Spec;
use File::Temp qw(tempdir);
use FindBin    qw($Bin);
use IPC::Cmd   qw(can_run);
use lib "$Bin/lib";
use Math::RiceMath::Viewfactor::FFI;

plan( skip_all => 'FFI::Platypus is not installed' )
    if !Math::RiceMath::Viewfactor::FFI::available();
plan( skip_all => 'no C compiler (cc) is installed' ) if !can_run('cc');

# A stub C library: the error kind names and one function of the module. No cone functions.
my $dir      = tempdir( CLEANUP => 1 );
my $source   = File::Spec->catfile( $dir, 'older.c' );
my $so       = File::Spec->catfile( $dir, 'libricemath_viewfactor_capi.so' );
my $c_source = <<'C_SOURCE';
#include <stddef.h>
#include <stdint.h>
const char *rm_viewfactor_error_kind_name(int32_t kind) { (void)kind; return "unknown"; }
int32_t rm_viewfactor_cylinder_end_to_end(double r, double h, double *out, void *detail) {
    (void)r; (void)h; (void)detail;
    *out = 0.5;
    return 0;
}
C_SOURCE
open my $fh, '>', $source or croak "$source: $!";
print {$fh} $c_source                                       or croak "$source: $!";
close $fh                                                   or croak "$source: $!";
system( 'cc', '-shared', '-fPIC', '-o', $so, $source ) == 0 or croak "cc failed: $?";

# Given a library without the cone functions, when the module loads in a new process, then the load is good.
# When cone_lateral_to_base is called there, then it throws LibraryNotFound naming the function.
my $lib_dir = File::Spec->catdir( $Bin, '..', 'lib' );
my $code    = <<'PERL';
require Math::RiceMath::Viewfactor;
print "LOADED\n";
print "OTHER=", Math::RiceMath::Viewfactor::cylinder_end_to_end( 1, 2 ), "\n";
eval { Math::RiceMath::Viewfactor::cone_lateral_to_base(0.5); 1 };
print "CLASS=", ref($@), "\n";
print "MESSAGE=$@\n";
PERL
my @cmd    = ( $^X, "-I$lib_dir", '-e', $code );
my $output = do {
    local $ENV{RICEMATH_VIEWFACTOR_LIB} = $so;
    open my $pipe, '-|', @cmd or croak "perl: $!";
    local $/ = undef;
    my $text = <$pipe>;
    close $pipe;
    is( $?, 0, 'the child process exits well' );
    $text // q{};
};

like( $output, qr/^LOADED$/msx,     'the module loads with the older library' );
like( $output, qr/^OTHER=0\.5$/msx, 'another function of the module works' );
like(
    $output,
    qr/^CLASS=Math::RiceMath::Viewfactor::Error::LibraryNotFound$/msx,
    'a missing function throws the missing-library error class'
);
like( $output, qr/cone_lateral_to_base/msx,      'the error names the function' );
like( $output, qr/too\s+old/msx,                 'the error says that the C library is too old' );
like( $output, qr/newer\s+one\s+is\s+needed/msx, 'the error says that a newer library is needed' );

done_testing;

1;
