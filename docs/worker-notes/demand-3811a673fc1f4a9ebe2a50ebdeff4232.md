Implement the caller-owned C error detail ABI in capi/src/lib.rs and document its rules in AGENTS.md.
Read the plan and existing error mapping before changing the wrapper; preserve codes and outputs.
Add failing Rust tests first, then implement details and verify focused tests and the project gate.
Use the corrected no_std rlib command from the packet; do not alter build profiles or panic handling.
