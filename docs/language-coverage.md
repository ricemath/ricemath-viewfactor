# Language coverage

Each language package gives you the same functions as the C header. If a language does not have a
function, this page says why. A function that is only not written yet is not listed here: it is
<<<<<<< HEAD
in `tools/language_gaps/LANGUAGE.txt`, and a later change writes it. C number forms are implemented
separately in each language. The table also records functions provided under another name in a
language.
=======
in `tools/language_gaps/LANGUAGE.txt`, and a later change writes it. The table also records
interface limits and functions provided under another name in a language.
>>>>>>> 63fb755474c251c76f41f550d2d67e27b52df29a

| language | function | reason |
| --- | --- | --- |
| wasm | *_ratio | the forms of this language come with its own task |
| wasm | *_i64 | the forms of this language come with its own task |
| go | *_ratio | the forms of this language come with its own task |
| go | *_i64 | the forms of this language come with its own task |
| ada | *_ratio | the forms of this language come with its own task |
| ada | *_i64 | the forms of this language come with its own task |
| r | *_ratio | the forms of this language come with its own task |
| r | *_i64 | the forms of this language come with its own task |
| java | *_ratio | the forms of this language come with its own task |
| java | *_i64 | the forms of this language come with its own task |
| csharp | *_ratio | the forms of this language come with its own task |
| csharp | *_i64 | the forms of this language come with its own task |
| fortran | *_ratio | the forms of this language come with its own task |
| fortran | *_i64 | the forms of this language come with its own task |
| cobol | *_ratio | the forms of this language come with its own task |
| cobol | *_i64 | the forms of this language come with its own task |
| perl | *_ratio | the forms of this language come with its own task |
| perl | *_i64 | the forms of this language come with its own task |
| matlab | *_ratio | the forms of this language come with its own task |
| matlab | *_i64 | the forms of this language come with its own task |
| excel | *_ratio | the forms of this language come with its own task |
| excel | *_i64 | the forms of this language come with its own task |
| excel-xll | *_ratio | the forms of this language come with its own task |
| excel-xll | *_i64 | the forms of this language come with its own task |
| cobol | annulus_to_coaxial_annulus_u | the name is ANNULUS-TO-COAXIAL-ANNULUS-U |
| cobol | annulus_to_coaxial_disk_u | the name is ANNULUS-TO-COAXIAL-DISK-U |
| cobol | coaxial_cylinders_inner_to_outer_u | the name is COAXIAL-CYLINDERS-INNER-TO-OUTER-U |
| cobol | coaxial_cylinders_outer_to_end_u | the name is COAXIAL-CYLINDERS-OUTER-TO-END-U |
| cobol | coaxial_cylinders_outer_to_inner_u | the name is COAXIAL-CYLINDERS-OUTER-TO-INNER-U |
| cobol | coaxial_cylinders_outer_to_self_u | the name is COAXIAL-CYLINDERS-OUTER-TO-SELF-U |
| cobol | cone_lateral_to_base_u | the name is CONE-LATERAL-TO-BASE-U |
| cobol | cone_lateral_to_lateral_u | the name is CONE-LATERAL-TO-LATERAL-U |
| cobol | element_to_parallel_annulus_offset_u | the name is ELEMENT-TO-PARALLEL-ANNULUS-OFFSET-U |
| cobol | element_to_parallel_disk_offset_u | the name is ELEMENT-TO-PARALLEL-DISK-OFFSET-U |
| cobol | element_to_parallel_rectangle_offset_u | the name is ELEMENT-TO-PARALLEL-RECTANGLE-OFFSET-U |
| cobol | element_to_perpendicular_rectangle_offset_u | the name is ELEMENT-TO-PERPENDICULAR-RECTANGLE-OFFSET-U |
| cobol | frustum_end_to_lateral_u | the name is FRUSTUM-END-TO-LATERAL-U |
| cobol | frustum_lateral_to_end_u | the name is FRUSTUM-LATERAL-TO-END-U |
| cobol | frustum_lateral_to_lateral_u | the name is FRUSTUM-LATERAL-TO-LATERAL-U |
| cobol | parallel_cylinders_unequal_u | the name is PARALLEL-CYLINDERS-UNEQUAL-U |
| cobol | reradiating_exchange_u | the name is RERADIATING-EXCHANGE-U |
| cobol | shielded_plates_exchange_u | the name is SHIELDED-PLATES-EXCHANGE-U |
| cobol | sphere_to_coaxial_annulus_u | the name is SPHERE-TO-COAXIAL-ANNULUS-U |
| cobol | sphere_to_parallel_rectangle_offset_u | the name is SPHERE-TO-PARALLEL-RECTANGLE-OFFSET-U |
| cobol | two_surface_exchange_u | the name is TWO-SURFACE-EXCHANGE-U |
| excel-xll | polygon_view_factor | The worksheet interface has no argument form for variable-length vertex lists with integration controls; see docs/excel-xll.md. |
| r | polygon_view_factor | The R binding offers scalar geometry arguments and fixed-size point vectors, without a variable-length vertex-list interface; see r/README.md. |

`tools/language_gaps/LANGUAGE.txt`: change only the file of your language, with
`python3 -I tools/check_language_functions.py --write`. After a merge conflict in
`tools/language_gaps.txt` or in this folder: take the version of the base (when the base does not
have the file, `git rm` it), then run the same command. Never join both sides: this brings back
lines of finished functions.
