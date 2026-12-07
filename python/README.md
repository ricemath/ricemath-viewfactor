# pyrmviewfactor

Closed-form radiation view factors for Python. The wheel holds the C library of the Rust crate
`ricemath-viewfactor` and calls it through `ctypes`, with the same bits as the Rust result.

```sh
pip install pyrmviewfactor
```

```python
import pyrmviewfactor
```

See `docs/python.md` in the repository for the API and the error classes.
