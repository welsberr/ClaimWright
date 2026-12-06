use serde::{Deserialize, Serialize};
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct CandidateSummary {
    pub source_id: String,
    pub artifact_location: String,
    pub overlap_kind: String,
    pub materiality: String,
    pub disposition: String,
}
#[allow(dead_code)]
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SimilarityReport {
    pub schema_version: String,
    pub artifact_sha256: String,
    pub method: String,
    pub tool_version: String,
    pub corpus: String,
    pub corpus_limitations: Vec<String>,
    pub candidates: Vec<Candidate>,
}
#[allow(dead_code)]
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Candidate {
    pub source_id: String,
    pub artifact_location: String,
    pub source_location: Option<String>,
    pub overlap_kind: String,
    pub score: Option<f64>,
    pub score_semantics: Option<String>,
    pub excerpt: Option<String>,
    pub excerpt_hash: Option<String>,
    pub materiality: String,
    pub disposition: String,
    pub disposition_rationale: Option<String>,
}
pub fn load(path: &std::path::Path, artifact_hash: &str) -> Result<SimilarityReport, String> {
    let text =
        std::fs::read_to_string(path).map_err(|e| format!("cannot read similarity report: {e}"))?;
    let r: SimilarityReport =
        serde_json::from_str(&text).map_err(|e| format!("invalid similarity report: {e}"))?;
    if r.schema_version != "claimwright.similarity_candidate_report.v1" {
        return Err("publication.similarity.schema_version: unsupported report version".into());
    }
    if !r.artifact_sha256.eq_ignore_ascii_case(artifact_hash) {
        return Err(
            "publication.similarity.artifact_hash_mismatch: report does not match artifact".into(),
        );
    }
    if r.method.trim().is_empty() || r.corpus.trim().is_empty() || r.corpus_limitations.is_empty() {
        return Err("publication.similarity.limitations_missing: method, corpus, and limitations are required".into());
    }
    for c in &r.candidates {
        if c.source_id.trim().is_empty()
            || c.artifact_location.trim().is_empty()
            || !["material", "not_material", "unknown"].contains(&c.materiality.as_str())
            || c.disposition.trim().is_empty()
        {
            return Err("publication.similarity.invalid_candidate: source, location, materiality and disposition are required".into());
        }
        if !["pending", "unresolved"].contains(&c.disposition.as_str())
            && c.disposition_rationale
                .as_deref()
                .unwrap_or("")
                .trim()
                .is_empty()
        {
            return Err("publication.similarity.disposition_missing: classified candidates require a rationale".into());
        }
        if c.excerpt.as_ref().is_some_and(|e| e.len() > 1000) {
            return Err(
                "publication.similarity.evidence_too_long: excerpt exceeds 1000 characters".into(),
            );
        }
    }
    Ok(r)
}
pub fn summaries(r: &SimilarityReport) -> Vec<CandidateSummary> {
    r.candidates
        .iter()
        .map(|c| CandidateSummary {
            source_id: c.source_id.clone(),
            artifact_location: c.artifact_location.clone(),
            overlap_kind: c.overlap_kind.clone(),
            materiality: c.materiality.clone(),
            disposition: c.disposition.clone(),
        })
        .collect()
}

pub fn generate(
    artifact: &std::path::Path,
    corpus: &std::path::Path,
    output: &std::path::Path,
    ngram: usize,
    threshold: f64,
) -> Result<(), String> {
    if ngram == 0 || !threshold.is_finite() || !(0.0..=1.0).contains(&threshold) {
        return Err("invalid similarity parameters".into());
    }
    // Scan and hash the same snapshot; a second read could bind the report to
    // different bytes if the input changes while the corpus is being scanned.
    let bytes = std::fs::read(artifact).map_err(|e| format!("cannot read artifact text: {e}"))?;
    let text =
        std::str::from_utf8(&bytes).map_err(|e| format!("cannot read artifact text: {e}"))?;
    let words: Vec<String> = normalize(text)
        .split_whitespace()
        .map(str::to_string)
        .collect();
    let mut candidates = Vec::new();
    for entry in std::fs::read_dir(corpus).map_err(|e| format!("cannot read corpus: {e}"))? {
        let p = entry
            .map_err(|e| format!("cannot read corpus entry: {e}"))?
            .path();
        if !p.is_file() {
            continue;
        }
        let n = normalize(
            &std::fs::read_to_string(&p)
                .map_err(|e| format!("cannot read corpus entry {}: {e}", p.display()))?,
        );
        let source_words: Vec<&str> = n.split_whitespace().collect();
        for (i, window) in words.windows(ngram).enumerate() {
            let phrase = window.join(" ");
            if source_words.windows(ngram).any(|candidate| {
                candidate
                    .iter()
                    .copied()
                    .eq(window.iter().map(String::as_str))
            }) {
                candidates.push(Candidate {
                    source_id: p.display().to_string(),
                    artifact_location: format!("token:{i}-{}", i + ngram),
                    source_location: None,
                    overlap_kind: "exact".into(),
                    score: None,
                    score_semantics: None,
                    excerpt: Some(phrase),
                    excerpt_hash: None,
                    materiality: "unknown".into(),
                    disposition: "unresolved".into(),
                    disposition_rationale: None,
                });
                break;
            }
        }
        if !candidates
            .iter()
            .any(|c: &Candidate| c.source_id == p.display().to_string())
        {
            let a: std::collections::HashSet<String> = words.iter().cloned().collect();
            let b: std::collections::HashSet<String> =
                n.split_whitespace().map(str::to_string).collect();
            let j = a.intersection(&b).count() as f64 / a.union(&b).count().max(1) as f64;
            if j >= threshold {
                candidates.push(Candidate {
                    source_id: p.display().to_string(),
                    artifact_location: "byte:0-0".into(),
                    source_location: None,
                    overlap_kind: "near_exact".into(),
                    score: Some(j),
                    score_semantics: Some(format!("token Jaccard threshold {threshold}")),
                    excerpt: None,
                    excerpt_hash: None,
                    materiality: "unknown".into(),
                    disposition: "unresolved".into(),
                    disposition_rationale: None,
                });
            }
        }
    }
    let report = SimilarityReport {
        schema_version: "claimwright.similarity_candidate_report.v1".into(),
        artifact_sha256: super::hash::sha256_hex(&bytes),
        method: format!("offline exact token n-gram (size {ngram}); near-duplicate threshold {threshold}"),
        tool_version: env!("CARGO_PKG_VERSION").into(),
        corpus: corpus.display().to_string(),
        corpus_limitations: vec![
            "Local corpus only; quotation, references, and boilerplate remain visible candidates; threshold is discovery-only.".into(),
        ],
        candidates,
    };
    let body = format!(
        "{}\n",
        serde_json::to_string_pretty(&report).map_err(|e| e.to_string())?
    );
    super::output::write_new(output, body.as_bytes(), "report")?;
    Ok(())
}
fn normalize(input: &str) -> String {
    input
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}
