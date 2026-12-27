# Package publishing guide

**Status:** Planned workflow. Spectrum registry access, package building, signing and publishing commands are not implemented.

## Before publishing is available

A package will require a valid `hertz.toml` manifest, a canonical package name, a SemVer version, license metadata and a documented source layout. See `docs/32-package-manifest-and-versioning.md` for the proposed manifest and identity rules.

## Intended publication gates

A future publishing workflow must:
1. validate the manifest and package identity;
2. reject an already-published immutable name/version pair;
3. resolve dependencies deterministically and record a lockfile;
4. build from a clean source tree without undeclared network inputs;
5. run package tests and target-specific checks;
6. verify that included files match the declared package contents;
7. compute cryptographic checksums and attach provenance metadata;
8. require explicit approval for native build hooks;
9. authenticate to the selected registry over verified TLS;
10. publish immutable artifacts and record the registry response.

Yanking a package must prevent new unconstrained resolutions without breaking existing lockfiles. Published artifacts must not be silently overwritten.

## Security requirements

Do not publish credentials in manifests or source archives. Do not execute untrusted build hooks without explicit consent. Verify dependency checksums before extraction. Package signatures and provenance formats must be specified before being treated as a trust guarantee.

## Current CLI status

`hz publish`, `hz build`, `hz init`, `hz add` and related Spectrum commands are planned/reserved. This guide describes acceptance requirements; it is not an instruction to run a currently available publishing command.
