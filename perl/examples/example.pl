package main;

use strict;
use warnings;

use Carp                       qw(croak);
use Math::RiceMath::Viewfactor qw(
    parallel_rectangles reciprocity coaxial_disks_f32
    cylinder_end_to_side element_to_sphere
);

my $opposite = parallel_rectangles( 1, 1, 1 );
printf "opposed squares: %.6f\n",      $opposite;
printf "reverse direction: %.6f\n",    reciprocity( $opposite, 1, 1 );
printf "disks f32: %.6f\n",            coaxial_disks_f32( 1, 1, 1 );
printf "cylinder end to side: %.6f\n", cylinder_end_to_side( 1, 2 );
printf "element to sphere: %.6f\n",    element_to_sphere( 1, 2 );

my $ok = eval { element_to_sphere( 1, 1 ); 1 };
if ( !$ok ) {
    my $error = $@;
    croak $error if !ref $error || !$error->isa('Math::RiceMath::Viewfactor::Error::InvalidInput');
    printf "caught %s: %s: %s\n", $error->kind_name, $error->field, $error->reason;
}

1;
