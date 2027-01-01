# Hertz Community Operations

This document defines repeatable community processes. It does not claim that GitHub Discussions, Projects, office hours or a community server are enabled.

## Recognition criteria

Recognize substantive work that has been merged or verifiably delivered: implementation with tests, regression discovery, documentation that resolves a real gap, review that materially improves correctness, security work or sustained support. Do not rank people by raw commit or issue counts. Attribute work to the GitHub record and obtain contributor opt-in before spotlighting a person.

## First merged pull request

After a first contribution is merged, a maintainer may post a concise acknowledgement linking the PR. Confirm the contributor's preferred public handle and do not infer biography, identity, employer or personal details. Recognition is optional and must not imply employment or maintainer status.

## Monthly contributor spotlight

1. Collect candidate contributions from merged PRs, reviews, tests, docs and community support during the calendar month.
2. Verify each statement against a public issue, PR, release or review record.
3. Contact the contributor for explicit opt-in and preferred attribution.
4. Draft a short technical summary focused on the change and its impact.
5. Obtain maintainer review before publishing.
6. Keep a correction/removal contact path and remove material on request.

## Maintainer progression

Progression is by invitation and review, not contribution volume. Evaluate technical judgment, code quality, review conduct, security awareness, reliability, communication and demonstrated ownership. Define a trial period, scoped permissions, mentor and periodic review before granting elevated access.

## Area ownership

Use the repository CODEOWNERS file and GitHub team membership as the authoritative sources for review ownership. Do not publish named area owners or backup reviewers until each person approves the role and the organization permissions reflect it. Until then, route questions through the relevant repository maintainers.

## Community metrics

Report date range and definitions with every metric:
- First-time contributor: first public merged PR visible in the selected repositories during the period.
- Repeat contributor: an account with at least two distinct merged PRs across the selected repositories.
- External merged PR: merged PR authored by someone who is not a maintainer for the repository at merge time; requires a verified maintainer list.
- Review latency: elapsed time from PR ready-for-review to first substantive human review; exclude draft time and bot events.
- Issue response latency: elapsed time from issue creation to first substantive human response; report median and sample size.

These measures omit private activity and may not represent all project participation. Never use them as a quality ranking.

## Response and review expectations

Acknowledge new reports when maintainers are available; prioritize security reports privately, then regressions and release-blocking defects. Avoid promising a fixed response SLA until maintainer capacity supports it. Keep review comments actionable and explain blocking changes.

## Monthly update format

- Released changes (links to tags/releases).
- Merged technical work (PR links).
- Known limitations and regressions.
- Contributor acknowledgements, only with opt-in.
- Next month's focus and open calls for help.

## Virtual contributor sessions

A session may be scheduled when at least one maintainer can attend. Publish the time, agenda, access method and notes link in advance. Do not advertise recurring office hours until an owner and cadence are confirmed.

## GitHub Discussions and Projects

An organization maintainer must enable Discussions and create categories such as Announcements, Help, Ideas/RFCs, Show and Tell and Introductions. An organization administrator must create a Projects V2 board with onboarding, beginner, website, automation, community and release-readiness views. Verify settings in GitHub before marking these tasks complete or linking them as active channels.

## Contributor introduction guide and FAQ

A contributor introduction should be optional and limited to information the person chooses to share: preferred GitHub handle, technical interests, the Hertz area they want to explore and any accessibility or communication preference they volunteer. Never request personal identifiers, employer details or private contact information.

Frequently asked questions:
- **Where do I start?** Read CONTRIBUTING.md and docs/CONTRIBUTOR_GUIDE.md, then choose a bounded open issue.
- **Can I work without Rust experience?** Yes. Documentation, examples and website tasks are valid contribution paths.
- **Can I implement a language feature directly?** Syntax, semantics, type-system, runtime ABI, package-format and public standard-library changes require an accepted RFC first.
- **Does a good-first-issue label guarantee assignment?** No. Confirm availability with maintainers.
- **What if CI fails on my platform?** Include the exact command, target, toolchain and logs in the PR; do not claim unrun platform validation.
- **How do I report a security issue?** Follow SECURITY.md and do not publish vulnerability details in a public issue.
