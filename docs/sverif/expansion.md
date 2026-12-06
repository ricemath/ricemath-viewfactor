# Expansion after release 0.1

This is a proposal, not a change to PLAN.md, a work packet, or release scope.
Inputs: PLAN.md (scope, C1–C10, later work), PROVENANCE.md, all 18 spec inventories,
src/lib.rs public declarations, and docs/sverif/dod.md (D1, D5, D7).
No implementation, fixture, generator, dependency or binding is changed.

SKIPPED: pinned upstream documentation/module inventories for mpmath 1.4.1,
numpy 2.5.5 and scipy 1.18.1; no permitted local documentation was identified and
this run prohibits network access. No download was attempted. Their BSD-3-Clause
licences below are recorded by PROVENANCE.md, not freshly checked upstream.
SKIPPED: textbook text and original papers; none was available in the supplied inputs.
Howell remains unopened: its data/source terms require an owner check before access.
No upstream view-factor inventory, paper locator, or numerical comparison is claimed.
All candidate signatures are local design sketches, not upstream APIs.

Source codes in the table:
R = this repository's cited spec/API, MIT OR Apache-2.0; new algebra/API composition,
no external code or data. B = Siegel and Howell, *Thermal Radiation Heat Transfer*,
as published; book text not read, locator missing, cite only/no text copied per
PROVENANCE.md. H = Hottel and Sarofim, *Radiative Transfer*, same disposition.
Papers must be identified, licence-checked and entered in provenance before reading;
no blanket clearance of a paper or its datasets is implied by B/H.
O/S use mpmath 1.4.1; X uses scipy 1.18.1 quadrature (or the explicitly specified
numpy 2.5.5 solve); these are validation tools only, BSD-3-Clause per provenance.
No catalogue tables or third-party datasets are proposed. Their separate terms,
if later wanted, require an owner check. No GPL/LGPL, Numerical Recipes or Boost
material was read or is a dependency of these proposals.

Every scalar sketch has `<T: Float>` and `-> Result<T, Error>` unless shown otherwise.
Lengths share a unit; outputs are dimensionless except explicitly named heat flows.
O means independent high-precision reference; S is its independent defining integral;
X is a separate float64 check; P is a property test, never an oracle calling the crate.

Size notation counts medium rows, not functions alone: core 1–2 includes a Rust
function, spec, oracle generation, generated fixtures and meaningful Rust tests.
Generator/fixture authorization is a separate prerequisite: implementation rows cannot
edit those protected files. Each selected candidate also needs C +1, wasm +1,
Go pure +1, Go cgo +1, ctypes +1, and pyo3 +1 if that surface is approved/present
(6 binding rows, total 7–8 for a new scalar). These include parity/error tests and
docs; pyo3 is absent from the D5 inventory, so its estimate is conditional, not a
requirement to create it. Other existing language surfaces require a separate scope
and estimate before claiming a shelf-wide done bar. A row must fit 40 minutes of
writing plus separate test work; split at a useful interface boundary if it cannot.
No new runtime dependency, lint checker or other crate is needed by C1–C5.

