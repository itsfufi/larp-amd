use std::collections::HashMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Condvar, Mutex, OnceLock};

use anyhow::{Context, Result};

use crate::Converter;

/// Identifies one conversion result.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CacheKey(blake3::Hash);

impl CacheKey {
    pub fn new(converter: &dyn Converter, input: &[u8]) -> Self {
        let mut h = blake3::Hasher::new();
        h.update(converter.id().as_bytes());
        h.update(&[0]);
        h.update(&converter.version().to_le_bytes());
        h.update(input);
        CacheKey(h.finalize())
    }

    pub fn to_hex(&self) -> String {
        self.0.to_hex().to_string()
    }

    fn bytes(self) -> [u8; 32] {
        *self.0.as_bytes()
    }
}

/// Content-addressed store under the user's cache directory.
#[derive(Debug, Clone)]
pub struct Cache {
    root: PathBuf,
}

type Inflight = Mutex<HashMap<PathBuf, HashMap<[u8; 32], std::sync::Arc<(Mutex<bool>, Condvar)>>>>;

fn inflight() -> &'static Inflight {
    static INFLIGHT: OnceLock<Inflight> = OnceLock::new();
    INFLIGHT.get_or_init(|| Mutex::new(HashMap::new()))
}

impl Cache {
    /// Opens (creating) a cache at `root`. Refuses locations inside the repo.
    pub fn open(root: impl Into<PathBuf>) -> Result<Self> {
        let root = root.into();
        larp_core::ensure_outside_repo(&root)?;
        std::fs::create_dir_all(&root).with_context(|| format!("creating {}", root.display()))?;
        Ok(Cache { root })
    }

    pub fn path_for(&self, key: &CacheKey) -> PathBuf {
        let hex = key.to_hex();
        self.root.join(&hex[..2]).join(&hex[2..])
    }

    /// Returns the cached output for `input`, converting it first if needed.
    pub fn get_or_convert(&self, converter: &dyn Converter, input: &[u8]) -> Result<PathBuf> {
        let looking = larp_tracy::zone!("cache: look up");
        let key = CacheKey::new(converter, input);
        let path = self.path_for(&key);
        let found = path.is_file();
        drop(looking);
        if found {
            tracing::trace!(converter = converter.id(), key = %key.to_hex(), "cache: hit");
            return Ok(path);
        }

        let slot = {
            let mut all = inflight().lock().unwrap_or_else(|e| e.into_inner());
            let by_root = all.entry(self.root.clone()).or_default();
            by_root
                .entry(key.bytes())
                .or_insert_with(|| std::sync::Arc::new((Mutex::new(false), Condvar::new())))
                .clone()
        };
        let mut working = slot.0.lock().unwrap_or_else(|e| e.into_inner());
        while *working {
            if path.is_file() {
                return Ok(path.clone());
            }
            working = slot.1.wait(working).unwrap_or_else(|e| e.into_inner());
        }
        if path.is_file() {
            tracing::trace!(converter = converter.id(), key = %key.to_hex(), "cache: hit");
            return Ok(path.clone());
        }
        *working = true;
        drop(working);

        let result = (|| {
            let output = converter
                .convert(input)
                .with_context(|| format!("converter {} v{}", converter.id(), converter.version()))?;
            let _zone = larp_tracy::zone!("cache: write");
            let dir = path.parent().expect("hashed path has a parent");
            std::fs::create_dir_all(dir)?;
            // Write-then-rename so readers never see partial output.
            let tmp = tempfile_in(dir);
            let mut file = std::fs::OpenOptions::new().write(true).create_new(true).open(&tmp)?;
            let written = file.write_all(&output);
            drop(file);
            let published = written.and_then(|()| std::fs::rename(&tmp, &path));
            match published {
                Ok(()) => Ok(path.clone()),
                Err(_) if path.is_file() => {
                    let _ = std::fs::remove_file(&tmp);
                    Ok(path.clone())
                }
                Err(e) => {
                    let _ = std::fs::remove_file(&tmp);
                    Err(e.into())
                }
            }
        })();

        let mut all = inflight().lock().unwrap_or_else(|e| e.into_inner());
        if let Some(by_root) = all.get_mut(&self.root) {
            by_root.remove(&key.bytes());
            if by_root.is_empty() {
                all.remove(&self.root);
            }
        }
        drop(all);
        let mut working = slot.0.lock().unwrap_or_else(|e| e.into_inner());
        *working = false;
        slot.1.notify_all();
        drop(working);
        result
    }
}

fn tempfile_in(dir: &Path) -> PathBuf {
    use std::sync::atomic::{AtomicU64, Ordering};
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    dir.join(format!(".tmp-{}-{n}", std::process::id()))
}
