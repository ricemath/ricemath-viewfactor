Repair the reported Python number-form typing findings without changing dispatch behavior.
Read repository and Python rules, then adjust annotations and runtime narrowing.
Run focused Python tests, generation checks, and applicable lint commands; leave the full gate to the factory.
Typing repair now uses TypeGuard for optional NumPy scalars and sequences, callable checks for exports, and typed test callbacks. Focused checks are running.