| Id / kind | Name and Rust sketch | User reason and its source | Source / licence | Oracle route | Size (medium rows) | Needs / disposition |
|---|---|---|---|---|---|---|
| C1 Convenience | `coaxial_disks_diameters(d1:T,d2:T,h:T)` | Accept drawing diameters directly; input-form use inferred from spec/disk_pairs.yaml's radius arguments. | R: disk_pairs | O disks with exact diameter conversion; S/X disk integral; P swap reciprocity and scaling | core 1; bindings +6 = 7 | No new tools; choose conversion/error naming; draft coaxial_disks_diameters.yaml. |
| C2 Convenience | `parallel_rectangles_centered(w1:T,h1:T,w2:T,h2:T,dx:T,dy:T,z:T)` | Accept panel sizes and center displacement without hand-building Rects; inferred use from spec/offset_rectangles.yaml. | R: offset_rectangles | O corner sum; S/X surface integral; P translation, swapping and equal-panel reduction | core 1–2; bindings +6 = 7–8 | No new tools; safe half-extent arithmetic and coordinate error attribution; draft parallel_rectangles_centered.yaml. |
| C3 Convenience | `parallel_strips_endpoints(a0:T,a1:T,b0:T,b1:T,h:T)` | Accept interval endpoints already present in a 2D section; inferred use from spec/strips_2d.yaml. | R: strips_2d; H unread background | O four endpoint distances; S/X line integral; P width reciprocity and translation | core 1–2; bindings +6 = 7–8 | No new tools; order endpoints and control subtraction overflow; draft parallel_strips_endpoints.yaml. |
| C4 Convenience | `element_disk_height(r:T,f:T)` | Recover spacing from a required capture fraction; inverse-design use derived from spec/element_views.yaml. | R: element_views | O inverse algebra; S/X forward defining integral at returned height; P monotonicity and round trip | core 1–2; bindings +6 = 7–8 | No root solver; choose open endpoint domain; draft element_disk_height.yaml. |
| C5 Convenience | `coaxial_disks_batch(inputs:&[[T;3]],out:&mut[Result<T,Error>])->Result<(),Error>` | Evaluate a caller's geometry sweep without repeated foreign calls; inferred use from scalar API and D5 binding inventory. | R: disk_pairs; docs/sverif/dod.md D5 | O/S/X per item independently; P scalar bit parity, empty and mixed-error batches | core 2; bindings +6–8 = 8–10 | No allocation; agree per-item failure and buffer ABI; draft coaxial_disks_batch.yaml. |
| S1 Sibling, reconciliation | `perpendicular_rectangles_offset(r1:Rect<T>,r2:Rect<T>)` | Support disjoint panels in perpendicular planes, the later topic in PLAN.md adjustment 5. | R: spec/perp_offset.yaml; B unread | O/S/X/P already described by that spec | no new core; 1 audit row, binding gaps priced separately (+0–6) | PLAN reason: long form unchecked in seed; status now implemented, so seed reason no longer justifies a new implementation. D1.11/D1.24 review and scope decision first. |
| S2 Sibling, reconciliation | `coaxial_cylinders_inner_to_outer(ri:T,ro:T,l:T)` and three companion factors in the existing spec | Model finite coaxial walls, PLAN.md adjustment 5. | R: spec/coaxial_cylinders.yaml; B unread | existing O/S/X/P, including shadowing | no new core; 1 audit row, binding gaps +0–6 | PLAN reason: long unchecked closed forms; implemented spec now exists. Reconcile D1.2/D1.24 before scheduling duplicate work; no new research tools. |
| S3 Sibling | `cone_to_base(r:T,h:T)` (interior lateral surface to its base) | Close a conical cavity using reciprocity and enclosure summation; topic explicitly deferred in PLAN.md. | R: relations; B unread background | O area relation; S/X visible-surface integral; P base-to-cone unity and enclosure closure | core 1–2; bindings +6 = 7–8 | PLAN gives no individual reason beyond later scope; still a new geometry. Fix one-sided cavity definition and review independent integral; no new dependency. BUILD-3 owns. |
| S4 Sibling | `planar_polygons(p:&[[T;3]],q:&[[T;3]],tol:T,work:&mut[T])->Result<(T,T),Error>` | Cover planar faces outside rectangle forms; PLAN.md adjustment 2. | R: defining integral in PLAN; B unread background | O unavailable closed form; independent S/X area quadrature; P tiling and reciprocity | research 1 + geometry/oracle 2 + adaptive method 2 + bindings at least 6 = 11+ | PLAN reason polygon fixture inputs unsupported still holds. Need polygon fixture schema, topology/orientation and error-estimate contract; no dependency approval assumed. BUILD-3 owns. |
| S5 Sibling | `ray_view_factor(samples:&[[T;4]],hits:&[bool])->Result<(T,T),Error>` (estimator sketch only) | Support nonstandard/occluded geometry via the Monte Carlo fallback named in PLAN.md adjustment 1. | R: PLAN deferred scope; original method paper/licence unidentified | O analytic reference geometries; X independent quadrature where possible; P sampling/statistical coverage | research 1 + sampler/geometry/estimator 3–5 + bindings at least 6 = 10–12+ | RNG/statistical-tolerance reason still holds; sketch omits intersection engine deliberately. Decide caller-supplied sampling, estimator/confidence semantics and geometry ownership before a spec; BUILD-3 owns. |
| A1 Adjacent, reconciliation | `gray_enclosure_heat_flows(n:usize,f:&[T],area:&[T],emissivity:&[T],eb:&[T],work:&mut[T],q:&mut[T])->Result<(),Error>` | Turn view factors into gray diffuse enclosure heat flows; PLAN.md adjustment 1. | R: spec/gray_network.yaml; B unread | existing O mpmath solve; X numpy solve; P energy conservation | no new core; 1 audit row, binding gaps +0–6 | BUILD-3 owns; matrix/workspace/validation reason was addressed by an implemented spec, subject to D1.9/D1.24 verification. No second solver planned. |
| A2 Adjacent | `blackbody_emissive_power(temperature:T)` | Convert temperatures to the eb input required by spec/gray_network.yaml; inferred next user operation. | R: gray_network input contract; physical-constant source/licence not yet checked | O high-precision temperature law; X independent evaluation; P fourth-power scaling | constant/source review 1 + core 1 + bindings 6 = 8 | Separate thermal-radiation properties crate (catalog id unavailable locally), not geometric core; decide kelvin domain and constant version/source first. No dependency added here. |
| A3 Adjacent | `spectral_band_fraction(lambda_lo:T,lambda_hi:T,temperature:T)` | Add band properties to gray exchange; spectral/directional properties explicitly deferred in PLAN.md. | R: deferred scope; B unread; constant/data source terms not checked | O high-precision band integral; X independent quadrature; P band additivity and full-spectrum limit | research 1–2 + core/oracle 2–3 + bindings 6 = 9–11 | Own in thermal-radiation properties crate (catalog id unavailable); PLAN states later scope, no more specific reason. Need physical constants, spectral law and approximation/range policy; no tabulated optical data without terms check. |

