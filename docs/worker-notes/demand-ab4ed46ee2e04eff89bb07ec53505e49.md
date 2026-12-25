Start: read AGENTS.md, run check tool, see remaining Ada forms.
Plan: add Dual-based Uncertain forms per module (strips first), build with gprbuild, then tests. 18 missing from tools/ada/check_uncertain_forms.py
strips_2d done (3 forms), committed. next rectangle_pairs, offset_rects, element_views, sphere_views, cylinders, relations
rectangle_pairs done
sphere_views done (4)
element_views done. left: parallel_rectangles_offset, 4 coaxial cylinders, shielded_plates, then tests/feature/docs
offset_rectangles done, Max_Inputs=9
check tool regex fixed (; in params). only 4 coaxial cylinders left; need plain Ada fns too
coaxial cylinders done; all forms written. next: ada tests vs uncertain_reference.tsv, docs, gate
ada tests 38/38 pass. next: rust test+feature scenario, changelog, bits test, gate
rust test + feature + changelog committed; running gate
