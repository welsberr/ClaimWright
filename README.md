# ClaimWright

ClaimWright is a human-agent research collaboration framework for grounded claims, adversarial review, and public-safe publication.

It helps researchers, writers, developers, and AI agents work from the same operating agreement: claims should be scoped, evidence should be traceable, citations should be reviewable, uncertainty should remain visible, and public artifacts should not outrun their grounding.

## Why It Exists

AI assistants can accelerate research and publication, but they can also create extra review work: unchecked claims, vague citations, hidden assumptions, overconfident summaries, and public-facing text that sounds better grounded than it is.

ClaimWright is designed to reduce that burden without lowering standards. It gives collaborators a shared structure for:

- turning private ideas into public-safe artifacts;
- keeping claims, citations, corrections, and negative results reviewable;
- making adversarial review part of normal work;
- protecting reputation when the work may be scrutinized closely;
- matching model, tool, and compute effort to task risk and complexity.

## What It Provides

ClaimWright combines a human-readable memorandum of understanding with machine-readable policy files and a small executable checker.

The policies and role cards describe intended practice. The CLI implements
only the checks described below; it does not automatically carry out the full
research workflow.

Current materials and capabilities:

- **Collaboration MOU:** defines the working agreement between human researchers and AI assistants.
- **Claim lifecycle:** names claim states such as exploratory, supported, contested, stale, contradicted, public-safe, and private-only.
- **Confidence dimensions:** tracks source reliability, source access depth, claim-source fit, methodological strength, consensus status, adversarial robustness, currentness, and human review confidence.
- **Mixed enforcement model:** advisory for private exploration, soft gates for costly or durable actions, hard gates for public-release hazards.
- **Agent role cards:** defines responsibilities for claim auditing, adversarial review, citation review, synthesis mapping, knowledge-base maintenance, and publication gating.
- **Pre-action and post-action checks:** helps agents evaluate reversibility, evidence standards, public/private boundaries, capacity cost, assumptions, unresolved risks, and broader knowledge-base effects.
- **Citation review pattern:** keeps accepted, rejected, and unresolved citation candidates reviewable instead of silently discarding costly retrieval work.
- **Academic-publication integrity policy:** specifies reviews for attribution, overlap, research integrity, citations, disclosure, rights, ethics, confidentiality, harmful content, and destination policy. The publication CLI checks the supplied review record; it cannot determine whether those reviews were actually performed or their evidence is adequate.
- **Scientific virtues grounding:** incorporates Pennock-style scientific virtues as operational constraints on agent behavior.
- **Rust substrate checker:** checks required files and markers and validates selected decision-challenge fixtures. It is not a general-purpose validator for arbitrary challenge records.
- **Offline publication CLI:** initializes review records, checks artifact/policy bindings, preserves deny and hard-gate decisions, imports or generates similarity candidates, verifies PDF text companions through Poppler, and applies destination requirements. A passing record permits the next review stage; it does not grant publication permission.

## Use Cases

Use ClaimWright when AI-assisted work needs to be faster, but also more defensible.

Good first use cases:

- **Private claim to public artifact:** move a speculative or working claim through evidence review, adversarial challenge, citation review, and final human publication approval.
- **Citation-heavy research:** preserve why sources were accepted, rejected, or left unresolved, especially when relevance is not obvious from metadata alone.
- **Scientific or technical publishing:** help reviewers identify stale, contradicted, unsupported, or private-only material before release.
- **AI-assisted literature synthesis:** require cross-field syntheses to show how knowledge from one domain does useful work in another.
- **Research memory maintenance:** guide a reviewer to mark affected claims stale and open follow-up tasks. An automated stale-claim scanner is planned.
- **Agent workflow design:** give agents explicit roles, authority limits, review states, and escalation rules.
- **Responsible conduct training:** connect AI-assisted research practice to scientific virtues, provenance fairness, and evidence-based revision.

## Quick Start

1. Read the collaboration agreement:

   ```sh
   sed -n '1,220p' MOU.md
   ```

2. Inspect the machine-readable policy:

   ```sh
   sed -n '1,220p' policies/principles.yaml
   sed -n '1,220p' policies/claim_states.yaml
   sed -n '1,220p' policies/enforcement.yaml
   ```

