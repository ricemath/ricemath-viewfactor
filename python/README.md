# pyrmathviewfactor

Closed-form radiation view factors for Python. The wheel holds the C library of the Rust crate
`ricemath-viewfactor` and calls it through `ctypes`, with the same bits as the Rust result.

```sh
pip install pyrmathviewfactor
```

```python
import pyrmathviewfactor
```

See `docs/python.md` in the repository for the API and the error classes.
