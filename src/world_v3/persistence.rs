//! Version-dispatched persistence plus durable atomic v3 file replacement.
//! Legacy snapshots remain on their exact historical model; no invented or
//! lossy conversion of old discrete locations/shared ledgers into v3 entities.
use super::*;
use std::{
    fs::{File, OpenOptions},
    io::{Read, Write},
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};
static FILE_SERIAL: AtomicU64 = AtomicU64::new(0);

pub enum CompatibleWorld {
    Legacy(Box<crate::World>),
    Spatial(Box<WorldV3>),
}
impl CompatibleWorld {
    pub fn version(&self) -> u32 {
        match self {
            Self::Legacy(w) => w.version(),
            Self::Spatial(w) => w.spatial_version(),
        }
    }
    pub fn to_json(&self) -> Result<Vec<u8>, V3Error> {
        match self {
            Self::Legacy(w) => w.to_json().map_err(|_| V3Error::BadSave),
            Self::Spatial(w) => w.to_json(),
        }
    }
}
#[derive(Deserialize)]
struct Header {
    version: u32,
}

/// Load a supported historical snapshot without changing its semantics. Old
/// v1/v2 validation replays its original model; v3 validates full state/hash.
/// This is compatibility routing, not conversion of old ledger/knowledge data.
pub fn load_compatible_json(bytes: &[u8]) -> Result<CompatibleWorld, V3Error> {
    if bytes.len() > MAX_SAVE_BYTES {
        return Err(V3Error::Capacity);
    }
    let h: Header = serde_json::from_slice(bytes).map_err(|_| V3Error::BadSave)?;
    match h.version {
        1 | 2 => crate::World::from_json(bytes)
            .map(|w| CompatibleWorld::Legacy(Box::new(w)))
            .map_err(|_| V3Error::BadSave),
        3..=17 => WorldV3::from_json(bytes).map(|w| CompatibleWorld::Spatial(Box::new(w))),
        _ => Err(V3Error::BadSave),
    }
}
fn read_bounded(path: &Path) -> std::io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    File::open(path)?
        .take(MAX_SAVE_BYTES as u64 + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() > MAX_SAVE_BYTES {
        return Err(std::io::Error::other("snapshot exceeds v3 size limit"));
    }
    Ok(bytes)
}
pub fn load_compatible_file(path: &Path) -> std::io::Result<CompatibleWorld> {
    load_compatible_json(&read_bounded(path)?)
        .map_err(|e| std::io::Error::other(format!("snapshot rejected: {e:?}")))
}
pub(super) fn create_temp(dir: &Path) -> std::io::Result<(PathBuf, File)> {
    // Unique same-filesystem sibling, with create_new so stale process files
    // or concurrent independent destinations never overwrite each other.
    for _ in 0..64 {
        let n = FILE_SERIAL.fetch_add(1, Ordering::Relaxed);
        let path = dir.join(format!(".originai-v3-{}-{n}.tmp", std::process::id()));
        match OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(f) => return Ok((path, f)),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        }
    }
    Err(std::io::Error::other("temporary save names exhausted"))
}
impl WorldV3 {
    /// Atomically replaces a snapshot: write same-filesystem temporary, flush,
    /// rename, sync parent directory. If directory sync fails after rename the
    /// replacement may already be visible. One writer per final destination.
    pub fn save_atomic(&self, path: &Path) -> std::io::Result<()> {
        self.save_atomic_hook(path, || ())
    }
    fn save_atomic_hook(&self, path: &Path, after_flush: impl FnOnce()) -> std::io::Result<()> {
        let bytes = self
            .to_json()
            .map_err(|e| std::io::Error::other(format!("snapshot rejected: {e:?}")))?;
        let dir = path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        let (tmp, mut file) = create_temp(dir)?;
        let result = (|| {
            file.write_all(&bytes)?;
            file.sync_all()?;
            after_flush();
            std::fs::rename(&tmp, path)?;
            File::open(dir)?.sync_all()
        })();
        if result.is_err() {
            let _ = std::fs::remove_file(&tmp);
        }
        result
    }
    pub fn load_atomic(path: &Path) -> std::io::Result<Self> {
        WorldV3::from_json(&read_bounded(path)?)
            .map_err(|e| std::io::Error::other(format!("snapshot rejected: {e:?}")))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::process::Command;

    #[test]
    fn exact_legacy_snapshots_and_version_routing() {
        for version in [1, 2] {
            let mut old = if version == 1 {
                crate::World::new(12345, crate::Scenario::FiveFounders)
            } else {
                crate::World::autonomous(12345, crate::Scenario::FiveFounders)
            };
            old.advance(13).unwrap();
            let raw = old.to_json().unwrap();
            let loaded = load_compatible_json(&raw).unwrap();
            assert_eq!(loaded.version(), version);
            assert_eq!(loaded.to_json().unwrap(), raw);
        }
        let w = WorldV3::canonical(42);
        let raw = w.to_json().unwrap();
        let parsed = load_compatible_json(&raw).unwrap();
        assert_eq!(parsed.version(), 3);
        assert_eq!(parsed.to_json().unwrap(), raw);
        assert!(load_compatible_json(br#"{"version":999}"#).is_err());
    }

    /// Invoked by the parent test in a separate process. In ordinary test
    /// execution this helper does not modify anything.
    #[test]
    fn interrupted_writer_helper() {
        let Some(path) = std::env::var_os("ORIGINAI_V3_INTERRUPTED_SAVE") else {
            return;
        };
        let mut w = WorldV3::canonical(41);
        w.advance(4, u32::MAX).unwrap();
        // Hard process exit after syncing the actual temporary, before rename.
        // No Rust destructors/cleanup run; a previous completed file survives.
        w.save_atomic_hook(Path::new(&path), || std::process::exit(73))
            .unwrap();
        panic!("interruption did not occur");
    }

    #[test]
    fn process_exit_before_rename_preserves_previous_snapshot() {
        let serial = FILE_SERIAL.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "originai-v3-save-test-{}-{serial}",
            std::process::id()
        ));
        std::fs::create_dir(&dir).unwrap();
        let path = dir.join("world.json");
        let mut w = WorldV3::canonical(41);
        w.advance(1, u32::MAX).unwrap();
        w.save_atomic(&path).unwrap();
        let expected = w.hash().unwrap();
        let status = Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "world_v3::persistence::tests::interrupted_writer_helper",
                "--nocapture",
            ])
            .env("ORIGINAI_V3_INTERRUPTED_SAVE", &path)
            .status()
            .unwrap();
        assert_eq!(status.code(), Some(73));
        assert_eq!(
            WorldV3::load_atomic(&path).unwrap().hash().unwrap(),
            expected
        );
        assert!(std::fs::read_dir(&dir).unwrap().any(|e| e
            .unwrap()
            .file_name()
            .to_string_lossy()
            .ends_with(".tmp")));
        w.advance(3, u32::MAX).unwrap();
        w.save_atomic(&path).unwrap();
        assert_eq!(
            WorldV3::load_atomic(&path).unwrap().hash().unwrap(),
            w.hash().unwrap()
        );
        std::fs::write(&path, b"{").unwrap();
        assert!(WorldV3::load_atomic(&path).is_err());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
