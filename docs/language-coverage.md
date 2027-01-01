# Language coverage

Each language package gives you the same functions as the C header. If a language does not have a
function, this page says why. A function that is only not written yet is not listed here: it is
in `tools/language_gaps/LANGUAGE.txt`, and a later change writes it. The table also records
interface limits and functions provided under another name in a language.

| language | function | reason |
| --- | --- | --- |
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
| excel-xll | polygon_view_factor | The worksheet interface has no argument form for variable-length vertex lists with integration controls; see docs/excel-xll.md. |
| r | polygon_view_factor | The R binding offers scalar geometry arguments and fixed-size point vectors, without a variable-length vertex-list interface; see r/README.md. |

`tools/language_gaps/LANGUAGE.txt`: change only the file of your language, with
`python3 -I tools/check_language_functions.py --write`. After a merge conflict in
`tools/language_gaps.txt` or in this folder: take the version of the base (when the base does not
have the file, `git rm` it), then run the same command. Never join both sides: this brings back
lines of finished functions.
