# Language coverage

Each language package gives you the same functions as the C header. If a language does not have a
function, this page says why. A function that is only not written yet is not listed here: it is
in `tools/language_gaps/LANGUAGE.txt`, and a later change writes it. The table records interface
limits of the language packages.

| language | function | reason |
| --- | --- | --- |
| excel-xll | polygon_view_factor | The worksheet interface has no argument form for variable-length vertex lists with integration controls; see docs/excel-xll.md. |
| r | polygon_view_factor | The R binding offers scalar geometry arguments and fixed-size point vectors, without a variable-length vertex-list interface; see r/README.md. |

`tools/language_gaps/LANGUAGE.txt`: change only the file of your language, with
`python3 -I tools/check_language_functions.py --write`. After a merge conflict in
`tools/language_gaps.txt` or in this folder: take the version of the base (when the base does not
have the file, `git rm` it), then run the same command. Never join both sides: this brings back
lines of finished functions.
