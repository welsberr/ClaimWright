# Implications for the GroundRecall grounding experiments

The ClaimWright documentation review reinforces a distinction already exposed
by the MOSAN-inspired experiments: **a structured record can be internally
consistent while its underlying evidence is incomplete or wrong**. ClaimWright
accepted a synthetic passing record whose evidence still said review was
pending. Separately, the lineage candidate accepted a structured assertion
even when the supplied source text contradicted it. Those are different
implementations and tests; neither result establishes a general error rate.

The following implications are recommendations for ongoing work, not claims
that these safeguards are already integrated:

1. Treat ClaimWright results, GroundRecall policy findings, and the experimental
   lineage gate as *inputs to review*. A `pass`, `approved` field, valid hash,
   or structurally eligible intent does not authenticate a reviewer, prove
   source support, or grant authority to publish or promote memory.
2. Test source-to-assertion support separately from declared ancestry and
   citation eligibility. Include contradictory source text, wrong or missing
   annotations, inaccessible sources, and unresolved cases in independently
   reviewed evaluations. A candidate's ancestry-path IDs are not automatically
   supporting citations.
3. Keep the grounding metric's numerical probabilities, abstentions, missing
   outputs, and final gate decisions separate. Do not infer a probability from
   a categorical policy result or treat an undefined G as a neutral score.
   Measure both incorrect-answer reduction and the cost of withholding correct
   answers before considering adoption.
4. Keep the next human review bounded to decisions that can change the policy
   or interpretation. Preserve the six-case lineage review's uncertainty and
   disagreements; it reviews stipulated structure, not text entailment or
   real-world source independence. One reviewer cannot measure inter-rater
   agreement.
5. Preserve the local synthetic test boundary and use new, distinct output
   paths. ClaimWright now refuses existing destinations by default, but a
   validation workflow still writes output files and this protection is not a
   complete filesystem security boundary. Reviewers should distinguish a
   synthetic test receipt from permission to modify the live GroundRecall store
   or publish a result.

Before an adoption decision, the highest-value next evidence is a separate,
varied, independently adjudicated source-support set and a prospective
comparison of the full model-and-tool workflow, including coverage, errors,
calibration, costs, and abstentions. The existing two-case probe and authored
structural challenges are development evidence, not that evaluation.
