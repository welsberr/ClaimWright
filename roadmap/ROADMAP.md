# ClaimWright Roadmap

## Current Implementation and Priorities

The Rust CLI implements a substrate check and an offline publication-record
evaluator, including local similarity-candidate generation and PDF text
comparison in this checkout. It validates supplied record fields and bindings;
it does not establish that evidence is substantive, authenticate review, or
grant permission to publish. See [publication gate consumers](../docs/publication-gate-consumers.md)
for the supported commands and limits. The publication work packages are
partially implemented, not uniformly complete; the
[implementation plan](ACADEMIC_PUBLICATION_INTEGRITY_IMPLEMENTATION.md)
separates existing behavior from remaining work.

Priority follow-up is to address misleading or incomplete review evidence,
further harden output handling, and validate the gate against independently
reviewed artifacts. A synthetic fixture with `pending integrity review` evidence
and `not yet performed` as the similarity method formerly passed. The checker
now rejects those specific initialization markers in completed reviews and protects
existing output paths by default, but other placeholder evidence can still
satisfy the nonempty evidence check. The CLI's `approval_state` reflects its
evaluation of the supplied record, not an authenticated human release decision.
Rejecting a few placeholder phrases does not verify review quality.

## Top Priority: Policy Plugin Compatibility

ClaimWright should be usable as one policy framework among many for governed
memory layers such as GroundRecall. The integration target is not bespoke
GroundRecall code that embeds ClaimWright semantics everywhere. The target is a
bounded GroundRecall-owned policy-plugin contract that lets ClaimWright answer
standard decision questions about read, propose, promote, publish, federate,
adjudicate, redact, delete, cite, and act operations.

GroundRecall is the source of truth for that interface. ClaimWright should
conform to GroundRecall's `docs/policy-plugin-spec.md` rather than defining a
parallel plugin format.

Near-term ClaimWright work should therefore make its policy content easier to
consume through adapters:

- assign stable IDs and versions to principles, claim states, enforcement
  defaults, checklists, role cards, and publication gates;
- expose machine-readable findings with decision values compatible with
  `allow`, `require_review`, `soft_gate`, `hard_gate`, and `deny`;
- distinguish policy findings from permission grants;
- express obligations, required reviewers, redactions, confidence effects,
  release caps, and audit tags explicitly;
- document how ClaimWright findings compose with organization, project,
  federation, legal/privacy, and publication policies.

GroundRecall now has an authoritative policy-plugin specification, schema
version validation, an initial generic policy-plugin boundary, and a
ClaimWright directory adapter. ClaimWright should treat that as the first
compatibility target while staying independent enough to serve other systems.

ClaimWright may be packaged as one plugin or as a collection of additive
plugins, for example:

- claim-state policy;
- citation-review policy;
- publication-gate policy;
- adversarial-review policy;
- private/public-boundary policy.

The collaborative group and institutional policy modules, stable reason-code
families, role cards, compatibility fixtures, and implementation order are
specified in
[`INSTITUTIONAL_COLLABORATION.md`](INSTITUTIONAL_COLLABORATION.md). Its
cross-repository work-package authority is GroundRecall's
`docs/institutional-federation-implementation-roadmap.md`.

## Bounded Decision Challenge

The cross-repository meta-review rule and remaining work are specified in
[`BOUNDED_DECISION_CHALLENGE.md`](BOUNDED_DECISION_CHALLENGE.md). ClaimWright
owns the portable trigger, review-level, stop-reason, and artifact policy;
GroundRecall retains authority over its generic policy-plugin interface; and
each consuming repository owns which domain actions are substantial.

The policy is intentionally bounded: one pass per decision version,
at most three plausible decision-changing failure modes, explicit evidence and
cost budgets, no recursive challenge of the challenge, and no inference that a
completed review grants permission or proves correctness. This repository has
the schema, policy, fixture checks, and a conformance fixture. It does not yet
offer a general CLI planner or validator for arbitrary challenge records, and
those policy bounds are not automatically enforced across every consumer.

## Implemented In This Draft

- IF-00 GroundRecall policy-compatibility fixture covering the institutional
  federation action map, with schema/action/duplicate-ID validation in the
  checker.
- IF-02 collaborative policy module, contribution checks, and group/stewardship
  role cards for scope, provenance, negative-result, review, and continuity
  discipline.
- IF-04 prior-work review policy rule requiring a bounded review query and
  preservation of negative or inconclusive results.
- IF-05 least-disclosure federation-catalog rule with receiver-side release
  caps and protected-topic inference safeguards.
- Human-readable MOU.
- Machine-readable principles, claim states, and enforcement defaults.
- Pre-action and post-action checklists.
- Initial agent role cards.
- Draft claim and citation schemas.
- Pennock scientific virtues source note.
- Rust policy-substrate and selected decision-challenge fixture checks.
- Public-safe artifact workflow example.
- Academic-publication integrity policy, review-record schema, and
  implementation plan. See
  [`ACADEMIC_PUBLICATION_INTEGRITY_IMPLEMENTATION.md`](ACADEMIC_PUBLICATION_INTEGRITY_IMPLEMENTATION.md).