3. Review the operational checks:

   ```sh
   sed -n '1,220p' checks/pre_action.yaml
   sed -n '1,220p' checks/post_action.yaml
   ```

4. Run the current policy-substrate check:

   ```sh
   cargo run --manifest-path tools/claimwright/Cargo.toml -- check .
   ```

Expected result:

```text
ClaimWright check passed: policy substrate is present.
```

To try the executable publication gate from the repository root:

```sh
review_dir=$(mktemp -d)
cargo run --manifest-path tools/claimwright/Cargo.toml -- publication init-review \
  --artifact fixtures/publication/passing-artifact.txt \
  --release-scope "Local demonstration" --output "$review_dir/review.json"
cargo run --manifest-path tools/claimwright/Cargo.toml -- publication check \
  --artifact fixtures/publication/passing-artifact.txt \
  --review "$review_dir/review.json" --format json
```

The new review intentionally returns exit **1**, with unresolved review findings.
It must not be edited to `pass` without the underlying review. The checker
rejects its `pending integrity review` evidence marker and, unless the check is
documented as not applicable, its `not yet performed` similarity method in a
passing record. It still
accepts caller-supplied metadata and cannot generally recognize placeholder
evidence or prove that a reviewer performed the claimed work. A `pass` or an
`approval_state` of `approved` in its report is not final publication approval.
See
[publication gate consumers](docs/publication-gate-consumers.md) for commands,
supported inputs, exit statuses, and the validation boundary.

## First Workflow To Try

Start with the full path from private claim to public-safe artifact:

```sh
sed -n '1,220p' examples/full-path-public-safe-artifact/README.md
```

That document describes a manual workflow; it does not execute the full loop:

1. capture a private claim;
2. assign a claim state;
3. gather and review citations;
4. record confidence dimensions;
5. run adversarial review;
6. check stale or contradicted related claims;
7. choose a conservative, balanced, or expansive branch;
8. apply public/private and publication gates;
9. complete the academic-publication integrity review;
10. record final human approval.

## Repository Shape

| Path | Purpose |
|---|---|
| `MOU.md` | Human-readable collaboration memorandum |
| `policies/` | Machine-readable principles, enforcement defaults, and claim states |
| `roles/` | Agent role cards and authority boundaries |
| `checks/` | Pre-action and post-action review checks |
| `schemas/` | Draft schemas for claims, citations, and publication-integrity review records |
| `sources/` | Source notes grounding policy concepts |
| `tools/claimwright/` | Rust CLI for substrate checks and offline publication review |
| `examples/` | Worked workflow examples |
| `roadmap/` | Implemented versus future capability |

## Enforcement Default

ClaimWright's policy specifies a mixed enforcement model; the current CLI does
not enforce every part of it:

- advisory for private exploratory work;
- soft gates for costly, long-running, durable, or capacity-threatening work;
- hard gates for public release, failed academic-publication integrity review, private-data exposure, fabricated or unverified citations, destructive irreversible actions, and stale or contradicted claims.

The default is meant to support serious work without turning every action into ceremony. Enforcement should become stricter as work approaches public release or reputational risk increases.

## Scientific Virtues

ClaimWright treats scientific virtues as operational constraints, not decorative values. The current policy is grounded in Robert T. Pennock's Scientific Virtues Project and _An Instinct for Truth_.

See:

- `sources/pennock-scientific-virtues.md`
- `policies/principles.yaml`
- `checks/pre_action.yaml`
- `checks/post_action.yaml`

## License

ClaimWright is licensed under the Apache License, Version 2.0. See `LICENSE`.

Copyright 2026 ClaimWright contributors.

## Current Status

ClaimWright is an initial framework, not a complete enforcement engine.

Implemented now:

- MOU;
- policy files;
- role cards;
- pre-action and post-action checks;
- draft schemas;
- source grounding notes;
- Rust substrate and selected decision-challenge fixture checks;
- executable publication review, artifact/policy binding and similarity-candidate checks;
- versioned destination profiles and consumer fixtures;
- a documented, manual public-safe artifact workflow.

Planned next:

- schema validation for claim and citation records;
- branch-comparison templates;
- stale-claim scanner interfaces;
- citation-library integration;
- configurable enforcement engine;
- cost and assistant-availability estimation;
- knowledge graph overlay for claims, citations, principles, and review states.
