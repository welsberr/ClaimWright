use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Write};
use std::path::Path;

/// Create a new output atomically with respect to an existing final pathname.
/// This is overwrite protection, not a complete filesystem security boundary.
pub fn write_new(path: &Path, data: &[u8], kind: &str) -> Result<(), String> {
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|e| {
            if e.kind() == ErrorKind::AlreadyExists {
                format!("refusing to overwrite existing {kind}: {}", path.display())
            } else {
                format!("cannot write {kind}: {e}")
            }
        })?;
    file.write_all(data)
        .map_err(|e| format!("cannot write {kind}: {e}"))
}

/// The explicit init-review override may replace a review but never an input.
pub fn write_review_force(path: &Path, data: &[u8], inputs: &[&Path]) -> Result<(), String> {
    if fs::symlink_metadata(path).is_ok_and(|m| m.file_type().is_symlink()) {
        return Err("refusing to overwrite a review through a symlink".into());
    }
    for input in inputs {
        if same_existing_file(path, input) {
            return Err(format!("refusing to overwrite input: {}", input.display()));
        }
    }
    fs::write(path, data).map_err(|e| format!("cannot write review: {e}"))
}

fn same_existing_file(left: &Path, right: &Path) -> bool {
    let (Ok(a), Ok(b)) = (fs::metadata(left), fs::metadata(right)) else {
        return false;
    };
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        a.dev() == b.dev() && a.ino() == b.ino()
    }
    #[cfg(not(unix))]
    {
        let _ = (a, b);
        fs::canonicalize(left).ok() == fs::canonicalize(right).ok()
    }
}
