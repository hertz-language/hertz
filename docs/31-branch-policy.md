# Branch and merge policy

This policy describes the intended collaboration model. Repository branch protection settings and hosted CI enforcement must be verified separately; documentation does not prove those settings are enabled.

## Long-lived branches

- `main`: production-ready, release-tag source. Only reviewed changes with required CI checks passing should merge here.
- `staging`: integration branch for release-candidate validation. It should contain changes already passing feature-level CI.
- `develop`: shared development integration branch. It may contain accepted work not yet suitable for a release.
- `feat/<topic>`: isolated feature work; branch from the integration base specified by the issue and merge back through a pull request.
- `fix/<topic>`: focused defect correction; target the earliest affected supported branch, then forward-merge where required.
- `release/<version>`: optional stabilization branch for a release candidate; scope is limited to release blockers and documentation/artifact corrections.
- `hotfix/<topic>`: urgent production correction, merged to `main` and propagated to active integration branches.

## Pull request gates

- Require a review before merging shared branches.
- Require the full applicable CI workflow to pass.
- Require tests and compatibility documentation for behavior changes.
- Require an accepted RFC for grammar, semantics, runtime ABI, package format or standard-library API changes.
- Do not force-push shared long-lived branches or rewrite published tags.
- Release tags use immutable `vMAJOR.MINOR.PATCH` names and must map to a dated changelog entry.

## Operational caveat

The workflow currently runs on pull requests and configured branch pushes. GitHub branch protection, required-review counts and required-status-check settings are repository-host configuration and must be audited in GitHub; this document does not claim they are enabled.
