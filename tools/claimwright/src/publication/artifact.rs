use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct PdfTextExtraction {
    pub extractor: String,
    pub version: String,
    pub method: String,
    pub reviewed_text_matches: bool,
    pub limitations: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArtifactKind {
    Utf8Text,
    Pdf,
    Office,
    Image,
    Archive,
    Binary,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArtifactInfo {
    pub kind: ArtifactKind,
    pub sha256: String,
    pub text_sha256: Option<String>,
    pub pdf_text_extraction: Option<PdfTextExtraction>,
}

pub fn inspect(path: &Path, extracted_text: Option<&Path>) -> Result<ArtifactInfo, String> {
    let bytes = fs::read(path).map_err(|e| format!("cannot read artifact: {e}"))?;
    let kind = classify(path, &bytes);
    let mut text_sha256 = if matches!(kind, ArtifactKind::Utf8Text) {
        Some(super::hash::sha256_hex(&bytes))
    } else {
        None
    };
    let mut pdf_text_extraction = None;
    if let Some(text_path) = extracted_text {
        if kind != ArtifactKind::Pdf {
            return Err("--extracted-text is supported only for PDF artifacts".into());
        }
        let reviewed =
            fs::read(text_path).map_err(|e| format!("cannot read extracted text: {e}"))?;
        let text = std::str::from_utf8(&reviewed).map_err(|_| {
            "publication.artifact.invalid_extracted_text: expected UTF-8 text".to_string()
        })?;
        if text.trim().is_empty() {
            return Err("publication.artifact.empty_extracted_text: no reviewable text".into());
        }
        // Feed the same bytes we hash, not a second read of a possibly changed PDF.
        let (fresh, version) = extract_pdf(&bytes)?;
        if fresh != reviewed {
            return Err("publication.artifact.extraction_mismatch: fresh PDF extraction differs from the reviewed text file".into());
        }
        text_sha256 = Some(super::hash::sha256_hex(&reviewed));
        pdf_text_extraction = Some(PdfTextExtraction {
            extractor: "pdftotext (Poppler)".into(),
            version,
            method: "-layout -enc UTF-8 -eol unix; hashed PDF snapshot on stdin; exact byte comparison".into(),
            reviewed_text_matches: true,
            limitations: "Text extraction does not verify images, OCR coverage, reading order, or visual presentation. Rendered-artifact review remains required.".into(),
        });
    }
    Ok(ArtifactInfo {
        kind,
        sha256: super::hash::sha256_hex(&bytes),
        text_sha256,
        pdf_text_extraction,
    })
}

fn extract_pdf(bytes: &[u8]) -> Result<(Vec<u8>, String), String> {
    let version = Command::new("pdftotext")
        .arg("-v")
        .output()
        .map_err(|e| format!("cannot run PDF extractor (install Poppler pdftotext): {e}"))?;
    if !version.status.success() {
        return Err("cannot run PDF extractor: pdftotext version check failed".into());
    }
    let version = String::from_utf8_lossy(if version.stderr.is_empty() {
        &version.stdout
    } else {
        &version.stderr
    })
    .lines()
    .next()
    .unwrap_or("version unavailable")
    .to_string();
    let mut child = Command::new("pdftotext")
        .args(["-layout", "-enc", "UTF-8", "-eol", "unix", "-", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("cannot run PDF extractor: {e}"))?;
    let mut stdin = child.stdin.take().expect("piped stdin");
    let input = bytes.to_vec();
    // Drain output while writing input to avoid deadlock on PDFs with large text.
    let writer = std::thread::spawn(move || stdin.write_all(&input));
    let output = child.wait_with_output();
    let written = writer
        .join()
        .map_err(|_| "cannot write PDF extractor input")?;
    let output = output.map_err(|e| format!("cannot run PDF extractor: {e}"))?;
    if !output.status.success() {
        return Err(format!(
            "publication.artifact.pdf_extraction_failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    written.map_err(|e| format!("cannot write PDF extractor input: {e}"))?;
    Ok((output.stdout, version))
}

fn classify(path: &Path, bytes: &[u8]) -> ArtifactKind {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    if bytes.starts_with(b"%PDF-") || ext == "pdf" {
        return ArtifactKind::Pdf;
    }
    if ["doc", "docx", "odt", "rtf", "xls", "xlsx", "ppt", "pptx"].contains(&ext.as_str()) {
        return ArtifactKind::Office;
    }
    if ["png", "jpg", "jpeg", "gif", "webp", "tif", "tiff"].contains(&ext.as_str()) {
        return ArtifactKind::Image;
    }
    if ["zip", "tar", "gz", "bz2", "7z", "rar"].contains(&ext.as_str()) {
        return ArtifactKind::Archive;
    }
    if std::str::from_utf8(bytes).is_ok() {
        ArtifactKind::Utf8Text
    } else {
        ArtifactKind::Binary
    }
}

pub fn kind_name(kind: ArtifactKind) -> &'static str {
    match kind {
        ArtifactKind::Utf8Text => "utf8_text",
        ArtifactKind::Pdf => "pdf",
        ArtifactKind::Office => "office",
        ArtifactKind::Image => "image",
        ArtifactKind::Archive => "archive",
        ArtifactKind::Binary => "binary",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    #[test]
    fn text_gets_text_hash() {
        let p = std::env::temp_dir().join("claimwright-artifact.txt");
        fs::write(&p, b"abc").unwrap();
        let i = inspect(&p, None).unwrap();
        assert_eq!(i.kind, ArtifactKind::Utf8Text);
        assert!(i.text_sha256.is_some());
        let _ = fs::remove_file(p);
    }
}
