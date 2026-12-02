I will inspect the cylinder enclosure replay failures and the oracle definitions.
I will distinguish fixture-count assumptions from numerical failures using the denser conditions.
I will make the smallest authorized regression change and preserve existing computed results.
I will run fixture integrity checks, focused Rust tests, and the project gate.
The supplied failures are exact row-count assertions (135 versus 21), not ULP failures; extracted the shared assertion and added a regression for that reported count before changing its behavior.
The oracle command cannot import mpmath in the available Python; no numerical failing input has been identified, so no fixture value or tolerance change is justified.
