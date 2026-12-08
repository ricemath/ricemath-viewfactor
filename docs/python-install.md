# Install pyrmathviewfactor

## Install from PyPI

Run this command:

```sh
pip install pyrmathviewfactor
```

The package needs Python 3.11 or later.
The package has no runtime dependency.
Each wheel uses the stable ABI of Python 3.11 (`abi3`).
The wheel tag is `cp311-abi3`.
One wheel serves all Python versions from 3.11.

## Use a virtual environment

On Linux and macOS:

```sh
python3 -m venv .venv
source .venv/bin/activate
pip install pyrmathviewfactor
```

On Windows:

```bat
python -m venv .venv
.venv\Scripts\activate
pip install pyrmathviewfactor
```

## Check the installation

This command imports the package and calls one function:

```sh
python -c "import pyrmathviewfactor as vf; print(vf.parallel_rectangles(1.0, 1.0, 1.0))"
```

The command prints `0.19982489569838735`.
You can also run this code:

```python
import pyrmathviewfactor as vf

print(vf.BACKEND)
print(f"{vf.parallel_rectangles(1.0, 1.0, 1.0):.6f}")
```

`vf.BACKEND` is `"pyo3"` when the package uses the compiled module.
The second line prints `0.199825`.

## When no wheel matches your platform

Wheels exist for these platforms:

- Linux x86_64 and Linux aarch64 (manylinux and musllinux)
- macOS x86_64 and macOS arm64
- Windows x64

See [the wheel notes](python-wheels.md) for the tags.
For other platforms, no wheel exists.
Build a wheel from the source of the repository.

### Build from source

1. Install Rust with `rustup`.
   The file `rust-toolchain.toml` selects the `stable` channel.
2. Install Python 3.11 or later and maturin (`pip install maturin`).
3. Get the repository: `https://github.com/ricemath/ricemath-viewfactor`.
4. Run this command in the root of the repository:

```sh
(cd python && maturin build --release --offline --locked -o ../target/wheels)
```

This command is the wheel build command of `tools/gate.sh`.
The `--offline` option needs the Cargo packages in the local cache.
Remove `--offline` to let Cargo download them.

Then install the wheel:

```sh
pip install target/wheels/pyrmathviewfactor-*.whl
```

### Use a self-built C library

The wheel has no C library.
The package uses the C library only when the compiled module does not import.
Build the C library in the root of the repository:

```sh
cargo build --release -p ricemath-viewfactor-capi
```

The command writes `target/release/libricemath_viewfactor_capi.so`.
On macOS the file is `libricemath_viewfactor_capi.dylib`.
On Windows the file is `ricemath_viewfactor_capi.dll`.

Set the environment variable `RICEMATH_VIEWFACTOR_LIB` to the path of this file.
Set it before you import the package.

```sh
RICEMATH_VIEWFACTOR_LIB="$PWD/target/release/libricemath_viewfactor_capi.so" python3 -c "import pyrmathviewfactor"
```

If the variable is set, the package uses only that path.
If the variable is not set, the package searches in this order:

1. The `_lib/` folder of the installed package, when the folder holds the library.
2. The folder `target/release/` of the repository.

### Error when no library is found

If the package finds no library, it raises `LibraryNotFoundError`.
`LibraryNotFoundError` is a subclass of `OSError`.
The message has this form:

```text
C library missing: RICEMATH_VIEWFACTOR_LIB=None; wheel=<path>; default=<path>
```

Build the C library and set `RICEMATH_VIEWFACTOR_LIB` to its path.

## Uninstall

```sh
pip uninstall pyrmathviewfactor
```

Read [the notes for Python users](python-notes.md) for the points that are special to Python.
