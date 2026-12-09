# pyrmathviewfactor wheels

## Wheels that the workflow builds

The workflow `.github/workflows/wheels.yml` builds one wheel for each row of this table.
Each wheel is a `cp311-abi3` wheel.
It works with Python 3.11 and later.

| Operating system | CPU | Runner | Wheel platform tag | Python tag |
| --- | --- | --- | --- | --- |
| Linux (glibc) | x86_64 | `ubuntu-24.04` | `manylinux2014`, x86_64 | abi3 (`cp311-abi3`) |
| Linux (musl) | x86_64 | `ubuntu-24.04` | `musllinux_1_2`, x86_64 | abi3 (`cp311-abi3`) |
| Linux (glibc) | aarch64 | `ubuntu-24.04-arm` | `manylinux2014`, aarch64 | abi3 (`cp311-abi3`) |
| Linux (musl) | aarch64 | `ubuntu-24.04-arm` | `musllinux_1_2`, aarch64 | abi3 (`cp311-abi3`) |
| macOS | x86_64 | `macos-15-intel` | `macosx`, x86_64 | abi3 (`cp311-abi3`) |
| macOS | arm64 | `macos-15` | `macosx`, arm64 | abi3 (`cp311-abi3`) |
| Windows | x64 | `windows-2022` | `win_amd64` | abi3 (`cp311-abi3`) |

The workflow builds no source distribution.

## Minimum system versions

- Linux (glibc): the workflow sets `manylinux2014`.
- Linux (musl): the workflow sets `musllinux_1_2`.
- macOS: the workflow sets `MACOSX_DEPLOYMENT_TARGET` to `11.0`, so the wheel needs macOS 11.0 or later.
- Windows: the workflow sets no minimum version.

## What is inside a wheel

A wheel for the version 0.1.0 holds these parts:

- `pyrmathviewfactor/_native_pyo3.abi3.so`: the compiled pyo3 module (the file name in the Linux wheel).
- The ctypes layer: `_native.py`, `_functions.py`, `_errors.py` and `_common.py`.
- `pyrmathviewfactor/__init__.py`.
- `pyrmathviewfactor/__init__.pyi` and `pyrmathviewfactor/_native_pyo3.pyi`: the type stubs.
- `pyrmathviewfactor/py.typed`: the marker for typed packages.
- The licence files `LICENSE-MIT` and `LICENSE-APACHE`, and the metadata, in the `dist-info` folder.

The compiled module is `_native_pyo3.pyd` in the Windows wheel.
The wheel holds no C library.
The package uses the compiled module when it imports.
It uses the ctypes layer only when the compiled module does not import.
The ctypes layer then needs a C library that you build yourself.
Read [the install guide](python-install.md) for the steps.

## Runtime dependencies

The wheel has no runtime dependency.
The `dependencies` list of `python/pyproject.toml` is empty.

## How the workflow checks a wheel

For each platform, the workflow builds the wheel with maturin-action and Rust 1.100.1.
Then it installs the wheel in a new virtual environment.
It runs `test_replay.py` against the installed wheel with `RICEMATH_VIEWFACTOR_BACKEND=pyo3`.
The workflow does not run this step for the musllinux wheels.
The wheels are uploaded as workflow artifacts with the name `wheels-<runner>-<target>-<tag>`.

## How a release is made

The workflow `wheels.yml` runs when a tag that starts with `py-v` is pushed.
It also runs when a person starts it by hand (`workflow_dispatch`).
A hand start builds the wheels and does not publish.
The `publish` job runs only for a `py-v*` tag, after all wheel jobs end.
It publishes the wheels to PyPI with PyPI trusted publishing.
The workflow uses no token and no secret.
The job stops when the tag version and the `version` field of `python/pyproject.toml` differ.

Read [the release guide](python-release.md) for the release steps.
Read [the install guide](python-install.md) to build a wheel from source.
