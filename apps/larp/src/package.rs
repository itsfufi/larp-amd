//! A look at the title's folder before the title starts.
//!
//! The retail build mounts `appdata0.rpf` from the folder of its executable (the console's `G:`)
//! first thing at System Init. When that archive is not there (missing, renamed by a browser to
//! `appdata0 (1).rpf`, or the executable sits a folder above the archives), the title stops at
//! `+0x2237178` within a second, an `int3` that ends the run with exit -2147483645 and says
//! nothing about the cause (larp-amd issue 1024; `docs/troubleshooting-and-crashes.md`, section 3).
//! Here the run stops before that with a message that names the folder and what is wrong.
//!
//! `LARP_NO_PACKAGE_CHECK=1` skips the check.

use std::path::{Path, PathBuf};

/// The archive the retail build mounts first.
pub const FIRST_ARCHIVE: &str = "appdata0.rpf";

/// What is wrong with the title's folder.
#[derive(Debug, PartialEq, Eq)]
pub enum Problem {
    /// No usable `appdata0.rpf` beside the executable. `near` holds files that look like it under
    /// another name, or the archive one folder further down.
    MissingArchive { near: Vec<PathBuf> },
    /// `appdata0.rpf` is there but empty (a download that never finished).
    EmptyArchive,
}

/// Checks `title_dir`, the folder of the title's executable.
pub fn check(title_dir: &Path) -> Option<Problem> {
    match std::fs::metadata(title_dir.join(FIRST_ARCHIVE)) {
        Ok(meta) if meta.is_file() && meta.len() == 0 => return Some(Problem::EmptyArchive),
        Ok(meta) if meta.is_file() => return None,
        _ => {}
    }
    let mut near = Vec::new();
    if let Ok(entries) = std::fs::read_dir(title_dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().to_ascii_lowercase();
            let is_dir = entry.file_type().is_ok_and(|t| t.is_dir());
            if is_dir {
                // The executable a folder above the archives.
                let inner = path.join(FIRST_ARCHIVE);
                if inner.is_file() {
                    near.push(inner);
                }
            } else if looks_like_first_archive(&name) {
                near.push(path);
            }
        }
    }
    near.sort();
    Some(Problem::MissingArchive { near })
}

/// `appdata0 (1).rpf`, `appdata0.rpf.part`, `appdata0.rpf.crdownload`, `appdata0 - copy.rpf`, ...
fn looks_like_first_archive(lower_name: &str) -> bool {
    lower_name != FIRST_ARCHIVE && lower_name.starts_with("appdata0") && lower_name.contains(".rpf")
}

/// The message the run stops with.
pub fn explain(title_dir: &Path, problem: &Problem) -> String {
    let dir = title_dir.display();
    let mut text = match problem {
        Problem::EmptyArchive => format!(
            "{FIRST_ARCHIVE} in {dir} is empty (0 bytes): the download or copy did not finish. \
             Copy it again or recheck the files."
        ),
        Problem::MissingArchive { near } if near.is_empty() => format!(
            "{FIRST_ARCHIVE} is not in {dir}, the folder of the game's executable. \
             The game stops within a second without it (exit -2147483645). \
             Point larp at the folder that holds the executable together with the .rpf archives."
        ),
        Problem::MissingArchive { near } => {
            let mut text = format!(
                "{FIRST_ARCHIVE} is not in {dir}, the folder of the game's executable. \
                 The game stops within a second without it (exit -2147483645). Found instead:"
            );
            for path in near {
                text.push_str(&format!("\n  {}", path.display()));
            }
            text.push_str(
                "\nRename the file to appdata0.rpf, or keep the executable in the same folder \
                 as appdata0.rpf and the other .rpf archives.",
            );
            text
        }
    };
    text.push_str("\n(LARP_NO_PACKAGE_CHECK=1 starts anyway.)");
    text
}

/// Whether the check is switched off.
pub fn skipped() -> bool {
    std::env::var("LARP_NO_PACKAGE_CHECK").is_ok_and(|v| v.trim() == "1")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("larp-package-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn archive_beside_the_executable_passes() {
        let dir = folder("ok");
        std::fs::write(dir.join("appdata0.rpf"), b"RPF").unwrap();
        assert_eq!(check(&dir), None);
    }

    #[test]
    fn empty_archive_is_reported() {
        let dir = folder("empty");
        std::fs::write(dir.join("appdata0.rpf"), b"").unwrap();
        assert_eq!(check(&dir), Some(Problem::EmptyArchive));
    }

    #[test]
    fn renamed_and_nested_archives_are_named() {
        let dir = folder("near");
        std::fs::write(dir.join("appdata0 (1).rpf"), b"RPF").unwrap();
        std::fs::write(dir.join("appdata1.rpf"), b"RPF").unwrap();
        std::fs::create_dir_all(dir.join("Game")).unwrap();
        std::fs::write(dir.join("Game").join("appdata0.rpf"), b"RPF").unwrap();
        let Some(Problem::MissingArchive { near }) = check(&dir) else {
            panic!("expected a missing archive");
        };
        assert_eq!(
            near,
            vec![
                dir.join("Game").join("appdata0.rpf"),
                dir.join("appdata0 (1).rpf")
            ]
        );
        assert!(explain(&dir, &Problem::MissingArchive { near }).contains("appdata0 (1).rpf"));
    }

    #[test]
    fn nothing_near_still_reports_missing() {
        let dir = folder("none");
        assert_eq!(
            check(&dir),
            Some(Problem::MissingArchive { near: Vec::new() })
        );
    }
}
