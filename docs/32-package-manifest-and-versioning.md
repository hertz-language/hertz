# Package manifest and versioning proposal

**Status:** Proposed package-manager contract. No manifest parser, resolver, lockfile or registry client is implemented.

## Manifest

The project manifest is `hertz.toml`, encoded as UTF-8 TOML. The initial schema is:

```toml
[project]
name = "example-app"
version = "0.1.0"
description = "Example Hertz application"
readme = "README.md"
license = "MIT"
source = "src"

[dependencies]
# package-name = "^1.2"

[dev-dependencies]
# test-helper = "~0.4"
```

Required fields are `project.name` and `project.version`. Other project metadata is optional. Dependency tables are keyed by canonical package name. Unknown top-level tables must be preserved or rejected with a clear schema-version diagnostic; implementations must not silently reinterpret them.

A future schema must add an explicit manifest schema version before incompatible field changes. The initial proposal does not prescribe build scripts or execute manifest expressions.

## Package identity

- Package names are lowercase ASCII.
- Allowed characters are lowercase letters, digits and single hyphens between non-empty segments.
- Names are case-insensitive at user input and normalized to lowercase for identity.
- Underscores, whitespace, path separators and Unicode confusables are not valid canonical package-name characters.
- Registry identity is the normalized name plus an immutable version.

## Versioning

Use Semantic Versioning 2.0.0. Published versions are immutable. A yanked version remains resolvable for existing lockfiles but is excluded from new unconstrained resolution. Prerelease identifiers follow SemVer ordering and must not be silently treated as stable releases.

Version constraints must be parsed into a normalized representation and resolved deterministically. The exact supported constraint grammar requires an RFC before implementation.

## Dependency sources and integrity

Future dependencies may use the default registry, an explicit registry, a Git repository pinned to an immutable commit, or a local path. Git branches and floating tags are not reproducible lockfile identities. Lockfiles must record resolved version/source, immutable revision where applicable, content checksum and dependency edges.

Registry responses and downloaded artifacts must be authenticated over TLS and verified against recorded cryptographic checksums before extraction. Package signatures and provenance require a separate versioned policy. Native build hooks are executable code and must require explicit trust/approval.

## Compatibility boundary

This document is a proposal for future tooling. It does not mean `hz init`, `hz add`, `hz install`, `hz update`, `hz build` or `hz publish` are implemented.
