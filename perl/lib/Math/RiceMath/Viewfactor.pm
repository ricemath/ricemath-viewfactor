package Math::RiceMath::Viewfactor;

use strict;
use warnings;

use Exporter 'import';

our $VERSION   = '0.1.0';
our @EXPORT_OK = ();

1;

__END__

=head1 NAME

Math::RiceMath::Viewfactor - radiation view factors over the ricemath-viewfactor C library

=head1 SYNOPSIS

    use Math::RiceMath::Viewfactor ();
    print "version $Math::RiceMath::Viewfactor::VERSION\n";

=head1 DESCRIPTION

This module binds the C library built by the C<capi/> crate with L<FFI::Platypus>.
Later releases add the view factor functions to C<@EXPORT_OK>.

=head1 LICENSE

MIT OR Apache-2.0

=cut
