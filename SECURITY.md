# Security policy

## Supported versions

Hertz is pre-1.0 software. Security fixes are applied to the active development branch; older experimental releases may not receive backports. Do not use the compiler, package tooling or generated programs as a security boundary without an independent threat assessment.

## Reporting a vulnerability

Do not publish exploitable details in a public issue. Use GitHub's **Report a vulnerability** private reporting feature for this repository. Include the affected commit/version, platform, reproduction steps, impact assessment and any proof of concept that can be shared safely. Avoid including real credentials, personal data or production secrets.

If private reporting is unavailable, contact the repository maintainers privately using the contact details published in the GitHub organization profile. A public issue should be a last resort and should not include exploit details.

## Scope

Relevant areas include compiler/parser crashes or memory-safety defects, miscompilation, unsafe native ABI boundaries, path traversal, package resolution/integrity, malicious build inputs, denial of service, and unintended host process or filesystem access.

## Response

Maintainers will acknowledge reports, assess severity and affected versions, coordinate a fix and disclosure timeline with the reporter, and publish an advisory when appropriate. No response-time SLA is promised while the project is experimental.

## Safe-use limitations

Hertz is not currently a hardened sandbox. Do not execute untrusted Hertz programs or install untrusted packages on sensitive systems. Package signatures, sandboxing, a full runtime threat model and security audit remain pending roadmap items.
