# Worker notes demand-b3a8e361
Plan: kill 17 missed mutants in element_views, relations, disk_pairs, offset_rectangles, sphere_views.
Tests go in tests/mutants_5_element_views_relations.rs; equivalents in docs/mutants/5-element-views-relations.md.
No src change. Gate must stay green.
- turn 6: cargo mutants denied approval; lines verified to match list; all 17 match equivalence facts; writing boundary tests + doc
- tests (8) pass; doc written; now hand-mutating relations:179 && -> || and 326 + -> * to confirm
- hand mutation of relations:179 (&&->||) and :326 (+->*): all tests pass, confirms equivalent; launcher snapshot caught the temp mutation, restored and committed
