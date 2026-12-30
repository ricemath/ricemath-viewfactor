## Parts list and build proof for each release (unreleased)

The release of the crate and the C archives now has a parts list (SBOM, CycloneDX 1.6) and, in a public repository, a build proof. The C archives hold a pkg-config file. The workflow of the Python wheels publishes on a tag `py-v*`. The tool `tools/check_basics.py` checks the files, the versions, the workflows and the links of the repository.

