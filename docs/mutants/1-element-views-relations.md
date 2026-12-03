Previously uncaught: 34; killed by this row: 23; equivalent: 11.

Locations below refer to the original production line numbers, which this row preserves.
The tests are in `tests/mutants_1_element_views_relations.rs` and the private
`mutation_tests` modules of `src/element_views.rs` and `src/relations.rs`.

| Location | Mutation | Equivalence reason |
|---|---|---|
| `element_views.rs:211:14`, `signed_corner` | `*` to `/` | The nonzero finite argument divided by its absolute value is exactly +1 or -1, and multiplication and division by either sign give the same bits. |
| `element_views.rs:211:30`, `signed_corner` | `*` to `/` | The second sign is also exactly +1 or -1 after the zero guard and input validation, so multiplication and division are identical. |
| `element_views.rs:284:18`, `offset_parts` | `>` to `>=` | The changed branch occurs only at h=e, where both branches evaluate the same operands in the same order. |
| `element_views.rs:318:22`, disk scale | `>` to `>=` | At r=h either branch selects the same positive floating-point value. |
| `element_views.rs:319:22`, disk scale | `>` to `>=` | At e=scale either branch selects the same positive floating-point value. |
| `element_views.rs:364:28`, annulus scale | `>` to `>=` | At r_outer=h either branch selects the same positive floating-point value. |
| `element_views.rs:365:22`, annulus scale | `>` to `>=` | At e=scale either branch selects the same positive floating-point value. |
| `relations.rs:165:25`, `reradiating_exchange` | `>` to `>=` | The newly admitted left=0 case has right>0, so its added conductance is exactly zero and space remains f12. |
| `relations.rs:165:35`, `reradiating_exchange` | `&&` to `||` | The newly admitted cases have exactly one zero path and a positive denominator, so their added conductance is zero. |
| `relations.rs:165:44`, `reradiating_exchange` | `>` to `>=` | The newly admitted right=0 case has left>0 and ratio>=1, so its added conductance is exactly zero. |
| `relations.rs:304:20`, `solve_radiosity` | `+` to `*` | Starting the pivot scan at k instead of k+1 only compares the pivot magnitude with itself, which cannot satisfy strict greater-than. |

| Killed locations | Regression evidence |
|---|---|
| `element_views.rs:239,242,274,277` (`<` to `<=`) | Equal bounds produce the named ordering error before any later invalid argument. |
| `element_views.rs:284` (`>` to `==`) | With radius equal to height and a small offset, the private helper must retain the exact offset square. |
| `element_views.rs:318,364` (`>` to `<` or `==`) | Extreme unequal lengths require normalization without overflow and give exact zero or unit limits. |
| `element_views.rs:319,365` (`>` to `==`) | A dominant offset must normalize the smaller lengths to zero rather than overflow. |
| `relations.rs:61` (`+` to `*` or `-`) | Reciprocity accepts positive excesses up to exactly two epsilons. |
| `relations.rs:111,116` (`+` to `*` or `-`, delete unary `-`) | Summation accepts exactly two epsilons of excess for two terms and rejects three. |
| `relations.rs:305` (six listed mutations) | Exact-solution systems exercise later rows and columns, retain the maximum pivot, and preserve the first equal-magnitude pivot. |
| `relations.rs:321:24` (`+` to `*`) | The private solver tests check that eliminated columns remain exactly zero in the workspace. |

Validation uses cargo-mutants 27.1.0 with two workers (the repository CPU limit).
The unrestricted 517-mutant campaign was interrupted for the session time limit;
two targeted campaigns select the exact 34 mutations supplied in the work packet.
The second campaign includes the positive-subnormal disk regression added after
the first campaign exposed premature underflow. The full unrestricted campaign
remains unverified; these counts apply to the supplied 34 mutations only.

Final targeted result: 34 tested, 23 caught, 11 missed (the table above),
zero timeouts and zero unviable mutations. New test binaries finish in 0.01 seconds or less.

The project gate exited 0 with `GATE GREEN`, using
`XDG_CACHE_HOME="$PWD/target/gate-cache" nice -n 10 tools/gate.sh`
to keep the Go analyzer cache inside the writable checkout.