- Bounded decision-challenge schema, policy vocabulary, golden fixtures, and
  semantic checks of selected fixtures (DC0 and part of DC1). See
  [`BOUNDED_DECISION_CHALLENGE.md`](BOUNDED_DECISION_CHALLENGE.md).

## Near-Term Capability

- Add deeper source notes for VERITIES and scientific-virtues RCR training modules.
- Add structured records for negative results and cross-disciplinary bridges.
- Expand schema validation beyond the current hand-written record checks and
  decision-challenge fixture checks.
- Harden and extend the executable academic-publication integrity gate using
  the remaining work in
  [`ACADEMIC_PUBLICATION_INTEGRITY_IMPLEMENTATION.md`](ACADEMIC_PUBLICATION_INTEGRITY_IMPLEMENTATION.md).
- Add branch-comparison templates.
- Add stale-claim scanner interfaces for repositories and note stores.
- Add citation-library integration points for CiteGeist.
- Implement and test an assistant-facing Model Context Protocol (MCP) adapter
  against the plan below.
- Complete the remaining DC1 planner and arbitrary-record validation, and
  continue DC5 cross-repository conformance with versioned adapters. GroundRecall
  has an initial decision-challenge adapter and receipt tests; status of other
  consumers and rollout must be verified in their current repositories.

## Later Capability

- Knowledge graph overlay for principle, claim, citation, and review interactions.
- Configurable enforcement engine with advisory, soft-gate, and hard-gate modes.
- Cost and assistant-availability estimator, including parallel work burden.
- Rust tools for fast local scanning.
- Extend and validate integrations with GroundRecall, CiteGeist, SciSiteForge,
  Didactopus, doclift, Epistemap, GenieHive, and llm-learning workflows.
- Full private-claim-to-public-artifact reference implementation.

## MCP Adapter Roadmap

Goal:
Make ClaimWright available to MCP-capable assistants as a policy/checking
surface without letting the adapter silently approve publication, promotion, or
high-risk actions.

Initial tools:

- `claimwright.load_policy`: return active principles, enforcement defaults,
  role cards, and claim-state definitions for the current workspace;
- `claimwright.pre_action_check`: classify a proposed action and return
  advisory, soft-gate, or hard-gate findings with required evidence;
- `claimwright.post_action_check`: inspect a draft artifact or changed-file set
  for unsupported claims, unresolved citations, private/public boundary issues,
  and missing review state;
- `claimwright.review_claims`: map claims to evidence classes and proposed
  lifecycle states;
- `claimwright.publication_gate`: produce a publication-readiness report that
  remains advisory unless the caller has explicit configured authority.

Design constraints:

- MCP results are policy findings, not autonomous permission grants.
- The adapter must preserve which policy file, role card, checklist, and schema
  version produced each finding.
- Hard-gate findings must be explicit and machine-readable so client agents can
  stop or escalate.
- The adapter must not read private repositories or note stores unless they are
  explicitly placed in scope by the caller.
- Integrations with GroundRecall and CiteGeist should exchange reviewed claim,
  citation, and source-support state by stable IDs rather than copying private
  evidence text unnecessarily.

The following GroundRecall integration notes summarize the dated 2026-07-29
work-package records in [institutional collaboration](INSTITUTIONAL_COLLABORATION.md).
They are historical context, not a fresh verification of every current
GroundRecall runtime or deployment:

- IF-06 recorded policy
  coverage for subscription management, signed incremental exports, verified
  quarantine imports, and acknowledgement before cursor advancement.
- IF-07 recorded policy
  coverage for generalized review receipts, quorum and independence evaluation,
  dissent-preserving feedback, and signed feedback bundles.
- IF-08 recorded policy
  coverage for orphan stewardship reports, tenancy departure dry-runs, instance
  retirement dry-runs, and custody transfer release-broadening guards.
- IF-09 recorded policy
  coverage for release-capped orientation, impact, governance, and stewardship
  views with explicit-basis labels and activity-ranking suppression.
- IF-10 recorded policy
  coverage for deterministic signed release packs, license/attribution gates,
  redacted provenance, superseding pack links, and signed withdrawal notices.
- IF-11 recorded MCP coverage
  for prior work, catalog discovery, subscription status, impact reports,
  stewardship/orphan review, and no-write contribution proposal drafts.
- IF-12 recorded conformance
  evidence mapping for group knowledge propagation, silo reduction, duplicate
  effort avoidance, tenancy/host continuity, controlled release/withdrawal, and
  policy-governed assistant surfaces.
- IF-13 recorded policy-gated
  Python API helpers for durable institutional record writes and contribution
  transition receipt writes.
- IF-14 recorded custody-event
  policy preflight before append-only custody-event writes, while explicit
  role/authority validation remains follow-up work.

Acceptance criteria:

- versioned MCP schemas and fixture responses exist for each initial tool;
- local checker results and MCP checker results agree on representative
  workspaces;
- tests cover public/private boundary findings, unsupported-claim findings,
  unresolved-citation findings, and hard-gate escalation;
- documentation explains how ClaimWright MCP findings should be consumed by
  GroundRecall, CiteGeist, Didactopus, and publication workflows.
