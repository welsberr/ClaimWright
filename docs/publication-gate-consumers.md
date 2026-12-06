# Publication gate consumers

ClaimWright's `publication check` report is an offline evidence surface for
GroundRecall, CiteGeist, and accountable publication workflows. Consumers may
store and display findings, route unresolved work for human review, and retain
the report with the release record.

The `decision` is not a permission grant. The report sets `approval_state` to
`approved` when its supplied review evaluates to `pass`; this field does not
authenticate the reviewer or constitute final publication approval. In
particular, consumers must never
convert `hard_gate` to `allow`, infer originality from a similarity score, or
treat a finding as a misconduct adjudication. A separate human publication
approval remains required after an integrity `pass`.

The versioned fixture at
`fixtures/groundrecall/publication_gate_mcp_responses.json` defines the planned
future `claimwright.publication_gate` MCP response shape. It is a fixture only;
no MCP server or network adapter is implemented by this roadmap.

CI should propagate ClaimWright exit status unchanged: 0 permits the next
review stage; 1 indicates a hard gate, denial, or certain rejected similarity/PDF
inputs; 2 indicates other invalid input or arguments; and 3 indicates an I/O
failure. Some rejected inputs produce an error on stderr before any JSON
report is rendered. All nonzero results stop the workflow.

## Running and validating the gate

Run commands from the repository root; the gate binds the current
`policies/academic_publication.yaml` file. Examples:

```sh
cargo test --offline --manifest-path tools/claimwright/Cargo.toml
cargo fmt --manifest-path tools/claimwright/Cargo.toml -- --check
cargo run --manifest-path tools/claimwright/Cargo.toml -- publication check \
  --artifact fixtures/publication/passing-artifact.txt \
  --review fixtures/publication/passing-review.json --format json
cargo run --manifest-path tools/claimwright/Cargo.toml -- publication similarity generate \
  --artifact draft.md --comparison-corpus reviewed-sources --output candidates.json
```

The passing fixture is synthetic test data, not a review of a real publication.
`init-review --similarity-report candidates.json` carries candidates requiring
classification into the initialized review. `check --similarity-report` binds
the candidate report to the artifact. Unknown materiality and unresolved material
matches keep the gate closed. Exact-match locations use zero-based token ranges;
near-match locations are document-level discovery hints. Unreadable corpus files
fail the scan instead of silently disappearing from its coverage.

The CLI only tests selected fields and declared dispositions. It does not
determine whether nonempty evidence is meaningful, whether a similarity review
was actually performed, or whether a reviewer has authority. A prior synthetic
passing fixture containing `pending integrity review` evidence and a
`not yet performed` similarity method was accepted. The fixture has been
corrected, and the evaluator now hard-gates those specific evidence and method
markers in a completed review. A documented not-applicable similarity check may
retain the method marker. The evaluator cannot reliably detect other
placeholders or verify substantive review; do not use its `pass` as evidence
that substantive review occurred.

Choose new output paths distinct from artifact, review, and corpus files.
`publication check --output` and `publication similarity generate --output`
refuse existing destinations. `init-review` also refuses an existing path
unless `--force` is supplied; the override refuses a symlink output and an
existing file that aliases a known input. On Unix, this includes hard links.
These protections are not a complete filesystem security boundary: file
contents are not written atomically, file modes follow the process environment,
and the force path is not protected against all concurrent filesystem changes.
Protect confidential files accordingly.

Destination profiles use a strict, flat `key: value` format, with full-line
comments allowed. This is not a general YAML parser. Example:

```yaml
schema_version: claimwright.destination_policy.v1
destination: example-journal
policy_version: v1
require_ai_disclosure: true
require_prior_publication_disclosure: true
```

The review must name that destination and policy version. Unknown/duplicate keys,
unsupported schema versions, and malformed booleans are rejected. Requirements
can add findings but cannot weaken an existing denial or core-policy gate.

## Verification limits

The checker validates declared evidence and review metadata; it does not
authenticate a human signature, independently inspect every cited source, prove
originality, or determine whether a disclosure is substantively adequate.
Destination evidence checks are presence or simple string checks, not editorial
judgments. The code performs hand-written shape and semantic validation; it
does not execute the JSON Schema files as a general schema validator. UTF-8
text is hash-bound as supplied (including HTML markup). PDFs can verify a
reviewed text companion through the explicit extraction workflow below. Other
non-text artifacts remain gated. Review timestamps support calendar dates and UTC offsets, with
whole-second future checks; leap-second notation is rejected.

Regression tests cover initialization, overwrite protection, pass/deny retention,
destination identity and version, unresolved/unknown similarity, stale hashes,
invalid arguments, I/O errors, and malformed timestamps. These tests establish
the tested behavior, not a security certification.

## PDF text verification

For PDFs with extractable text, install Poppler's `pdftotext` (`poppler-utils`
on Debian/Ubuntu). Prepare a text companion, then initialize the PDF review:

```sh
pdftotext -layout -enc UTF-8 -eol unix manuscript.pdf manuscript.txt
cargo run --manifest-path tools/claimwright/Cargo.toml -- publication init-review \
  --artifact manuscript.pdf --extracted-text manuscript.txt \
  --release-scope personal-site-preprint --output pdf-review.json
```

Initialization still creates an unresolved review. Review the extracted text
and the rendered PDF, complete the integrity checks, and record accountable
human approval. Both `artifact_sha256` (PDF bytes) and `artifact_text_sha256`
(text bytes) must be bound in that review. Then run:

```sh
cargo run --manifest-path tools/claimwright/Cargo.toml -- publication check \
  --artifact manuscript.pdf --extracted-text manuscript.txt \
  --review pdf-review.json --format json
```

Include `--similarity-report` for any companion candidate reports; those reports
must bind the PDF hash when checking the PDF. An already reviewed text companion
does not by itself approve a PDF: its review must cover the PDF and its rendering.
For an existing PDF review whose approved evidence already binds both artifacts,
record the text-hash addition as a traceable binding update without claiming a
new human approval.

The checker sends the same PDF byte snapshot that it hashes to `pdftotext`,
using fixed layout, UTF-8, and Unix-line-ending options. It requires exact byte
agreement with the supplied text and checks the review's text hash. It does not
normalize differences away or accept a supplied text hash as proof of extraction.
The JSON report records the extractor version, method, and extraction limits.
If extraction changes with a Poppler version, review the difference before
rebinding; do not silently replace approved text.

Without `--extracted-text`, PDFs remain gated as before. Corrupt PDFs, empty or
non-UTF-8 text, or a text mismatch fail closed; missing files/tools are I/O
failures. The option is rejected for other artifact formats. Extraction does
not check images, detect all missing OCR, guarantee reading order, or replace
visual inspection. Scanned PDFs need a separately supported OCR workflow; no
OCR fallback or human-review waiver is implemented here. Existing denial,
similarity, policy, and publication-approval requirements remain in force.
