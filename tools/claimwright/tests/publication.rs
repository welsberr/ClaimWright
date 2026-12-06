use serde_json::{json, Value};
use std::{
    fs,
    path::PathBuf,
    process::{Command, Output},
    time::{SystemTime, UNIX_EPOCH},
};

struct Fixture {
    root: PathBuf,
    repo: PathBuf,
    review: Value,
}
impl Fixture {
    fn new() -> Self {
        let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let root = std::env::temp_dir().join(format!(
            "claimwright-publication-{}",
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&root).unwrap();
        let review = serde_json::from_slice(
            &fs::read(repo.join("fixtures/publication/passing-review.json")).unwrap(),
        )
        .unwrap();
        Self { root, repo, review }
    }
    fn run(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_claimwright"))
            .current_dir(&self.repo)
            .args(args)
            .output()
            .unwrap()
    }
    fn check(&self, extra: &[&str]) -> Output {
        let path = self.root.join("review.json");
        fs::write(&path, self.review.to_string()).unwrap();
        let mut args = vec![
            "publication",
            "check",
            "--artifact",
            "fixtures/publication/passing-artifact.txt",
            "--review",
            path.to_str().unwrap(),
            "--format",
            "json",
        ];
        args.extend_from_slice(extra);
        self.run(&args)
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}
fn report(output: &Output) -> Value {
    serde_json::from_slice(&output.stdout).expect(&String::from_utf8_lossy(&output.stderr))
}

#[test]
fn pass_and_deny_remain_distinct() {
    let mut f = Fixture::new();
    let out = f.check(&[]);
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(report(&out)["overall_decision"], "pass");
    f.review["decision"] = json!("deny");
    let out = f.check(&[]);
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(report(&out)["overall_decision"], "deny");
    assert_eq!(report(&out)["approval_state"], "pending");
}

#[test]
fn initialized_pending_markers_cannot_be_misrepresented_as_completed_review() {
    let mut f = Fixture::new();
    let evidence = f.review["checks"][0]["evidence"].clone();
    f.review["checks"][0]["evidence"] = json!([" pending integrity review "]);
    let out = f.check(&[]);
    assert_eq!(out.status.code(), Some(1));
    assert!(report(&out)["findings"]
        .as_array()
        .unwrap()
        .iter()
        .any(|x| x["reason_code"] == "publication.review.pending_template_evidence"));
    f.review["checks"][0]["evidence"] = evidence;
    let method = f.review["similarity_review"]["method"].clone();
    f.review["similarity_review"]["method"] = json!(" NOT YET PERFORMED ");
    let out = f.check(&[]);
    assert_eq!(out.status.code(), Some(1));
    assert!(report(&out)["findings"]
        .as_array()
        .unwrap()
        .iter()
        .any(|x| x["reason_code"] == "publication.similarity.pending_template_review"));
    f.review["similarity_review"]["method"] = method;
    assert_eq!(f.check(&[]).status.code(), Some(0));
    f.review["decision"] = json!("deny");
    f.review["checks"][0]["evidence"] = json!(["pending integrity review"]);
    let denied = f.check(&[]);
    assert_eq!(denied.status.code(), Some(1));
    assert_eq!(report(&denied)["overall_decision"], "deny");
}

#[test]
fn pending_final_publication_approval_is_distinct_from_integrity_review() {
    let mut f = Fixture::new();
    f.review["checks"][0]["limitations"] = json!(["No publication decision has been made."]);
    f.review["checks"][0]["corrective_actions"] = json!(["Complete human review before release."]);
    f.review["similarity_review"]["corpus_limitations"] =
        json!(["Similarity review is required before public release."]);
    assert_eq!(f.check(&[]).status.code(), Some(0));
    f.review["checks"][1]["status"] = json!("documented_not_applicable");
    f.review["checks"][1]["rationale"] = json!("Fixture-documented exception.");
    f.review["similarity_review"]["method"] = json!("not yet performed");
    assert_eq!(f.check(&[]).status.code(), Some(0));
}

#[test]
fn initialized_review_is_gated_and_not_overwritten() {
    let f = Fixture::new();
    let path = f.root.join("initialized.json");
    let args = [
        "publication",
        "init-review",
        "--artifact",
        "fixtures/publication/passing-artifact.txt",
        "--release-scope",
        "synthetic test",
        "--output",
        path.to_str().unwrap(),
    ];
    assert!(f.run(&args).status.success());
    assert_eq!(f.run(&args).status.code(), Some(2));
    let out = f.run(&[
        "publication",
        "check",
        "--artifact",
        "fixtures/publication/passing-artifact.txt",
        "--review",
        path.to_str().unwrap(),
        "--format",
        "json",
    ]);
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(report(&out)["overall_decision"], "hard_gate");
}

#[test]
fn report_outputs_never_replace_existing_files_or_inputs() {
    let f = Fixture::new();
    let artifact = f.root.join("artifact.txt");
    let original = fs::read(f.repo.join("fixtures/publication/passing-artifact.txt")).unwrap();
    fs::write(&artifact, &original).unwrap();
    let review = f.root.join("review.json");
    fs::write(&review, f.review.to_string()).unwrap();
    let output = f.root.join("report.json");
    fs::write(&output, b"existing report").unwrap();
    for target in [&artifact, &review, &output] {
        let before = fs::read(target).unwrap();
        let out = f.run(&[
            "publication",
            "check",
            "--artifact",
            artifact.to_str().unwrap(),
            "--review",
            review.to_str().unwrap(),
            "--output",
            target.to_str().unwrap(),
        ]);
        assert_eq!(
            out.status.code(),
            Some(2),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert!(String::from_utf8_lossy(&out.stderr).contains("refusing to overwrite"));
        assert_eq!(fs::read(target).unwrap(), before);
    }
    let corpus = f.root.join("corpus");
    fs::create_dir(&corpus).unwrap();
    fs::write(corpus.join("source.txt"), b"some synthetic comparison text").unwrap();
    let out = f.run(&[
        "publication",
        "similarity",
        "generate",
        "--artifact",
        artifact.to_str().unwrap(),
        "--comparison-corpus",
        corpus.to_str().unwrap(),
        "--output",
        artifact.to_str().unwrap(),
    ]);
    assert_eq!(out.status.code(), Some(2));
    assert_eq!(fs::read(&artifact).unwrap(), original);
    let fresh = f.root.join("new-report.json");
    assert_eq!(
        f.check(&["--output", fresh.to_str().unwrap()])
            .status
            .code(),
        Some(0)
    );
    assert!(fresh.is_file());
}

#[test]
fn force_initialization_may_replace_a_review_but_not_the_artifact() {
    let f = Fixture::new();
    let artifact = f.root.join("artifact.txt");
    let original = fs::read(f.repo.join("fixtures/publication/passing-artifact.txt")).unwrap();
    fs::write(&artifact, &original).unwrap();
    let out = f.run(&[
        "publication",
        "init-review",
        "--artifact",
        artifact.to_str().unwrap(),
        "--release-scope",
        "fixture",
        "--output",
        artifact.to_str().unwrap(),
        "--force",
    ]);
    assert_eq!(out.status.code(), Some(2));
    assert_eq!(fs::read(&artifact).unwrap(), original);
    let similarity = f.root.join("similarity.json");
    let original_similarity =
        fs::read(f.repo.join("fixtures/publication/similarity-pass.json")).unwrap();
    fs::write(&similarity, &original_similarity).unwrap();
    let out = f.run(&[
        "publication",
        "init-review",
        "--artifact",
        artifact.to_str().unwrap(),
        "--release-scope",
        "fixture",
        "--similarity-report",
        similarity.to_str().unwrap(),
        "--output",
        similarity.to_str().unwrap(),
        "--force",
    ]);
    assert_eq!(out.status.code(), Some(2));
    assert_eq!(fs::read(&similarity).unwrap(), original_similarity);
    #[cfg(unix)]
    {
        let alias = f.root.join("artifact-hardlink");
        fs::hard_link(&artifact, &alias).unwrap();
        let out = f.run(&[
            "publication",
            "init-review",
            "--artifact",
            artifact.to_str().unwrap(),
            "--release-scope",
            "fixture",
            "--output",
            alias.to_str().unwrap(),
            "--force",
        ]);
        assert_eq!(out.status.code(), Some(2));
        assert_eq!(fs::read(&artifact).unwrap(), original);
        let link = f.root.join("artifact-link");
        std::os::unix::fs::symlink(&artifact, &link).unwrap();
        let out = f.run(&[
            "publication",
            "init-review",
            "--artifact",
            artifact.to_str().unwrap(),
            "--release-scope",
            "fixture",
            "--output",
            link.to_str().unwrap(),
            "--force",
        ]);
        assert_eq!(out.status.code(), Some(2));
        assert_eq!(fs::read(&artifact).unwrap(), original);
    }
    let review = f.root.join("initialized.json");
    fs::write(&review, "old review").unwrap();
    let out = f.run(&[
        "publication",
        "init-review",
        "--artifact",
        artifact.to_str().unwrap(),
        "--release-scope",
        "fixture",
        "--output",
        review.to_str().unwrap(),
        "--force",
    ]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let new_review: Value = serde_json::from_slice(&fs::read(review).unwrap()).unwrap();
    assert_eq!(new_review["decision"], "hard_gate");
}

#[test]
fn destination_binding_gates_without_weakening_deny() {
    let mut f = Fixture::new();
    let profile = f.root.join("destination.yaml");
    fs::write(
        &profile,
        "schema_version: claimwright.destination_policy.v1\ndestination: example-journal\npolicy_version: v1\nrequire_ai_disclosure: true\n",
    )
    .unwrap();
    let extra = ["--destination-policy", profile.to_str().unwrap()];
    let out = f.check(&extra);
    assert_eq!(out.status.code(), Some(1));
    let r = report(&out);
    assert_eq!(r["approval_state"], "pending");
    assert!(r["findings"]
        .as_array()
        .unwrap()
        .iter()
        .any(|x| x["reason_code"] == "publication.destination.name_mismatch"));
    assert!(!r["required_actions"].as_array().unwrap().is_empty());
    f.review["destination"] = json!("example-journal");
    f.review["destination_policy_version"] = json!("v1");
    f.review["ai_use"] = json!({"used":true,"disclosure":"Synthetic disclosure for a fixture."});
    assert_eq!(f.check(&extra).status.code(), Some(0));
    f.review["decision"] = json!("deny");
    assert_eq!(report(&f.check(&extra))["overall_decision"], "deny");
    fs::write(
        &profile,
        "schema_version: claimwright.destination_policy.v1\ndestination: example-journal\npolicy_version: v1\nrequire_ai_disclosure: ture\n",
    )
    .unwrap();
    assert_eq!(f.check(&extra).status.code(), Some(2));
}

#[test]
fn unknown_similarity_requires_review_and_init_preserves_candidate() {
    let f = Fixture::new();
    let mut similarity: Value = serde_json::from_slice(
        &fs::read(f.repo.join("fixtures/publication/similarity-pass.json")).unwrap(),
    )
    .unwrap();
    similarity["candidates"][0]["materiality"] = json!("unknown");
    similarity["candidates"][0]["disposition"] = json!("unresolved");
    let path = f.root.join("similarity.json");
    fs::write(&path, similarity.to_string()).unwrap();
    let out = f.check(&["--similarity-report", path.to_str().unwrap()]);
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(report(&out)["approval_state"], "pending");
    let initialized = f.root.join("initialized.json");
    let out = f.run(&[
        "publication",
        "init-review",
        "--artifact",
        "fixtures/publication/passing-artifact.txt",
        "--release-scope",
        "fixture",
        "--output",
        initialized.to_str().unwrap(),
        "--similarity-report",
        path.to_str().unwrap(),
    ]);
    assert!(out.status.success());
    let record: Value = serde_json::from_slice(&fs::read(initialized).unwrap()).unwrap();
    assert_eq!(
        record["similarity_review"]["material_matches"][0]["disposition"],
        "pending"
    );
}

#[test]
fn malformed_inputs_and_io_have_distinct_exit_codes() {
    let mut f = Fixture::new();
    assert_eq!(f.check(&["--similarity-report"]).status.code(), Some(2));
    assert_eq!(f.check(&["--destination-policy"]).status.code(), Some(2));
    assert_eq!(
        f.check(&["--output", f.root.join("absent/out.json").to_str().unwrap()])
            .status
            .code(),
        Some(3)
    );
    let out = f.run(&[
        "publication",
        "check",
        "--artifact",
        "no-such-artifact",
        "--review",
        "no-such-review",
    ]);
    assert_eq!(out.status.code(), Some(3));
    f.review["artifact_sha256"] = json!("0".repeat(64));
    let out = f.check(&[]);
    assert_eq!(out.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&out.stderr).contains("hash_mismatch"));
}

#[test]
fn similarity_generation_rejects_bad_parameters_and_unreadable_corpus() {
    let f = Fixture::new();
    let corpus = f.root.join("corpus");
    fs::create_dir(&corpus).unwrap();
    fs::write(
        corpus.join("source.txt"),
        "A fixture artifact for publication integrity checking.\n",
    )
    .unwrap();
    let output = f.root.join("candidates.json");
    let base = [
        "publication",
        "similarity",
        "generate",
        "--artifact",
        "fixtures/publication/passing-artifact.txt",
        "--comparison-corpus",
        corpus.to_str().unwrap(),
        "--output",
        output.to_str().unwrap(),
    ];
    for (option, value) in [
        ("--ngram-size", "0"),
        ("--ngram-size", "oops"),
        ("--jaccard-threshold", "NaN"),
        ("--jaccard-threshold", "2"),
    ] {
        let mut args = base.to_vec();
        args.extend([option, value]);
        assert_eq!(f.run(&args).status.code(), Some(2));
    }
    assert!(f.run(&base).status.success());
    fs::write(corpus.join("binary.dat"), [255u8]).unwrap();
    assert_eq!(f.run(&base).status.code(), Some(3));
}

#[test]
fn nonempty_reviewer_and_real_calendar_timestamp_are_required() {
    let mut f = Fixture::new();
    f.review["reviewed_at"] = json!("2026-07-31T04:42:30-04:00");
    assert_eq!(f.check(&[]).status.code(), Some(0));
    f.review["reviewed_at"] = json!("2026-02-30T04:42:30Z");
    assert_eq!(f.check(&[]).status.code(), Some(2));
    f.review["reviewed_at"] = json!("2099-01-01T00:00:00Z");
    assert_eq!(f.check(&[]).status.code(), Some(2));
    f.review["reviewed_at"] = json!("2026-07-31T08:42:30Z");
    f.review["human_reviewer"] = json!("UNASSIGNED");
    assert_eq!(f.check(&[]).status.code(), Some(2));
}

#[test]
fn text_binding_and_non_text_artifacts_cannot_bypass_review() {
    let mut f = Fixture::new();
    f.review["artifact_text_sha256"] = json!("0".repeat(64));
    let out = f.check(&[]);
    assert_eq!(out.status.code(), Some(1));
    assert!(report(&out)["findings"]
        .as_array()
        .unwrap()
        .iter()
        .any(|x| x["reason_code"] == "publication.artifact.text_hash_mismatch"));
    let pdf = f.root.join("synthetic.pdf");
    fs::write(&pdf, "%PDF-synthetic fixture, not a real document").unwrap();
    let review = f.root.join("pdf-review.json");
    let out = f.run(&[
        "publication",
        "init-review",
        "--artifact",
        pdf.to_str().unwrap(),
        "--release-scope",
        "test",
        "--output",
        review.to_str().unwrap(),
    ]);
    assert!(out.status.success());
    let mut value: Value = serde_json::from_slice(&fs::read(&review).unwrap()).unwrap();
    value["decision"] = json!("pass");
    value["human_reviewer"] = json!("synthetic-reviewer");
    for check in value["checks"].as_array_mut().unwrap() {
        check["status"] = json!("pass");
    }
    fs::write(&review, value.to_string()).unwrap();
    let out = f.run(&[
        "publication",
        "check",
        "--artifact",
        pdf.to_str().unwrap(),
        "--review",
        review.to_str().unwrap(),
        "--format",
        "json",
    ]);
    assert_eq!(out.status.code(), Some(1));
    assert!(report(&out)["findings"]
        .as_array()
        .unwrap()
        .iter()
        .any(|x| x["reason_code"] == "publication.artifact.extracted_text_required"));
}

#[test]
fn unknown_review_and_destination_fields_are_rejected() {
    let mut f = Fixture::new();
    f.review["checks"][0]["unknown_field"] = json!(true);
    assert_eq!(f.check(&[]).status.code(), Some(2));
    f.review["checks"][0]
        .as_object_mut()
        .unwrap()
        .remove("unknown_field");
    let profile = f.root.join("policy.yaml");
    for extra in ["require_ai_dislosure: true", "destination: duplicate"] {
        fs::write(&profile,format!("schema_version: claimwright.destination_policy.v1\ndestination: example\npolicy_version: v1\n{extra}\n")).unwrap();
        assert_eq!(
            f.check(&["--destination-policy", profile.to_str().unwrap()])
                .status
                .code(),
            Some(2)
        );
    }
}

// Small valid PDFs, generated locally; no downloaded or confidential test content.
fn write_pdf(path: &std::path::Path, text: &str) {
    let stream = format!("BT /F1 12 Tf 72 720 Td ({text}) Tj ET\n");
    let objects = [
        "<< /Type /Catalog /Pages 2 0 R >>".to_string(),
        "<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_string(),
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Resources << /Font << /F1 5 0 R >> >> /Contents 4 0 R >>".to_string(),
        format!("<< /Length {} >>\nstream\n{stream}endstream", stream.len()),
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>".to_string(),
    ];
    let mut pdf = "%PDF-1.4\n".to_string();
    let mut offsets = vec![0];
    for (i, object) in objects.iter().enumerate() {
        offsets.push(pdf.len());
        pdf.push_str(&format!("{} 0 obj\n{object}\nendobj\n", i + 1));
    }
    let xref = pdf.len();
    pdf.push_str("xref\n0 6\n0000000000 65535 f \n");
    for offset in &offsets[1..] {
        pdf.push_str(&format!("{offset:010} 00000 n \n"));
    }
    pdf.push_str(&format!(
        "trailer\n<< /Size 6 /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n"
    ));
    fs::write(path, pdf).unwrap();
}

fn pdf_fixture(f: &mut Fixture) -> (PathBuf, PathBuf) {
    let pdf = f.root.join("reviewed document.pdf");
    let text = f.root.join("reviewed text.txt");
    let review = f.root.join("initialized-pdf.json");
    write_pdf(&pdf, "Synthetic PDF integrity test.");
    let output = Command::new("pdftotext")
        .arg("-layout")
        .arg(&pdf)
        .arg(&text)
        .output()
        .expect("PDF integration tests require Poppler pdftotext");
    assert!(output.status.success());
    assert!(fs::read_to_string(&text)
        .unwrap()
        .contains("Synthetic PDF integrity test."));
    let out = f.run(&[
        "publication",
        "init-review",
        "--artifact",
        pdf.to_str().unwrap(),
        "--extracted-text",
        text.to_str().unwrap(),
        "--release-scope",
        "synthetic PDF test",
        "--output",
        review.to_str().unwrap(),
    ]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    f.review = serde_json::from_slice(&fs::read(review).unwrap()).unwrap();
    assert!(f.review["artifact_text_sha256"].is_string());
    (pdf, text)
}

fn approve_fixture(f: &mut Fixture) {
    f.review["decision"] = json!("pass");
    f.review["human_reviewer"] = json!("synthetic-test-reviewer");
    for check in f.review["checks"].as_array_mut().unwrap() {
        check["status"] = json!("pass");
        check["evidence"] = json!(["Synthetic PDF fixture evidence"]);
        check["limitations"] = json!(["Fixture only; no real publication reviewed."]);
        check["corrective_actions"] = json!([]);
    }
    f.review["similarity_review"]["method"] = json!("Synthetic PDF fixture review");
    f.review["similarity_review"]["corpus_limitations"] = json!(["Fixture only."]);
}

fn check_pdf(f: &Fixture, pdf: &std::path::Path, text: &std::path::Path, extra: &[&str]) -> Output {
    // Last --artifact wins in this helper; the production invocation has one.
    let mut args = vec![
        "--artifact",
        pdf.to_str().unwrap(),
        "--extracted-text",
        text.to_str().unwrap(),
    ];
    args.extend_from_slice(extra);
    f.check(&args)
}

#[test]
fn verified_pdf_text_binds_both_hashes_and_preserves_review_decisions() {
    let mut f = Fixture::new();
    let (pdf, text) = pdf_fixture(&mut f);
    assert_eq!(check_pdf(&f, &pdf, &text, &[]).status.code(), Some(1));
    approve_fixture(&mut f);
    let out = check_pdf(&f, &pdf, &text, &[]);
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let r = report(&out);
    assert_eq!(r["artifact_sha256"], f.review["artifact_sha256"]);
    assert_eq!(r["artifact_text_sha256"], f.review["artifact_text_sha256"]);
    assert_eq!(r["pdf_text_extraction"]["reviewed_text_matches"], true);
    assert!(r["pdf_text_extraction"]["version"]
        .as_str()
        .unwrap()
        .contains("pdftotext"));
    f.review["decision"] = json!("deny");
    assert_eq!(
        report(&check_pdf(&f, &pdf, &text, &[]))["overall_decision"],
        "deny"
    );
}

#[test]
fn pdf_extraction_cannot_substitute_unbound_or_altered_text() {
    let mut f = Fixture::new();
    let (pdf, text) = pdf_fixture(&mut f);
    approve_fixture(&mut f);
    let original = f.review.clone();
    for hash in [Value::Null, json!("0".repeat(64))] {
        f.review["artifact_text_sha256"] = hash;
        let out = check_pdf(&f, &pdf, &text, &[]);
        assert_eq!(out.status.code(), Some(1));
        assert!(report(&out)["findings"]
            .as_array()
            .unwrap()
            .iter()
            .any(|x| {
                x["reason_code"] == "publication.artifact.reviewed_text_hash_required"
                    || x["reason_code"] == "publication.artifact.text_hash_mismatch"
            }));
    }
    f.review = original;
    fs::write(&text, "Unrelated reviewed text\n").unwrap();
    let out = check_pdf(&f, &pdf, &text, &[]);
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("extraction_mismatch"));
    fs::write(&text, [255u8]).unwrap();
    assert_eq!(check_pdf(&f, &pdf, &text, &[]).status.code(), Some(1));
    fs::write(&text, " \n\x0c").unwrap();
    assert_eq!(check_pdf(&f, &pdf, &text, &[]).status.code(), Some(1));
    fs::remove_file(&text).unwrap();
    assert_eq!(check_pdf(&f, &pdf, &text, &[]).status.code(), Some(3));
}

#[test]
fn pdf_extraction_cannot_clear_stale_pdf_or_invalid_documents() {
    let mut f = Fixture::new();
    let (pdf, text) = pdf_fixture(&mut f);
    approve_fixture(&mut f);
    let mut bytes = fs::read(&pdf).unwrap();
    bytes.extend_from_slice(b"\n% changed artifact\n");
    fs::write(&pdf, bytes).unwrap();
    let out = check_pdf(&f, &pdf, &text, &[]);
    assert_eq!(out.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&out.stderr).contains("hash_mismatch"));
    fs::write(&pdf, "%PDF-broken").unwrap();
    let out = check_pdf(&f, &pdf, &text, &[]);
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("pdf_extraction_failed"));
    write_pdf(&pdf, "");
    assert_eq!(check_pdf(&f, &pdf, &text, &[]).status.code(), Some(1));
    let out = f.check(&["--extracted-text", text.to_str().unwrap()]);
    assert_eq!(out.status.code(), Some(2)); // Text artifacts cannot use this option.
    assert_eq!(f.check(&["--extracted-text"]).status.code(), Some(2));
}

#[test]
fn verified_pdf_still_gates_unresolved_similarity() {
    let mut f = Fixture::new();
    let (pdf, text) = pdf_fixture(&mut f);
    approve_fixture(&mut f);
    let mut similarity: Value = serde_json::from_slice(
        &fs::read(f.repo.join("fixtures/publication/similarity-pass.json")).unwrap(),
    )
    .unwrap();
    similarity["artifact_sha256"] = f.review["artifact_sha256"].clone();
    similarity["candidates"][0]["materiality"] = json!("unknown");
    similarity["candidates"][0]["disposition"] = json!("pending");
    let path = f.root.join("pdf-similarity.json");
    fs::write(&path, similarity.to_string()).unwrap();
    let out = check_pdf(
        &f,
        &pdf,
        &text,
        &["--similarity-report", path.to_str().unwrap()],
    );
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(report(&out)["overall_decision"], "hard_gate");
    assert!(report(&out)["findings"]
        .as_array()
        .unwrap()
        .iter()
        .any(|x| { x["reason_code"] == "publication.similarity.unresolved_match" }));
}

#[test]
fn missing_pdf_extractor_fails_closed() {
    let mut f = Fixture::new();
    let (pdf, text) = pdf_fixture(&mut f);
    approve_fixture(&mut f);
    let path = f.root.join("review.json");
    fs::write(&path, f.review.to_string()).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_claimwright"))
        .current_dir(&f.repo)
        .env("PATH", &f.root) // Empty of executables; does not change other tests.
        .args([
            "publication",
            "check",
            "--artifact",
            pdf.to_str().unwrap(),
            "--review",
            path.to_str().unwrap(),
            "--extracted-text",
            text.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(3));
    assert!(String::from_utf8_lossy(&out.stderr).contains("cannot run PDF extractor"));
}
