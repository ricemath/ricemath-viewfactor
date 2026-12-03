package Math::RiceMath::Viewfactor::Error;

use strict;
use warnings;
use Carp qw(croak);
use overload q{""} => sub { return $_[0]->{message}; }, fallback => 1;

my @classes = qw(UnknownError InvalidInput NoValue NullPointer Panic UnknownError);
for my $name ( @classes, 'LibraryNotFound' ) {
    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Install error subclasses by name.
    no strict 'refs';
    @{ __PACKAGE__ . "::${name}::ISA" } = (__PACKAGE__);
}
for my $field (
    qw(status kind kind_name field reason position expected found index expected_value found_value))
{
    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Generate the fixed field accessors.
    no strict 'refs';
    *{$field} = sub { return $_[0]->{$field}; };
}

sub throw {
    my ( $class, $fields ) = @_;
    return croak( bless $fields, $class );
}

sub from_detail {
    my ( $class, $status, $detail, $kind_name ) = @_;
    my $kind   = $status & 255;
    my %fields = (
        status    => $status,
        kind      => $kind,
        kind_name => $kind_name,
        field     => $detail->field,
        reason    => $detail->reason,
        position  => $status >= 256 ? int( $status / 256 ) - 1 : undef,
    );
    $fields{$_} = unpack 'Z*', $fields{$_} for qw(field reason);
    my $bit = 1;
    for my $field (qw(expected found index expected_value found_value)) {
        $fields{$field} = $detail->$field() if $detail->set & $bit;
        $bit *= 2;
    }
    $fields{message} = "$kind_name: $fields{field}: $fields{reason} (status $status)";
    my $subclass = $classes[$kind] // 'UnknownError';
    return bless \%fields, "${class}::$subclass";
}
1;

__END__

=head1 NAME

Math::RiceMath::Viewfactor::Error - typed C errors with caller-owned details

=head1 DESCRIPTION

Errors stringify to their message. Accessors: C<status>, C<kind>, C<kind_name>,
C<field>, C<reason>, C<position> (zero-based, undef when absent), C<expected>,
C<found>, C<index>, C<expected_value>, C<found_value>. Numeric fields are undef
unless the C detail C<set> bit marks them. C<throw> throws a blessed field hash.
Subclasses: C<InvalidInput>, C<NoValue>, C<NullPointer>, C<Panic>,
C<UnknownError>, and C<LibraryNotFound>, beneath this package name.

=cut
