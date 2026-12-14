package main;

use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use File::Find;
use File::Spec;
use File::Temp qw(tempfile);
use FindBin    qw($Bin);
use Pod::Checker;
use lib "$Bin/../lib";
use Math::RiceMath::Viewfactor::FFI;

sub read_text {
    my ($path) = @_;
    open my $fh, '<', $path or croak "$path: $!";
    my $text = do { local $/ = undef; <$fh> };
    close $fh or croak "$path: $!";
    return $text;
}

my $root = File::Spec->rel2abs( File::Spec->catdir( $Bin, File::Spec->updir ) );
my $lib  = File::Spec->catdir( $root, 'lib' );
my @modules;
find(
    { no_chdir => 1, wanted => sub { push @modules, $File::Find::name if /[.]pm\z/msx; return; } },
    $lib
);

# Given all modules, when POD is checked, then errors and warnings are absent.
for my $path ( sort @modules ) {
    my $checker = Pod::Checker->new( -warnings => 2, -quiet => 1 );
    $checker->parse_from_file($path);
    is( $checker->num_errors,   0, "$path POD errors" );
    is( $checker->num_warnings, 0, "$path POD warnings" );
}
my $source   = read_text( File::Spec->catfile( $lib, qw(Math RiceMath Viewfactor.pm) ) );
my ($pod)    = $source =~ /^__END__\n(.*)\z/msx;
my @required = (
    'NAME',                      'VERSION',  'SYNOPSIS',  'DESCRIPTION',
    'INSTALLATION',              'EXPORTS',  'FUNCTIONS', 'ERRORS',
    'NUMBER TYPES AND ACCURACY', 'SEE ALSO', 'SUPPORT',   'AUTHOR',
    'COPYRIGHT AND LICENSE'
);
my @headings = $pod =~ /^=head1\ ([^\n]+)/gmsx;
is( \@headings, \@required, 'all 13 CPAN sections in order' );
like( $pod, qr{https://justanyone[.]com}msx, 'copyright holder home page' );

# Given no native library, only execution may skip; export coverage still runs.
my $native = eval { Math::RiceMath::Viewfactor::FFI::library() };
my $error  = $@;
croak $error
    if !$native
    && ( !ref $error
    || !$error->isa('Math::RiceMath::Viewfactor::Error::LibraryNotFound')
    || ( defined $ENV{RICEMATH_VIEWFACTOR_LIB} && length $ENV{RICEMATH_VIEWFACTOR_LIB} ) );
{
    local @INC = ( $lib, @INC );
    if ($native) {
        require Math::RiceMath::Viewfactor;
    }
    else {
        local *Math::RiceMath::Viewfactor::FFI::available = sub { return 0; };
        require Math::RiceMath::Viewfactor;
    }
}

# Given every export, when reading its heading, then documentation is non-empty.
for my $name (@Math::RiceMath::Viewfactor::EXPORT_OK) {
    my ($section) = $pod =~ /^=head2\ \Q$name\E\n(.*?)(?=^=head[12]\ |\z)/msx;
    like( $section // q{}, qr/\S/msx, "$name has POD documentation" );
}
my ($synopsis) = $pod =~ /^=head1\ SYNOPSIS\n(.*?)(?=^=head1\ )/msx;
my $code = join q{}, ( $synopsis // q{} ) =~ /^([\t\ ]+[^\n]*\n)/gmsx;
$code =~ s/^[\t\ ]{4}//gmsx;
like( $code, qr/use\ strict;/msx,   'SYNOPSIS enables strict' );
like( $code, qr/use\ warnings;/msx, 'SYNOPSIS enables warnings' );
unlike(
    $code,
    qr/\$ (?:Math::RiceMath::Viewfactor::)? VERSION\b/msx,
    'SYNOPSIS calculates results'
);

# Given a native library, when executing the extracted code, then it prints results.
SKIP: {
    skip 'no native library: SYNOPSIS execution', 2 if !$native;
    my ( $fh, $script ) = tempfile( SUFFIX => '.pl', UNLINK => 1 );
    print {$fh} $code or croak "SYNOPSIS: $!";
    close $fh         or croak "SYNOPSIS: $!";
    open my $run, '-|', $^X, "-I$lib", $script or croak "SYNOPSIS: $!";
    my $output = do { local $/ = undef; <$run> };
    ok( close($run), 'SYNOPSIS exits successfully' );
    like( $output // q{}, qr/\S/msx, 'SYNOPSIS prints results' );
}
my $changes = File::Spec->catfile( $root, 'Changes' );
ok( -f $changes, 'Changes ships with the distribution' );
my $version = $Math::RiceMath::Viewfactor::VERSION;
$version =~ s/\Av//msx;
like( read_text($changes), qr/\bv?\Q$version\E\b/msx, 'Changes mentions current version' );

done_testing;

1;