Units infrastructure is also deferred in PLAN.md; its reason is not more specific than
later scope. Keep C2's unit-neutral contract: unit conversion belongs to caller or a
separately approved units crate. Calculator pages, printed-table comparisons and the
platform matrix are delivery/verification work, not additional mathematical functions.
Other languages and Python mentioned as later in PLAN.md already have public surfaces
in D5; do not schedule a new language implementation solely from that stale wording.
No sibling list from upstream modules could be checked; S1–S5 use only PLAN's local
later list, and A3 covers its spectral/directional topic without promising both.

The five proposed specs are API drafts, not implementation approvals. Their validation
entries are future tests, not passing evidence. Given generated independent references,
when each named test runs in both precisions, then its O bound and P identities must
hold; X has a separate quadrature bound. Generator rows set scales/tolerances before
implementation, never from crate outputs. Fresh edges include nonfinite inputs,
argument precedence, subnormals, extreme scale ratios and f32-rounded inputs. Every
new test must finish under one minute. No Petri, whole-board or service changes apply.

The required worker progress record lives under docs/worker-notes/; this is the explicit
session-required exception to the docs/sverif-only diff criterion. No other path is changed.

Ranked list (use/size judgment from the local APIs, not measured demand; best first).
Each line states the remaining decision before work starts; YAML links are the drafts.

1. C2 [parallel_rectangles_centered](proposed/parallel_rectangles_centered.yaml): approve center/offset convention and attribution of unrepresentable derived coordinates.
2. C3 [parallel_strips_endpoints](proposed/parallel_strips_endpoints.yaml): approve endpoint validation and overflow policy.
3. C4 [element_disk_height](proposed/element_disk_height.yaml): approve exclusion of zero-height/infinite-height endpoints and underflow as NoValue.
4. C1 [coaxial_disks_diameters](proposed/coaxial_disks_diameters.yaml): approve half-diameter underflow behavior and binding names.
5. C5 [coaxial_disks_batch](proposed/coaxial_disks_batch.yaml): approve buffer ABI, length mismatch atomicity and per-item statuses.
6. S3 cone_to_base: approve interior cavity geometry and independent integral design before spec authoring.
7. S1 perpendicular_rectangles_offset: resolve PLAN/spec discrepancy and verify existing coverage before estimating binding gaps.
8. S2 finite coaxial cylinders: resolve PLAN/spec discrepancy and verify existing coverage before estimating binding gaps.
9. A1 gray enclosure network: resolve PLAN/spec discrepancy and verify existing coverage before estimating binding gaps.
10. A2 blackbody_emissive_power: assign catalog owner and approve physical-constant provenance.
11. S4 planar_polygons: approve polygon topology, fixture schema and error estimate semantics; then authorize research rows.
12. S5 ray_view_factor: approve geometry/intersection and sampling contract; then authorize statistical-method research rows.
13. A3 spectral_band_fraction: assign catalog owner and approve spectral/constant sources before research rows.
