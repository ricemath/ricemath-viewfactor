package Math::RiceMath::Viewfactor::Uncertain;

use strict;
use warnings;
use Carp         qw(carp croak);
use Scalar::Util qw(blessed looks_like_number);
use Math::RiceMath::Viewfactor::Error;

my @rect_keys = qw(x0 x1 y0 y1);
my %cache;

# True when a call needs the uncertain path: a record or an object in a scalar or in a rectangle.
sub wanted {
    my ( $args, $values, $rectangle ) = @_;
    for my $i ( 0 .. $#{$args} ) {
        my ( $arg, $v ) = ( $args->[$i], $values->[$i] );
        if ( $rectangle && $arg =~ /\Ar[12]\z/msx ) {
            next     if ref $v ne 'HASH';
            return 1 if grep { ref $v->{$_} } @rect_keys;
        }
        elsif ( $arg !~ /\A(?:shields|n|known|f|area|emissivity|eb|work|q|p[012])\z/msx ) {
            return 1 if ref $v;
        }
    }
    return 0;
}

sub add_input {
    my ( $in, $label, $v ) = @_;
    my ( $value, $std );
    if ( blessed $v && ref($v) =~ /Uncertain/msx ) {
        croak
            "$label: an Uncertain object is not supported, because its correlations would be lost; "
            . 'pass { value => ..., std_dev => ... } records';
    }
    if ( ref $v eq 'HASH' ) {
        my @bad = grep { $_ ne 'value' && $_ ne 'std_dev' } sort keys %{$v};
        croak "$label: a record has the keys value and std_dev only, not $bad[0]" if @bad;
        croak "$label: a record needs the key value"   if !exists $v->{value};
        croak "$label: a record needs the key std_dev" if !exists $v->{std_dev};
        ( $value, $std ) = ( $v->{value}, $v->{std_dev} );
        croak "std_dev of $label must be a number that is finite and not negative"
            if !defined $std
            || !looks_like_number($std)
            || $std != $std
            || $std == 9**9**9
            || $std < 0;
    }
    elsif ( ref $v ) {
        croak "$label must be a number or a { value => ..., std_dev => ... } record";
    }
    else { ( $value, $std ) = ( $v, 0 ); }
    croak "$label must be a number" if !defined $value || ref $value || !looks_like_number($value);
    push @{ $in->{labels} }, $label;
    push @{ $in->{x} },      $value + 0;
    push @{ $in->{u} },      $std + 0;
    return;
}

sub function_for {
    my ( $ffi, $name, $suffix, $shielded ) = @_;
    my $type = $suffix ? 'float' : 'double';
    return $cache{ $name . $suffix } //= $ffi->function(
        "rm_viewfactor_${name}_propagate$suffix" => [
            "$type\[]", "$type\[]", 'opaque', ( $shielded ? ('uint32') : () ),
            "$type*",   "$type*",   'sint32*', "$type\[]", 'detail'
        ] => 'sint32'
    );
}

# The call with uncertain inputs: one propagate call of the C library.
sub call {
    my ( $ffi, $kind_name, $call_info, $args, $values ) = @_;
    my ( $name, $suffix )                               = @{$call_info};
    my ( $in, $shields )                                = collect_inputs( $name, $args, $values );
    my %in      = %{$in};
    my @shields = @{$shields};
    return finish_call( $ffi, $kind_name, [ $name, $suffix ], \%in, \@shields );
}

# Walk the arguments of the plain call and gather the inputs of the propagate call.
sub collect_inputs {
    my ( $name, $args, $values ) = @_;
    my $rectangle = $name =~ /rectangles_offset/msx;
    my %in        = ( labels => [], x => [], u => [] );
    my @shields;
    for my $i ( 0 .. $#{$args} ) {
        my ( $arg, $v ) = ( $args->[$i], $values->[$i] );
        if ( $arg eq 'shields' ) {
            croak 'shields must be a non-negative integer'
                if ref $v || !defined $v || $v !~ /\A[0-9]+\z/msx;
            croak 'shields must fit uint32' if $v > 4_294_967_295;
            @shields = ($v);
        }
        elsif ( $rectangle && $arg =~ /\Ar[12]\z/msx ) {
            croak "$arg must be a hash reference with x0 x1 y0 y1" if ref $v ne 'HASH';
            add_input( \%in, "${arg}_$_", $v->{$_} ) for @rect_keys;
        }
        elsif ( $arg =~ /\A(?:n|known|f|area|emissivity|eb|work|q|p[012])\z/msx ) {
            croak "$name has no uncertain form";
        }
        else { add_input( \%in, $arg, $v ); }
    }
    return ( \%in, \@shields );
}

# The one propagate call and the reading of its result.
sub finish_call {
    my ( $ffi, $kind_name, $call_info, $in, $shields ) = @_;
    my ( $name, $suffix ) = @{$call_info};
    my %in      = %{$in};
    my @shields = @{$shields};
    my $count   = @{ $in{x} };
    my $call    = eval { function_for( $ffi, $name, $suffix, scalar @shields ) }
        or Math::RiceMath::Viewfactor::Error::LibraryNotFound->throw(
        {   message => "$name with uncertain inputs is not in the installed C library: the "
                . 'installed C library is too old, and a newer one is needed'
        }
        );
    my ( $value, $std, $note, $detail )
        = ( 0, 0, 0, Math::RiceMath::Viewfactor::FFI::Detail->new() );
    my @gradient = (0) x $count;
    my $status   = $call->call( $in{x}, $in{u}, undef, @shields, \$value, \$std, \$note, \@gradient,
        $detail );
    croak(
        Math::RiceMath::Viewfactor::Error->from_detail(
            $status, $detail, $kind_name->call($status)
        )
    ) if $status;
    my $kind     = $note % 256;
    my $position = int( $note / 256 );
    my $label    = $position >= 1 && $position <= $count ? $in{labels}[ $position - 1 ] : undef;

    if ( $kind == 2 ) {
        croak "no_value: $name: the result is unavailable"
            . ( defined $label ? " at input $label" : q{} );
    }
    carp "$name: near_limit" . ( defined $label ? " at input $label" : q{} ) if $kind == 1;
    return {
        value       => $value,
        std_dev     => $std,
        gradient    => \@gradient,
        unavailable => {},
    };
}

1;

__END__

=head1 NAME

Math::RiceMath::Viewfactor::Uncertain - internal path for C<< { value => ..., std_dev => ... } >> inputs

=head1 DESCRIPTION

A public function calls this module only when an argument is not a number. A record gives one
measured input. A plain number is exact. The inputs count as independent. The module calls the
C<_propagate> function of the C library: the formulas are not written again in Perl. The result is
a hash reference with C<value>, C<std_dev>, C<gradient> (one entry per input, in the order of the
plain call; a rectangle gives C<x0 x1 y0 y1>) and C<unavailable> (output name to reason). A point
near a limit makes C<carp> warn with C<near_limit> and the input name. This module is internal.

=cut
