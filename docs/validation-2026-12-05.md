# Documentation and checker review — 5 December 2026

This note records a local review of the ClaimWright checkout at base commit
`229eae1`, followed by documentation and synthetic-fixture corrections. The
PDF extraction commit was one commit ahead of the fetched `origin/main` at
`366d19e` when the review began; it should not be assumed to be present on that
remote branch until merged.

The review compared the README, publication and decision-challenge roadmaps,
consumer documentation, policy files, Rust CLI, and tests. The main roadmap
still listed the publication evaluator as future work even though a partial
implementation exists. Other descriptions blurred the distinction between
policy obligations and checks the executable actually performs. The documents
now state the current boundaries and preserve unfinished work as such.

The previous synthetic `passing-review.json` combined `pass` statuses with
`pending integrity review` evidence, `not yet performed` as the similarity
method, and unresolved-review limitations. Running the current evaluator on
that exact fixture initially returned exit `0`, `overall_decision: pass`, and
`approval_state: approved`. The fixture has been corrected to identify its
evidence as synthetic. Subsequent hardening now returns `hard_gate` for that
old record by detecting its pending-evidence and similarity-method markers. A
documented not-applicable similarity check may retain the method marker, and a
pending final publication decision alone does not block an integrity pass. It does
not reliably detect arbitrary placeholder evidence, verify reviewer authority,
or authenticate whether a substantive review occurred. The CLI's `approved`
field is a report state, not final human publication approval.

Source inspection also found that `publication check --output` and
`publication similarity generate --output` previously overwrote existing
files. They now use exclusive creation. Review initialization also uses
exclusive creation by default, and its explicit `--force` refuses a symlink or
an existing alias of a known input. Similarity generation now scans and hashes
the same artifact-byte snapshot. These changes do not establish a complete
filesystem security boundary or atomic output contents.

Validation in this checkout after the fixture and documentation changes:

- `cargo test --offline --locked --manifest-path tools/claimwright/Cargo.toml`:
  **32 passed** (11 unit, 3 substrate CLI, and 18 publication integration tests).
- `cargo fmt --manifest-path tools/claimwright/Cargo.toml -- --check`: passed.
- `bash -n examples/publication-gate-ci.sh`: passed.
- The substrate check and synthetic passing publication fixture both ran
  successfully. These results are software checks, not a publication review.

The [grounding evaluation implications](grounding-evaluation-implications-2026-12-05.md)
describe how these findings bear on the ongoing GroundRecall and MOSAN-inspired
experiments. No public release was made as part of this work.
