Complete the XLL UDF set and fixture replay within the assigned scope.
Read the plan and current implementation before choosing the smallest needed changes.
Write failing checks first where additions are needed, then run focused checks and the declared gate.
The inherited implementation contains 45 rows and replay; checking ABI lint and available cross-test tools before changes.
Focused GCC and clang-tidy checks started; Windows Rust target is absent, so the gate will skip wine replay.
Reproduced the ABI header readability failure and replaced its equivalent condition with #ifndef under the owner lint-only exception; gate is running.
