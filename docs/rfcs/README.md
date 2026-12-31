# Hertz RFC process

Use an RFC for changes to language grammar, static semantics, runtime ABI, memory model, standard-library APIs, package format, native extensions or compatibility guarantees.

1. Copy `0000-template.md` to the next available numbered filename.
2. Open a discussion/pull request marked **RFC**.
3. Record alternatives, Python syntax compatibility, semantics, migration, security, tests and implementation stages.
4. Request maintainer review. Do not implement a language-breaking design before acceptance.
5. After acceptance, link the implementation PR and update `task.md`, language docs and compatibility matrix.

RFC status: `Draft`, `In Review`, `Accepted`, `Rejected`, `Withdrawn`, or `Implemented`.
