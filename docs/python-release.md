# Releasing the Python package `pyrmathviewfactor`

The workflow `.github/workflows/wheels.yml` builds the platform wheels and publishes them to PyPI
when a tag `py-v<version>` is pushed. It uses PyPI trusted publishing: there is no token and no
secret in the repository.

## One-time setup: the trusted publisher

Create the trusted publisher on PyPI before the first tag. Its fields:

- PyPI project: `pyrmathviewfactor`
- Owner: `ricemath`
- Repository: `ricemath-viewfactor`
- Workflow: `wheels.yml`
- Environment: `pypi`

## Release steps

1. Bump `version` in `python/pyproject.toml`.
2. Merge the change to the main branch.
3. Push the tag `py-v<version>` on main, for example `py-v0.1.1` for `version = "0.1.1"`.

The publish job stops when the tag and `version` differ, and when a file in `dist` does not start
with `pyrmathviewfactor-`. The Rust tag `v*` does not start this workflow.

`workflow_dispatch` builds the wheels as a test run; the publish job runs only on a `py-v*` tag.
