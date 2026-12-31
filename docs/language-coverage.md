# Language coverage

Each language package gives you the same functions as the C header. If a language does not have a
function, this page says why. A function that is only not written yet is not listed here: it is
in `tools/language_gaps/LANGUAGE.txt`, and a later change writes it. Today no language has a function that
it cannot have, so the table is empty.

| language | function | reason |
| --- | --- | --- |

`tools/language_gaps/LANGUAGE.txt`: change only the file of your language, with
`python3 -I tools/check_language_functions.py --write`. After a merge conflict in
`tools/language_gaps.txt` or in this folder: take the version of the base (when the base does not
have the file, `git rm` it), then run the same command. Never join both sides: this brings back
lines of finished functions.

