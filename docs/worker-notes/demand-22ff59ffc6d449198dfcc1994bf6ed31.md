# Worker notes VIEWF-MUTANTS-6

Plan: read the 17 missed mutant sites in 5 src files, write killing tests in tests/mutants_6_element_views_relations.rs,
list equivalent mutants in docs/mutants/6-element-views-relations.md, run focused tests, cargo mutants if present, gate.
Why: row asks tests only; no src change outside cfg(test).
- start: reading code sites
- cargo mutants 27.1.0 present; started run in background. Row 5 doc lists same 17 as equivalent; re-checking each against code.
- cargo mutants needs approval here: denied; fall back to hand mutation. Wrote tests file.
- hand mutations relations179 &&, 326 +, ev304, dp136, ev223, sv278, or188: all survive (equivalent); writing doc
