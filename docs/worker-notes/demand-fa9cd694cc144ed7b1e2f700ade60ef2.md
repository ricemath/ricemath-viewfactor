Review finding: test_replay.py failed with "bad line" in both tests.
Likely cause: str.splitlines splits on control characters inside a detail field; now split on newline only (latin-1 decode, same as the native byte-to-char map).
No cargo here, so the result file cannot be made and the test cannot run on this machine.
