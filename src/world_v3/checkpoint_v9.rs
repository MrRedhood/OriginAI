//! Two-generation durable checkpoint stores for spatial versions 9/10 and dictionary format 11.
//! Caller owns a private directory; cooperating processes share an OS file
//! lock. Stale temp/lock filenames are harmless. Neither load nor save invents
//! a replacement world when all existing generations fail validation.
use super::*;
use sha2::{Digest, Sha256};
use std::{
    fmt,
    fs::{self, File, OpenOptions},
    io::{self, Read, Write},
    path::Path,
};
const MAGIC: [u8; 8] = *b"OAI9CK\0\x01";
const HEADER: usize = 16;
const TRAILER: usize = 40;
const LIMIT: usize = MAX_COMPACT_BYTES_V4 + HEADER + TRAILER;
const SLOT_NAMES: [&str; 2] = ["checkpoint-a.oai9c", "checkpoint-b.oai9c"];
const LOCK_NAME: &str = "checkpoint.lock";
#[derive(Clone, Copy)]
enum CheckpointCodec {
    Plain9,
    Plain10,
    Dictionary11,
    Spatial11Dictionary12,
    Spatial12Dictionary13,
    Spatial13Dictionary14,
    Spatial14Dictionary15,
    Spatial15Dictionary16,
    Spatial16Dictionary17,
    Spatial17Dictionary18,
    Spatial18Dictionary19,
    Spatial19Dictionary20,
    Spatial20Dictionary21,
}
#[derive(Clone, Copy)]
struct CheckpointFormat {
    version: u32,
    codec: CheckpointCodec,
    magic: [u8; 8],
    slots: [&'static str; 2],
}
const FORMAT9: CheckpointFormat = CheckpointFormat {
    version: 9,
    codec: CheckpointCodec::Plain9,
    magic: MAGIC,
    slots: SLOT_NAMES,
};
const FORMAT10: CheckpointFormat = CheckpointFormat {
    version: 10,
    codec: CheckpointCodec::Plain10,
    magic: *b"OAI10CK\x01",
    slots: ["checkpoint-a.oai10c", "checkpoint-b.oai10c"],
};
const FORMAT11_DICTIONARY: CheckpointFormat = CheckpointFormat {
    version: 10,
    codec: CheckpointCodec::Dictionary11,
    magic: *b"OAI11CK\x01",
    slots: ["checkpoint-a.oai11d", "checkpoint-b.oai11d"],
};
const FORMAT12_SPATIAL11: CheckpointFormat = CheckpointFormat {
    version: 11,
    codec: CheckpointCodec::Spatial11Dictionary12,
    magic: *b"OAI12CK\x01",
    slots: ["checkpoint-a.oai12d", "checkpoint-b.oai12d"],
};
const FORMAT13_SPATIAL12: CheckpointFormat = CheckpointFormat {
    version: 12,
    codec: CheckpointCodec::Spatial12Dictionary13,
    magic: *b"OAI13CK\x01",
    slots: ["checkpoint-a.oai13d", "checkpoint-b.oai13d"],
};
const FORMAT14_SPATIAL13: CheckpointFormat = CheckpointFormat {
    version: 13,
    codec: CheckpointCodec::Spatial13Dictionary14,
    magic: *b"OAI14CK\x01",
    slots: ["checkpoint-a.oai14d", "checkpoint-b.oai14d"],
};
const FORMAT15_SPATIAL14: CheckpointFormat = CheckpointFormat {
    version: 14,
    codec: CheckpointCodec::Spatial14Dictionary15,
    magic: *b"OAI15CK\x01",
    slots: ["checkpoint-a.oai15d", "checkpoint-b.oai15d"],
};
const FORMAT16_SPATIAL15: CheckpointFormat = CheckpointFormat {
    version: 15,
    codec: CheckpointCodec::Spatial15Dictionary16,
    magic: *b"OAI16CK\x01",
    slots: ["checkpoint-a.oai16d", "checkpoint-b.oai16d"],
};
const FORMAT17_SPATIAL16: CheckpointFormat = CheckpointFormat {
    version: 16,
    codec: CheckpointCodec::Spatial16Dictionary17,
    magic: *b"OAI17CK\x01",
    slots: ["checkpoint-a.oai17d", "checkpoint-b.oai17d"],
};
const FORMAT18_SPATIAL17: CheckpointFormat = CheckpointFormat {
    version: 17,
    codec: CheckpointCodec::Spatial17Dictionary18,
    magic: *b"OAI18CK\x01",
    slots: ["checkpoint-a.oai18d", "checkpoint-b.oai18d"],
};
const FORMAT19_SPATIAL18: CheckpointFormat = CheckpointFormat {
    version: 18,
    codec: CheckpointCodec::Spatial18Dictionary19,
    magic: *b"OAI19CK\x01",
    slots: ["checkpoint-a.oai19d", "checkpoint-b.oai19d"],
};
const FORMAT20_SPATIAL19: CheckpointFormat = CheckpointFormat {
    version: 19,
    codec: CheckpointCodec::Spatial19Dictionary20,
    magic: *b"OAI20CK\x01",
    slots: ["checkpoint-a.oai20d", "checkpoint-b.oai20d"],
};
const FORMAT21_SPATIAL20: CheckpointFormat = CheckpointFormat {
    version: 20,
    codec: CheckpointCodec::Spatial20Dictionary21,
    magic: *b"OAI21CK\x01",
    slots: ["checkpoint-a.oai21d", "checkpoint-b.oai21d"],
};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CheckpointInvalidV9 {
    UnsafeFile,
    Envelope,
    Checksum,
    Capacity,
    World,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CheckpointMetaV9 {
    pub generation: u64,
    pub state_hash: String,
    pub completed_day: u32,
    pub pending_days: u32,
    pub compact_bytes: u64,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CheckpointSlotV9 {
    Missing,
    Invalid(CheckpointInvalidV9),
    Valid(CheckpointMetaV9),
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CheckpointInspectionV9 {
    pub slots: [CheckpointSlotV9; 2],
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CheckpointSaveV9 {
    pub slot: u32,
    pub saved: CheckpointMetaV9,
    pub prior_generation: Option<u64>,
    pub before: CheckpointInspectionV9,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CheckpointLoadV9 {
    pub slot: u32,
    pub loaded: CheckpointMetaV9,
    pub inspection: CheckpointInspectionV9,
    pub invalid_peer: bool,
}
#[derive(Debug)]
pub enum CheckpointErrorV9 {
    Io(io::Error),
    Busy,
    UnsafePath,
    NoValidGeneration,
    ConflictingGenerations,
    Capacity,
    WrongVersion,
    BadWorld(V3Error),
    DurabilityUncertain {
        slot: u32,
        generation: u64,
        source: io::Error,
    },
}
impl fmt::Display for CheckpointErrorV9 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self{
        Self::Io(e)=>write!(f,"checkpoint I/O: {e}"),Self::Busy=>write!(f,"checkpoint store is busy"),
        Self::UnsafePath=>write!(f,"checkpoint path is not a regular file/directory"),
        Self::NoValidGeneration=>write!(f,"no validated checkpoint generation exists"),
        Self::ConflictingGenerations=>write!(f,"same-generation checkpoints disagree or changed unexpectedly"),
        Self::Capacity=>write!(f,"checkpoint exceeds bounded storage/generation capacity"),
        Self::WrongVersion=>write!(f,"checkpoint requires matching spatial version"),
        Self::BadWorld(e)=>write!(f,"authoritative world rejected: {e:?}"),
        Self::DurabilityUncertain{slot,generation,source}=>write!(f,"generation {generation} renamed to slot {slot}, directory durability uncertain: {source}")
    }
    }
}
impl std::error::Error for CheckpointErrorV9 {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(e) | Self::DurabilityUncertain { source: e, .. } => Some(e),
            _ => None,
        }
    }
}
impl From<io::Error> for CheckpointErrorV9 {
    fn from(e: io::Error) -> Self {
        Self::Io(e)
    }
}
// Explicitly release the cooperative OS lock before closing. This also
// avoids a transient inherited open-file-description lock if another thread
// forks a subprocess before close-on-exec has taken effect.
struct CheckpointLock(File);
impl Drop for CheckpointLock {
    fn drop(&mut self) {
        let _ = self.0.unlock();
    }
}
fn lock(dir: &Path) -> Result<CheckpointLock, CheckpointErrorV9> {
    // Caller creates a durable private directory first. Do not claim that
    // syncing its contents makes a newly-created parent directory entry durable.
    match fs::symlink_metadata(dir) {
        Ok(m) if m.file_type().is_dir() => (),
        Ok(_) => return Err(CheckpointErrorV9::UnsafePath),
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            return Err(CheckpointErrorV9::NoValidGeneration)
        }
        Err(e) => return Err(e.into()),
    }
    let path = dir.join(LOCK_NAME);
    match fs::symlink_metadata(&path) {
        Ok(m) if m.file_type().is_file() => (),
        Ok(_) => return Err(CheckpointErrorV9::UnsafePath),
        Err(e) if e.kind() == io::ErrorKind::NotFound => (),
        Err(e) => return Err(e.into()),
    }
    let file = OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(path)?;
    match file.try_lock() {
        Ok(()) => Ok(CheckpointLock(file)),
        Err(std::fs::TryLockError::WouldBlock) => Err(CheckpointErrorV9::Busy),
        Err(std::fs::TryLockError::Error(e)) => Err(e.into()),
    }
}
enum SlotRead {
    Missing,
    Invalid(CheckpointInvalidV9),
    Valid(CheckpointMetaV9, Box<WorldV3>),
}
impl SlotRead {
    fn status(&self) -> CheckpointSlotV9 {
        match self {
            Self::Missing => CheckpointSlotV9::Missing,
            Self::Invalid(e) => CheckpointSlotV9::Invalid(*e),
            Self::Valid(meta, _) => CheckpointSlotV9::Valid(meta.clone()),
        }
    }
}
fn read_slot(
    dir: &Path,
    index: usize,
    format: CheckpointFormat,
) -> Result<SlotRead, CheckpointErrorV9> {
    let path = dir.join(format.slots[index]);
    let meta = match fs::symlink_metadata(&path) {
        Ok(m) => m,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(SlotRead::Missing),
        Err(e) => return Err(e.into()),
    };
    if !meta.file_type().is_file() {
        return Ok(SlotRead::Invalid(CheckpointInvalidV9::UnsafeFile));
    }
    if meta.len() > LIMIT as u64 {
        return Ok(SlotRead::Invalid(CheckpointInvalidV9::Capacity));
    }
    let mut bytes = Vec::with_capacity(meta.len() as usize);
    File::open(path)?
        .take(LIMIT as u64 + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() > LIMIT {
        return Ok(SlotRead::Invalid(CheckpointInvalidV9::Capacity));
    }
    if bytes.len() < HEADER + TRAILER || !bytes.starts_with(&format.magic) {
        return Ok(SlotRead::Invalid(CheckpointInvalidV9::Envelope));
    }
    let end = bytes.len() - TRAILER;
    let generation = u64::from_le_bytes(bytes[8..16].try_into().unwrap());
    let declared = u64::from_le_bytes(bytes[end..end + 8].try_into().unwrap());
    if generation == 0 || declared != (end - HEADER) as u64 {
        return Ok(SlotRead::Invalid(CheckpointInvalidV9::Envelope));
    }
    let checksum: [u8; 32] = Sha256::digest(&bytes[..bytes.len() - 32]).into();
    if checksum.as_slice() != &bytes[bytes.len() - 32..] {
        return Ok(SlotRead::Invalid(CheckpointInvalidV9::Checksum));
    }
    let decoded = match format.codec {
        CheckpointCodec::Plain9 => WorldV3::from_compact_v9(&bytes[HEADER..end]),
        CheckpointCodec::Plain10 => WorldV3::from_compact_v10(&bytes[HEADER..end]),
        CheckpointCodec::Dictionary11 => WorldV3::from_compact_dictionary_v11(&bytes[HEADER..end]),
        CheckpointCodec::Spatial11Dictionary12 => WorldV3::from_compact_v11(&bytes[HEADER..end]),
        CheckpointCodec::Spatial12Dictionary13 => WorldV3::from_compact_v12(&bytes[HEADER..end]),
        CheckpointCodec::Spatial13Dictionary14 => WorldV3::from_compact_v13(&bytes[HEADER..end]),
        CheckpointCodec::Spatial14Dictionary15 => WorldV3::from_compact_v14(&bytes[HEADER..end]),
        CheckpointCodec::Spatial15Dictionary16 => WorldV3::from_compact_v15(&bytes[HEADER..end]),
        CheckpointCodec::Spatial16Dictionary17 => WorldV3::from_compact_v16(&bytes[HEADER..end]),
        CheckpointCodec::Spatial17Dictionary18 => WorldV3::from_compact_v17(&bytes[HEADER..end]),
        CheckpointCodec::Spatial18Dictionary19 => WorldV3::from_compact_v18(&bytes[HEADER..end]),
        CheckpointCodec::Spatial19Dictionary20 => WorldV3::from_compact_v19(&bytes[HEADER..end]),
        CheckpointCodec::Spatial20Dictionary21 => WorldV3::from_compact_v20(&bytes[HEADER..end]),
    };
    let w = match decoded {
        Ok(w) => w,
        Err(V3Error::Capacity) => return Ok(SlotRead::Invalid(CheckpointInvalidV9::Capacity)),
        Err(_) => return Ok(SlotRead::Invalid(CheckpointInvalidV9::World)),
    };
    let hash = w.hash().map_err(CheckpointErrorV9::BadWorld)?;
    Ok(SlotRead::Valid(
        CheckpointMetaV9 {
            generation,
            state_hash: hash,
            completed_day: w.completed_day(),
            pending_days: w.pending_days(),
            compact_bytes: declared,
        },
        Box::new(w),
    ))
}
fn inspect_unlocked(
    dir: &Path,
    format: CheckpointFormat,
) -> Result<CheckpointInspectionV9, CheckpointErrorV9> {
    // Full typed validation of each generation; the temporary world is
    // immediately dropped before the next slot, avoiding two retained worlds.
    let a = read_slot(dir, 0, format)?.status();
    let b = read_slot(dir, 1, format)?.status();
    Ok(CheckpointInspectionV9 { slots: [a, b] })
}
fn latest(report: &CheckpointInspectionV9) -> Result<Option<usize>, CheckpointErrorV9> {
    match (&report.slots[0], &report.slots[1]) {
        (CheckpointSlotV9::Valid(a), CheckpointSlotV9::Valid(b)) => {
            if a.generation == b.generation && a.state_hash != b.state_hash {
                return Err(CheckpointErrorV9::ConflictingGenerations);
            }
            Ok(Some(usize::from(b.generation > a.generation)))
        }
        (CheckpointSlotV9::Valid(_), _) => Ok(Some(0)),
        (_, CheckpointSlotV9::Valid(_)) => Ok(Some(1)),
        _ => Ok(None),
    }
}
struct HashWriter<'a> {
    file: &'a mut File,
    digest: Sha256,
    bytes: u64,
}
impl Write for HashWriter<'_> {
    fn write(&mut self, b: &[u8]) -> io::Result<usize> {
        let n = self.file.write(b)?;
        self.digest.update(&b[..n]);
        self.bytes += n as u64;
        Ok(n)
    }
    fn flush(&mut self) -> io::Result<()> {
        self.file.flush()
    }
}
fn write_checkpoint(
    world: &WorldV3,
    dir: &Path,
    before_rename: impl FnOnce() -> io::Result<()>,
    after_rename: impl FnOnce() -> io::Result<()>,
) -> Result<CheckpointSaveV9, CheckpointErrorV9> {
    write_checkpoint_for(world, dir, FORMAT9, before_rename, after_rename)
}
fn write_checkpoint_for(
    world: &WorldV3,
    dir: &Path,
    format: CheckpointFormat,
    before_rename: impl FnOnce() -> io::Result<()>,
    after_rename: impl FnOnce() -> io::Result<()>,
) -> Result<CheckpointSaveV9, CheckpointErrorV9> {
    if world.spatial_version() != format.version {
        return Err(CheckpointErrorV9::WrongVersion);
    }
    if !world.valid() {
        return Err(CheckpointErrorV9::BadWorld(V3Error::BadSave));
    }
    let _guard = lock(dir)?;
    let before = inspect_unlocked(dir, format)?;
    let selected = latest(&before)?;
    let (target, generation, prior_generation) = if let Some(slot) = selected {
        let CheckpointSlotV9::Valid(meta) = &before.slots[slot] else {
            unreachable!()
        };
        (
            1 - slot,
            meta.generation
                .checked_add(1)
                .ok_or(CheckpointErrorV9::Capacity)?,
            Some(meta.generation),
        )
    } else {
        if before
            .slots
            .iter()
            .any(|s| !matches!(s, CheckpointSlotV9::Missing))
        {
            return Err(CheckpointErrorV9::NoValidGeneration);
        }
        (0, 1, None)
    };
    if matches!(
        before.slots[target],
        CheckpointSlotV9::Invalid(CheckpointInvalidV9::UnsafeFile)
    ) {
        return Err(CheckpointErrorV9::UnsafePath);
    }
    let state_hash = world.hash().map_err(CheckpointErrorV9::BadWorld)?;
    let (temp, mut file) = super::persistence::create_temp(dir)?;
    let result = (|| -> Result<CheckpointSaveV9, CheckpointErrorV9> {
        file.write_all(&format.magic)?;
        file.write_all(&generation.to_le_bytes())?;
        let mut digest = Sha256::new();
        digest.update(format.magic);
        digest.update(generation.to_le_bytes());
        let mut sink = HashWriter {
            file: &mut file,
            digest,
            bytes: 0,
        };
        (match format.codec {
            CheckpointCodec::Plain9 => world.write_compact_v9(&mut sink),
            CheckpointCodec::Plain10 => world.write_compact_v10(&mut sink),
            CheckpointCodec::Dictionary11 => world.write_compact_dictionary_v11(&mut sink),
            CheckpointCodec::Spatial11Dictionary12 => world.write_compact_v11(&mut sink),
            CheckpointCodec::Spatial12Dictionary13 => world.write_compact_v12(&mut sink),
            CheckpointCodec::Spatial13Dictionary14 => world.write_compact_v13(&mut sink),
            CheckpointCodec::Spatial14Dictionary15 => world.write_compact_v14(&mut sink),
            CheckpointCodec::Spatial15Dictionary16 => world.write_compact_v15(&mut sink),
            CheckpointCodec::Spatial16Dictionary17 => world.write_compact_v16(&mut sink),
            CheckpointCodec::Spatial17Dictionary18 => world.write_compact_v17(&mut sink),
            CheckpointCodec::Spatial18Dictionary19 => world.write_compact_v18(&mut sink),
            CheckpointCodec::Spatial19Dictionary20 => world.write_compact_v19(&mut sink),
            CheckpointCodec::Spatial20Dictionary21 => world.write_compact_v20(&mut sink),
        })
        .map_err(|e| {
            if e.kind() == io::ErrorKind::FileTooLarge {
                CheckpointErrorV9::Capacity
            } else {
                e.into()
            }
        })?;
        let HashWriter {
            mut digest, bytes, ..
        } = sink;
        if bytes > MAX_COMPACT_BYTES_V4 as u64 {
            return Err(CheckpointErrorV9::Capacity);
        }
        let length = bytes.to_le_bytes();
        digest.update(length);
        file.write_all(&length)?;
        file.write_all(&digest.finalize())?;
        file.sync_all()?;
        drop(file);
        before_rename()?;
        fs::rename(&temp, dir.join(format.slots[target]))?;
        // A rename that succeeded is not reported as "nothing changed" if
        // a later sync fails; the caller can inspect/load to resolve outcome.
        after_rename()
            .and_then(|()| File::open(dir)?.sync_all())
            .map_err(|source| CheckpointErrorV9::DurabilityUncertain {
                slot: target as u32,
                generation,
                source,
            })?;
        Ok(CheckpointSaveV9 {
            slot: target as u32,
            saved: CheckpointMetaV9 {
                generation,
                state_hash,
                completed_day: world.completed_day(),
                pending_days: world.pending_days(),
                compact_bytes: bytes,
            },
            prior_generation,
            before,
        })
    })();
    if result.is_err() {
        let _ = fs::remove_file(temp);
    }
    result
}
impl WorldV3 {
    pub fn inspect_checkpoint_v9(dir: &Path) -> Result<CheckpointInspectionV9, CheckpointErrorV9> {
        let _guard = lock(dir)?;
        inspect_unlocked(dir, FORMAT9)
    }
    pub fn save_checkpoint_v9(&self, dir: &Path) -> Result<CheckpointSaveV9, CheckpointErrorV9> {
        write_checkpoint(self, dir, || Ok(()), || Ok(()))
    }
    pub fn load_checkpoint_v9(dir: &Path) -> Result<(Self, CheckpointLoadV9), CheckpointErrorV9> {
        Self::load_checkpoint_for(dir, FORMAT9)
    }
    pub fn inspect_checkpoint_v10(dir: &Path) -> Result<CheckpointInspectionV9, CheckpointErrorV9> {
        let _guard = lock(dir)?;
        inspect_unlocked(dir, FORMAT10)
    }
    pub fn save_checkpoint_v10(&self, dir: &Path) -> Result<CheckpointSaveV9, CheckpointErrorV9> {
        write_checkpoint_for(self, dir, FORMAT10, || Ok(()), || Ok(()))
    }
    pub fn load_checkpoint_v10(dir: &Path) -> Result<(Self, CheckpointLoadV9), CheckpointErrorV9> {
        Self::load_checkpoint_for(dir, FORMAT10)
    }
    pub fn inspect_checkpoint_dictionary_v11(
        dir: &Path,
    ) -> Result<CheckpointInspectionV9, CheckpointErrorV9> {
        let _guard = lock(dir)?;
        inspect_unlocked(dir, FORMAT11_DICTIONARY)
    }
    pub fn save_checkpoint_dictionary_v11(
        &self,
        dir: &Path,
    ) -> Result<CheckpointSaveV9, CheckpointErrorV9> {
        write_checkpoint_for(self, dir, FORMAT11_DICTIONARY, || Ok(()), || Ok(()))
    }
    pub fn load_checkpoint_dictionary_v11(
        dir: &Path,
    ) -> Result<(Self, CheckpointLoadV9), CheckpointErrorV9> {
        Self::load_checkpoint_for(dir, FORMAT11_DICTIONARY)
    }
    pub fn inspect_checkpoint_v11(dir: &Path) -> Result<CheckpointInspectionV9, CheckpointErrorV9> {
        let _guard = lock(dir)?;
        inspect_unlocked(dir, FORMAT12_SPATIAL11)
    }
    pub fn save_checkpoint_v11(&self, dir: &Path) -> Result<CheckpointSaveV9, CheckpointErrorV9> {
        write_checkpoint_for(self, dir, FORMAT12_SPATIAL11, || Ok(()), || Ok(()))
    }
    pub fn load_checkpoint_v11(dir: &Path) -> Result<(Self, CheckpointLoadV9), CheckpointErrorV9> {
        Self::load_checkpoint_for(dir, FORMAT12_SPATIAL11)
    }
    pub fn inspect_checkpoint_v12(dir: &Path) -> Result<CheckpointInspectionV9, CheckpointErrorV9> {
        let _guard = lock(dir)?;
        inspect_unlocked(dir, FORMAT13_SPATIAL12)
    }
    pub fn save_checkpoint_v12(&self, dir: &Path) -> Result<CheckpointSaveV9, CheckpointErrorV9> {
        write_checkpoint_for(self, dir, FORMAT13_SPATIAL12, || Ok(()), || Ok(()))
    }
    pub fn load_checkpoint_v12(dir: &Path) -> Result<(Self, CheckpointLoadV9), CheckpointErrorV9> {
        Self::load_checkpoint_for(dir, FORMAT13_SPATIAL12)
    }
    pub fn inspect_checkpoint_v13(dir: &Path) -> Result<CheckpointInspectionV9, CheckpointErrorV9> {
        let _guard = lock(dir)?;
        inspect_unlocked(dir, FORMAT14_SPATIAL13)
    }
    pub fn save_checkpoint_v13(&self, dir: &Path) -> Result<CheckpointSaveV9, CheckpointErrorV9> {
        write_checkpoint_for(self, dir, FORMAT14_SPATIAL13, || Ok(()), || Ok(()))
    }
    pub fn load_checkpoint_v13(dir: &Path) -> Result<(Self, CheckpointLoadV9), CheckpointErrorV9> {
        Self::load_checkpoint_for(dir, FORMAT14_SPATIAL13)
    }
    pub fn inspect_checkpoint_v14(dir: &Path) -> Result<CheckpointInspectionV9, CheckpointErrorV9> {
        let _guard = lock(dir)?;
        inspect_unlocked(dir, FORMAT15_SPATIAL14)
    }
    pub fn save_checkpoint_v14(&self, dir: &Path) -> Result<CheckpointSaveV9, CheckpointErrorV9> {
        write_checkpoint_for(self, dir, FORMAT15_SPATIAL14, || Ok(()), || Ok(()))
    }
    pub fn load_checkpoint_v14(dir: &Path) -> Result<(Self, CheckpointLoadV9), CheckpointErrorV9> {
        Self::load_checkpoint_for(dir, FORMAT15_SPATIAL14)
    }
    pub fn inspect_checkpoint_v15(dir: &Path) -> Result<CheckpointInspectionV9, CheckpointErrorV9> {
        let _guard = lock(dir)?;
        inspect_unlocked(dir, FORMAT16_SPATIAL15)
    }
    pub fn save_checkpoint_v15(&self, dir: &Path) -> Result<CheckpointSaveV9, CheckpointErrorV9> {
        write_checkpoint_for(self, dir, FORMAT16_SPATIAL15, || Ok(()), || Ok(()))
    }
    pub fn load_checkpoint_v15(dir: &Path) -> Result<(Self, CheckpointLoadV9), CheckpointErrorV9> {
        Self::load_checkpoint_for(dir, FORMAT16_SPATIAL15)
    }
    pub fn inspect_checkpoint_v16(dir: &Path) -> Result<CheckpointInspectionV9, CheckpointErrorV9> {
        let _guard = lock(dir)?;
        inspect_unlocked(dir, FORMAT17_SPATIAL16)
    }
    pub fn save_checkpoint_v16(&self, dir: &Path) -> Result<CheckpointSaveV9, CheckpointErrorV9> {
        write_checkpoint_for(self, dir, FORMAT17_SPATIAL16, || Ok(()), || Ok(()))
    }
    pub fn load_checkpoint_v16(dir: &Path) -> Result<(Self, CheckpointLoadV9), CheckpointErrorV9> {
        Self::load_checkpoint_for(dir, FORMAT17_SPATIAL16)
    }
    pub fn inspect_checkpoint_v17(dir: &Path) -> Result<CheckpointInspectionV9, CheckpointErrorV9> {
        let _guard = lock(dir)?;
        inspect_unlocked(dir, FORMAT18_SPATIAL17)
    }
    pub fn save_checkpoint_v17(&self, dir: &Path) -> Result<CheckpointSaveV9, CheckpointErrorV9> {
        write_checkpoint_for(self, dir, FORMAT18_SPATIAL17, || Ok(()), || Ok(()))
    }
    pub fn load_checkpoint_v17(dir: &Path) -> Result<(Self, CheckpointLoadV9), CheckpointErrorV9> {
        Self::load_checkpoint_for(dir, FORMAT18_SPATIAL17)
    }
    pub fn inspect_checkpoint_v18(dir: &Path) -> Result<CheckpointInspectionV9, CheckpointErrorV9> {
        let _guard = lock(dir)?;
        inspect_unlocked(dir, FORMAT19_SPATIAL18)
    }
    pub fn save_checkpoint_v18(&self, dir: &Path) -> Result<CheckpointSaveV9, CheckpointErrorV9> {
        write_checkpoint_for(self, dir, FORMAT19_SPATIAL18, || Ok(()), || Ok(()))
    }
    pub fn load_checkpoint_v18(dir: &Path) -> Result<(Self, CheckpointLoadV9), CheckpointErrorV9> {
        Self::load_checkpoint_for(dir, FORMAT19_SPATIAL18)
    }
    pub fn inspect_checkpoint_v19(dir: &Path) -> Result<CheckpointInspectionV9, CheckpointErrorV9> {
        let _guard = lock(dir)?;
        inspect_unlocked(dir, FORMAT20_SPATIAL19)
    }
    pub fn save_checkpoint_v19(&self, dir: &Path) -> Result<CheckpointSaveV9, CheckpointErrorV9> {
        write_checkpoint_for(self, dir, FORMAT20_SPATIAL19, || Ok(()), || Ok(()))
    }
    pub fn load_checkpoint_v19(dir: &Path) -> Result<(Self, CheckpointLoadV9), CheckpointErrorV9> {
        Self::load_checkpoint_for(dir, FORMAT20_SPATIAL19)
    }
    pub fn inspect_checkpoint_v20(dir: &Path) -> Result<CheckpointInspectionV9, CheckpointErrorV9> {
        let _guard = lock(dir)?;
        inspect_unlocked(dir, FORMAT21_SPATIAL20)
    }
    pub fn save_checkpoint_v20(&self, dir: &Path) -> Result<CheckpointSaveV9, CheckpointErrorV9> {
        write_checkpoint_for(self, dir, FORMAT21_SPATIAL20, || Ok(()), || Ok(()))
    }
    pub fn load_checkpoint_v20(dir: &Path) -> Result<(Self, CheckpointLoadV9), CheckpointErrorV9> {
        Self::load_checkpoint_for(dir, FORMAT21_SPATIAL20)
    }
    fn load_checkpoint_for(
        dir: &Path,
        format: CheckpointFormat,
    ) -> Result<(Self, CheckpointLoadV9), CheckpointErrorV9> {
        let _guard = lock(dir)?;
        let mut inspection = inspect_unlocked(dir, format)?;
        let mut target = latest(&inspection)?.ok_or(CheckpointErrorV9::NoValidGeneration)?;
        for _ in 0..2 {
            let read = read_slot(dir, target, format)?;
            if let SlotRead::Valid(meta, world) = read {
                if inspection.slots[target] != CheckpointSlotV9::Valid(meta.clone()) {
                    return Err(CheckpointErrorV9::ConflictingGenerations);
                }
                let invalid_peer =
                    matches!(inspection.slots[1 - target], CheckpointSlotV9::Invalid(_));
                return Ok((
                    *world,
                    CheckpointLoadV9 {
                        slot: target as u32,
                        loaded: meta,
                        inspection,
                        invalid_peer,
                    },
                ));
            }
            inspection.slots[target] = read.status();
            target = latest(&inspection)?.ok_or(CheckpointErrorV9::NoValidGeneration)?;
        }
        Err(CheckpointErrorV9::NoValidGeneration)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        path::PathBuf,
        sync::atomic::{AtomicU64, Ordering},
    };
    static NEXT: AtomicU64 = AtomicU64::new(1);
    struct Temp(PathBuf);
    impl Temp {
        fn new() -> Self {
            loop {
                let p = std::env::temp_dir().join(format!(
                    "originai-checkpoint-{}-{}",
                    std::process::id(),
                    NEXT.fetch_add(1, Ordering::Relaxed)
                ));
                match fs::create_dir(&p) {
                    Ok(()) => return Self(p),
                    Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
                    Err(e) => panic!("{e}"),
                }
            }
        }
    }
    impl Drop for Temp {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    fn world() -> WorldV3 {
        WorldV3::synthetic_region_v9(7, 5).unwrap()
    }
    fn hash(w: &WorldV3) -> String {
        w.hash().unwrap()
    }
    #[test]
    fn missing_checkpoint_directory_is_not_created_or_reported_durable() {
        let area = Temp::new();
        let absent = area.0.join("not-created");
        assert!(matches!(
            world().save_checkpoint_v9(&absent),
            Err(CheckpointErrorV9::NoValidGeneration)
        ));
        assert!(!absent.exists());
    }
    #[test]
    fn checkpoint_rotates_rejects_corruption_and_recovers_real_prior_world() {
        let d = Temp::new();
        let mut w = world();
        let first = hash(&w);
        let a = w.save_checkpoint_v9(&d.0).unwrap();
        assert_eq!(a.slot, 0);
        assert_eq!(a.saved.generation, 1);
        assert_eq!(a.prior_generation, None);
        w.advance(3, u32::MAX).unwrap();
        let next = hash(&w);
        assert_ne!(first, next);
        let b = w.save_checkpoint_v9(&d.0).unwrap();
        assert_eq!(
            (b.slot, b.saved.generation, b.prior_generation),
            (1, 2, Some(1))
        );
        let report = WorldV3::inspect_checkpoint_v9(&d.0).unwrap();
        assert!(
            matches!(report.slots[0], CheckpointSlotV9::Valid(_))
                && matches!(report.slots[1], CheckpointSlotV9::Valid(_))
        );
        let (restored, loaded) = WorldV3::load_checkpoint_v9(&d.0).unwrap();
        assert_eq!(hash(&restored), next);
        assert!(!loaded.invalid_peer);
        assert_eq!(loaded.loaded.generation, 2);
        let path = d.0.join(SLOT_NAMES[1]);
        let mut data = fs::read(&path).unwrap();
        let middle = data.len() / 2;
        data[middle] ^= 1;
        fs::write(path, data).unwrap();
        let stale = d.0.join(".originai-v3-orphan.tmp");
        fs::write(&stale, b"stale partial").unwrap();
        let (recovered, report) = WorldV3::load_checkpoint_v9(&d.0).unwrap();
        assert_eq!(hash(&recovered), first);
        assert_eq!(report.slot, 0);
        assert!(report.invalid_peer);
        assert_eq!(
            report.inspection.slots[1],
            CheckpointSlotV9::Invalid(CheckpointInvalidV9::Checksum)
        );
        assert_eq!(fs::read(&stale).unwrap(), b"stale partial");
        let repaired = w.save_checkpoint_v9(&d.0).unwrap();
        assert_eq!((repaired.slot, repaired.saved.generation), (1, 2));
        assert_eq!(hash(&WorldV3::load_checkpoint_v9(&d.0).unwrap().0), next);
    }
    #[test]
    fn checkpoint_never_overwrites_entirely_invalid_store() {
        let d = Temp::new();
        let w = world();
        for name in SLOT_NAMES {
            fs::write(d.0.join(name), b"corrupt existing generation").unwrap();
        }
        assert!(matches!(
            WorldV3::load_checkpoint_v9(&d.0),
            Err(CheckpointErrorV9::NoValidGeneration)
        ));
        assert!(matches!(
            w.save_checkpoint_v9(&d.0),
            Err(CheckpointErrorV9::NoValidGeneration)
        ));
        for name in SLOT_NAMES {
            assert_eq!(
                fs::read(d.0.join(name)).unwrap(),
                b"corrupt existing generation"
            );
        }
    }
    #[test]
    fn checkpoint_distinguishes_interruption_before_and_after_atomic_rename() {
        let d = Temp::new();
        let mut w = world();
        let first = hash(&w);
        w.save_checkpoint_v9(&d.0).unwrap();
        w.advance(1, u32::MAX).unwrap();
        let next = hash(&w);
        assert_ne!(first, next);
        let error = || Err(io::Error::other("injected interruption"));
        assert!(matches!(
            write_checkpoint(&w, &d.0, error, || Ok(())),
            Err(CheckpointErrorV9::Io(_))
        ));
        assert_eq!(hash(&WorldV3::load_checkpoint_v9(&d.0).unwrap().0), first);
        assert!(!d.0.join(SLOT_NAMES[1]).exists());
        assert_eq!(fs::read_dir(&d.0).unwrap().count(), 2);
        assert!(matches!(
            write_checkpoint(&w, &d.0, || Ok(()), error),
            Err(CheckpointErrorV9::DurabilityUncertain {
                slot: 1,
                generation: 2,
                ..
            })
        ));
        assert_eq!(hash(&WorldV3::load_checkpoint_v9(&d.0).unwrap().0), next);
        assert_eq!(fs::read_dir(&d.0).unwrap().count(), 3);
    }
    #[test]
    fn checkpoint_detects_conflicting_equal_generation_and_lock_busy() {
        let a = Temp::new();
        let b = Temp::new();
        let mut w = world();
        w.save_checkpoint_v9(&a.0).unwrap();
        w.advance(1, u32::MAX).unwrap();
        w.save_checkpoint_v9(&b.0).unwrap();
        fs::copy(b.0.join(SLOT_NAMES[0]), a.0.join(SLOT_NAMES[1])).unwrap();
        assert!(matches!(
            WorldV3::load_checkpoint_v9(&a.0),
            Err(CheckpointErrorV9::ConflictingGenerations)
        ));
        assert!(matches!(
            w.save_checkpoint_v9(&a.0),
            Err(CheckpointErrorV9::ConflictingGenerations)
        ));
        let guard = lock(&b.0).unwrap();
        assert!(matches!(
            WorldV3::load_checkpoint_v9(&b.0),
            Err(CheckpointErrorV9::Busy)
        ));
        drop(guard);
        assert_eq!(
            hash(&WorldV3::load_checkpoint_v9(&b.0).unwrap().0),
            hash(&w)
        );
    }
    #[cfg(unix)]
    #[test]
    fn checkpoint_never_follows_or_replaces_symlink_slots() {
        let a = Temp::new();
        let b = Temp::new();
        let w = world();
        w.save_checkpoint_v9(&a.0).unwrap();
        let other = b.0.join("private-file");
        fs::write(&other, b"untouched").unwrap();
        std::os::unix::fs::symlink(&other, a.0.join(SLOT_NAMES[1])).unwrap();
        assert_eq!(
            hash(&WorldV3::load_checkpoint_v9(&a.0).unwrap().0),
            hash(&w)
        );
        assert!(matches!(
            w.save_checkpoint_v9(&a.0),
            Err(CheckpointErrorV9::UnsafePath)
        ));
        assert!(fs::symlink_metadata(a.0.join(SLOT_NAMES[1]))
            .unwrap()
            .file_type()
            .is_symlink());
        assert_eq!(fs::read(other).unwrap(), b"untouched");
    }
    #[test]
    fn checkpoint_preserves_partial_work_cursor_and_rejects_invalid_in_memory_world() {
        let d = Temp::new();
        let mut w = world();
        w.advance(4, 1).unwrap();
        assert!(w.pending_days() > 0);
        w.save_checkpoint_v9(&d.0).unwrap();
        let (mut b, _) = WorldV3::load_checkpoint_v9(&d.0).unwrap();
        assert_eq!(hash(&w), hash(&b));
        w.advance(0, u32::MAX).unwrap();
        b.advance(0, u32::MAX).unwrap();
        assert_eq!(hash(&w), hash(&b));
        w.save_checkpoint_v9(&d.0).unwrap();
        let expected = hash(&w);
        w.gathered[0] += 1;
        assert!(!w.valid());
        assert!(matches!(
            w.save_checkpoint_v9(&d.0),
            Err(CheckpointErrorV9::BadWorld(_))
        ));
        assert_eq!(
            hash(&WorldV3::load_checkpoint_v9(&d.0).unwrap().0),
            expected
        );
    }
}

#[cfg(test)]
mod checkpoint_v10_tests {
    use super::*;
    use std::{
        path::PathBuf,
        sync::atomic::{AtomicU64, Ordering},
    };
    static NEXT: AtomicU64 = AtomicU64::new(1);
    struct Temp(PathBuf);
    impl Temp {
        fn new() -> Self {
            loop {
                let p = std::env::temp_dir().join(format!(
                    "originai-checkpoint-v10-{}-{}",
                    std::process::id(),
                    NEXT.fetch_add(1, Ordering::Relaxed)
                ));
                match fs::create_dir(&p) {
                    Ok(()) => return Self(p),
                    Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
                    Err(e) => panic!("{e}"),
                }
            }
        }
    }
    impl Drop for Temp {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    #[test]
    fn same_directory_keeps_v9_and_v10_generations_distinct_and_fallback_is_version_exact() {
        let d = Temp::new();
        let old = WorldV3::synthetic_region_v9(7, 5).unwrap();
        old.save_checkpoint_v9(&d.0).unwrap();
        let old_hash = old.hash().unwrap();
        assert!(matches!(
            WorldV3::load_checkpoint_v10(&d.0),
            Err(CheckpointErrorV9::NoValidGeneration)
        ));
        let mut new = WorldV3::synthetic_region_v10(7, 5).unwrap();
        assert!(matches!(
            new.save_checkpoint_v9(&d.0),
            Err(CheckpointErrorV9::WrongVersion)
        ));
        assert!(matches!(
            old.save_checkpoint_v10(&d.0),
            Err(CheckpointErrorV9::WrongVersion)
        ));
        let first = new.hash().unwrap();
        assert_ne!(first, old_hash);
        let a = new.save_checkpoint_v10(&d.0).unwrap();
        assert_eq!((a.slot, a.saved.generation), (0, 1));
        new.advance(3, u32::MAX).unwrap();
        let second = new.hash().unwrap();
        let b = new.save_checkpoint_v10(&d.0).unwrap();
        assert_eq!((b.slot, b.saved.generation), (1, 2));
        assert_eq!(
            WorldV3::load_checkpoint_v10(&d.0)
                .unwrap()
                .0
                .hash()
                .unwrap(),
            second
        );
        assert_eq!(
            WorldV3::load_checkpoint_v9(&d.0).unwrap().0.hash().unwrap(),
            old_hash
        );
        let path = d.0.join(FORMAT10.slots[1]);
        let mut bytes = fs::read(&path).unwrap();
        let m = bytes.len() / 2;
        bytes[m] ^= 1;
        fs::write(path, bytes).unwrap();
        let (restored, r) = WorldV3::load_checkpoint_v10(&d.0).unwrap();
        assert_eq!(restored.hash().unwrap(), first);
        assert!(r.invalid_peer);
        assert_eq!(r.loaded.generation, 1);
        assert_eq!(
            WorldV3::load_checkpoint_v9(&d.0).unwrap().0.hash().unwrap(),
            old_hash
        );
        assert_eq!(
            WorldV3::inspect_checkpoint_v9(&d.0).unwrap().slots[1],
            CheckpointSlotV9::Missing
        );
        let repaired = new.save_checkpoint_v10(&d.0).unwrap();
        assert_eq!(repaired.saved.generation, 2);
        assert_eq!(
            WorldV3::load_checkpoint_v10(&d.0)
                .unwrap()
                .0
                .hash()
                .unwrap(),
            second
        );
    }
    #[test]
    fn shared_checkpoint_preserves_active_cargo_ownership_and_replays() {
        for seed in 1..128 {
            let mut w = WorldV3::synthetic_region_v10(seed, 1).unwrap();
            w.establish_settlement(1, "Origin").unwrap();
            let Ok(peer) = w.spawn_synthetic(SpeciesId::Human, 30, Position { x: 1, y: 0 }) else {
                continue;
            };
            w.establish_settlement(peer, "Destination").unwrap();
            let mut stock = true;
            for (r, n) in [
                (Resource::Food, 8),
                (Resource::Water, 8),
                (Resource::Wood, 8),
            ] {
                if w.gather(1, r, n).is_err() {
                    stock = false;
                    break;
                }
            }
            if !stock {
                continue;
            }
            let Ok(job) = w.offer_cargo_v10(1, peer, Resource::Wood, 8) else {
                continue;
            };
            if !w.cargo_active_v10(1) {
                continue;
            }
            let d = Temp::new();
            w.save_checkpoint_v10(&d.0).unwrap();
            let (mut restored, r) = WorldV3::load_checkpoint_v10(&d.0).unwrap();
            assert_eq!(r.loaded.generation, 1);
            assert_eq!(restored.hash().unwrap(), w.hash().unwrap());
            assert_eq!(restored.cargo_v10(job), w.cargo_v10(job));
            assert_eq!(restored.cargo_mass_v10(1), 8);
            restored.advance(1, 1).unwrap();
            restored.advance(0, u32::MAX).unwrap();
            w.advance(1, u32::MAX).unwrap();
            assert_eq!(restored.hash().unwrap(), w.hash().unwrap());
            return;
        }
        panic!("no consenting actual cargo fixture");
    }
}

#[cfg(test)]
mod dictionary_checkpoint_tests {
    use super::*;
    use std::{
        path::PathBuf,
        sync::atomic::{AtomicU64, Ordering},
    };
    static NEXT: AtomicU64 = AtomicU64::new(1);
    struct Temp(PathBuf);
    impl Temp {
        fn new() -> Self {
            loop {
                let p = std::env::temp_dir().join(format!(
                    "originai-dict-checkpoint-{}-{}",
                    std::process::id(),
                    NEXT.fetch_add(1, Ordering::Relaxed)
                ));
                match fs::create_dir(&p) {
                    Ok(()) => return Self(p),
                    Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
                    Err(e) => panic!("{e}"),
                }
            }
        }
    }
    impl Drop for Temp {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    #[test]
    fn dictionary_generation_recovery_stays_separate_from_same_spatial_version_plain_slots() {
        let d = Temp::new();
        let mut w = WorldV3::synthetic_region_with_record_limit_v10(7, 5, 110_000).unwrap();
        let original = w.hash().unwrap();
        w.save_checkpoint_v10(&d.0).unwrap();
        assert!(matches!(
            WorldV3::load_checkpoint_dictionary_v11(&d.0),
            Err(CheckpointErrorV9::NoValidGeneration)
        ));
        w.save_checkpoint_dictionary_v11(&d.0).unwrap();
        w.advance(3, u32::MAX).unwrap();
        let second = w.hash().unwrap();
        assert_ne!(second, original);
        let s = w.save_checkpoint_dictionary_v11(&d.0).unwrap();
        assert_eq!(s.saved.generation, 2);
        assert_eq!(
            WorldV3::load_checkpoint_dictionary_v11(&d.0)
                .unwrap()
                .0
                .hash()
                .unwrap(),
            second
        );
        assert_eq!(
            WorldV3::load_checkpoint_v10(&d.0)
                .unwrap()
                .0
                .hash()
                .unwrap(),
            original
        );
        let path = d.0.join(FORMAT11_DICTIONARY.slots[1]);
        let mut bytes = fs::read(&path).unwrap();
        let i = bytes.len() / 2;
        bytes[i] ^= 1;
        fs::write(path, bytes).unwrap();
        let (restored, r) = WorldV3::load_checkpoint_dictionary_v11(&d.0).unwrap();
        assert_eq!(restored.spatial_version(), 10);
        assert_eq!(restored.hash().unwrap(), original);
        assert_eq!(r.loaded.generation, 1);
        assert!(r.invalid_peer);
        assert_eq!(
            WorldV3::load_checkpoint_v10(&d.0)
                .unwrap()
                .0
                .hash()
                .unwrap(),
            original
        );
        assert_eq!(
            WorldV3::inspect_checkpoint_v10(&d.0).unwrap().slots[1],
            CheckpointSlotV9::Missing
        );
        w.save_checkpoint_dictionary_v11(&d.0).unwrap();
        assert_eq!(
            WorldV3::load_checkpoint_dictionary_v11(&d.0)
                .unwrap()
                .0
                .hash()
                .unwrap(),
            second
        );
    }
}
#[cfg(test)]
mod spatial11_checkpoint_tests {
    use super::*;
    use std::{
        path::PathBuf,
        sync::atomic::{AtomicU64, Ordering},
    };
    static NEXT: AtomicU64 = AtomicU64::new(1);
    struct Temp(PathBuf);
    impl Temp {
        fn new() -> Self {
            loop {
                let p = std::env::temp_dir().join(format!(
                    "originai-spatial11-checkpoint-{}-{}",
                    std::process::id(),
                    NEXT.fetch_add(1, Ordering::Relaxed)
                ));
                match fs::create_dir(&p) {
                    Ok(()) => return Self(p),
                    Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
                    Err(e) => panic!("{e}"),
                }
            }
        }
    }
    impl Drop for Temp {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    #[test]
    fn spatial11_checkpoint_preserves_actual_vacancy_and_recovery_separate_from_old_dictionary() {
        let d = Temp::new();
        let old = WorldV3::synthetic_region_v10(7, 5).unwrap();
        let old_hash = old.hash().unwrap();
        old.save_checkpoint_dictionary_v11(&d.0).unwrap();
        assert!(matches!(
            WorldV3::load_checkpoint_v11(&d.0),
            Err(CheckpointErrorV9::NoValidGeneration)
        ));
        let mut w = WorldV3::synthetic_region_v11(7, 5).unwrap();
        let site = w.establish_settlement(1, "Site").unwrap();
        w.gather(1, Resource::Wood, 8).unwrap();
        w.deposit(1, site, Resource::Wood, 8).unwrap();
        w.leave_settlement(1).unwrap();
        let h = w.hash().unwrap();
        w.save_checkpoint_v11(&d.0).unwrap();
        w.advance(3, u32::MAX).unwrap();
        let h2 = w.hash().unwrap();
        let s = w.save_checkpoint_v11(&d.0).unwrap();
        assert_eq!(s.saved.generation, 2);
        assert_eq!(
            WorldV3::load_checkpoint_v11(&d.0)
                .unwrap()
                .0
                .hash()
                .unwrap(),
            h2
        );
        assert_eq!(
            WorldV3::load_checkpoint_dictionary_v11(&d.0)
                .unwrap()
                .0
                .hash()
                .unwrap(),
            old_hash
        );
        let path = d.0.join(FORMAT12_SPATIAL11.slots[1]);
        let mut bytes = fs::read(&path).unwrap();
        let i = bytes.len() / 2;
        bytes[i] ^= 1;
        fs::write(path, bytes).unwrap();
        let (prior, r) = WorldV3::load_checkpoint_v11(&d.0).unwrap();
        assert!(r.invalid_peer && r.loaded.generation == 1);
        assert_eq!(prior.hash().unwrap(), h);
        assert_eq!(prior.spatial_version(), 11);
        let l = prior.settlement_lifecycle_v11(site).unwrap();
        assert_eq!(l.status, SettlementLifecycleV11::Vacant);
        assert_eq!(l.record.empty_since, Some(0));
        assert_eq!(prior.settlement(site).unwrap().stock(Resource::Wood), 8);
        assert_eq!(
            WorldV3::load_checkpoint_dictionary_v11(&d.0)
                .unwrap()
                .0
                .hash()
                .unwrap(),
            old_hash
        );
    }
    // Append within checkpoint_v9.rs existing tests module, reuses its TempDir fixture.
    // If TempDir::new signature changed, copy exact prior v11 fixture constructor.
    #[test]
    fn inundation_spatial12_checkpoint_is_version_isolated_and_recovers_previous() {
        let d = Temp::new();
        let old = WorldV3::canonical_v11(7);
        old.save_checkpoint_v11(&d.0).unwrap();
        assert!(matches!(
            WorldV3::load_checkpoint_v12(&d.0),
            Err(CheckpointErrorV9::NoValidGeneration)
        ));
        let mut w = WorldV3::canonical_v12(7);
        let h = w.hash().unwrap();
        w.save_checkpoint_v12(&d.0).unwrap();
        w.advance(2, 1).unwrap();
        let s = w.save_checkpoint_v12(&d.0).unwrap();
        assert_eq!(
            WorldV3::load_checkpoint_v12(&d.0)
                .unwrap()
                .0
                .hash()
                .unwrap(),
            w.hash().unwrap()
        );
        std::fs::write(
            d.0.join(FORMAT13_SPATIAL12.slots[s.slot as usize]),
            b"damaged",
        )
        .unwrap();
        let (prior, r) = WorldV3::load_checkpoint_v12(&d.0).unwrap();
        assert!(r.invalid_peer);
        assert_eq!(prior.hash().unwrap(), h);
        assert_eq!(
            WorldV3::load_checkpoint_v11(&d.0)
                .unwrap()
                .0
                .hash()
                .unwrap(),
            old.hash().unwrap()
        );
    }
    // Insert into last spatial11_checkpoint_tests module (existing Temp helper).
    #[test]
    fn medical_aid_checkpoint_v13_recovery_is_separate_from_spatial12() {
        let d = Temp::new();
        let old = WorldV3::canonical_v12(7);
        old.save_checkpoint_v12(&d.0).unwrap();
        assert!(matches!(
            WorldV3::load_checkpoint_v13(&d.0),
            Err(CheckpointErrorV9::NoValidGeneration)
        ));
        let mut w = WorldV3::canonical_v13(7);
        let h = w.hash().unwrap();
        w.save_checkpoint_v13(&d.0).unwrap();
        w.advance(2, 1).unwrap();
        let s = w.save_checkpoint_v13(&d.0).unwrap();
        assert_eq!(
            WorldV3::load_checkpoint_v13(&d.0)
                .unwrap()
                .0
                .hash()
                .unwrap(),
            w.hash().unwrap()
        );
        std::fs::write(
            d.0.join(FORMAT14_SPATIAL13.slots[s.slot as usize]),
            b"damaged",
        )
        .unwrap();
        let (prior, r) = WorldV3::load_checkpoint_v13(&d.0).unwrap();
        assert!(r.invalid_peer);
        assert_eq!(prior.hash().unwrap(), h);
        assert_eq!(
            WorldV3::load_checkpoint_v12(&d.0)
                .unwrap()
                .0
                .hash()
                .unwrap(),
            old.hash().unwrap()
        );
    }
    // Insert within existing last spatial11_checkpoint_tests module (Temp helper).
    #[test]
    fn automatic_barter_checkpoint_v14_separate_policy_and_recovery() {
        let d = Temp::new();
        let old = WorldV3::canonical_v13(7);
        old.save_checkpoint_v13(&d.0).unwrap();
        assert!(matches!(
            WorldV3::load_checkpoint_v14(&d.0),
            Err(CheckpointErrorV9::NoValidGeneration)
        ));
        let mut w = WorldV3::canonical_v14(7);
        w.set_auto_barter_v14(true).unwrap();
        let h = w.hash().unwrap();
        w.save_checkpoint_v14(&d.0).unwrap();
        w.advance(2, 1).unwrap();
        let s = w.save_checkpoint_v14(&d.0).unwrap();
        assert_eq!(
            WorldV3::load_checkpoint_v14(&d.0)
                .unwrap()
                .0
                .hash()
                .unwrap(),
            w.hash().unwrap()
        );
        std::fs::write(
            d.0.join(FORMAT15_SPATIAL14.slots[s.slot as usize]),
            b"damaged",
        )
        .unwrap();
        let (prior, r) = WorldV3::load_checkpoint_v14(&d.0).unwrap();
        assert!(r.invalid_peer);
        assert_eq!(prior.hash().unwrap(), h);
        assert!(prior.auto_barter_summary_v14().unwrap().enabled);
        assert_eq!(
            WorldV3::load_checkpoint_v13(&d.0)
                .unwrap()
                .0
                .hash()
                .unwrap(),
            old.hash().unwrap()
        );
    }
    // Insert inside last spatial11_checkpoint_tests module (existing Temp helper).
    #[test]
    fn actual_communal_rations_checkpoint_v15_recovers_prior_owned_stock() {
        let d = Temp::new();
        let old = WorldV3::canonical_v14(7);
        old.save_checkpoint_v14(&d.0).unwrap();
        assert!(matches!(
            WorldV3::load_checkpoint_v15(&d.0),
            Err(CheckpointErrorV9::NoValidGeneration)
        ));
        let mut w = WorldV3::synthetic_region_v15(7, 1).unwrap();
        let c = w.establish_settlement(1, "Prior stock").unwrap();
        w.gather(1, Resource::Food, 5).unwrap();
        w.deposit(1, c, Resource::Food, 5).unwrap();
        w.gather(1, Resource::Water, 5).unwrap();
        w.deposit(1, c, Resource::Water, 5).unwrap();
        w.set_rationing_v15(true).unwrap();
        let h = w.hash().unwrap();
        w.save_checkpoint_v15(&d.0).unwrap();
        w.advance(1, u32::MAX).unwrap();
        assert_eq!(w.ration_summary_v15().unwrap().consumed, [1, 1, 0]);
        let s = w.save_checkpoint_v15(&d.0).unwrap();
        assert_eq!(
            WorldV3::load_checkpoint_v15(&d.0)
                .unwrap()
                .0
                .hash()
                .unwrap(),
            w.hash().unwrap()
        );
        std::fs::write(
            d.0.join(FORMAT16_SPATIAL15.slots[s.slot as usize]),
            b"damaged",
        )
        .unwrap();
        let (prior, r) = WorldV3::load_checkpoint_v15(&d.0).unwrap();
        assert!(r.invalid_peer);
        assert_eq!(prior.hash().unwrap(), h);
        assert_eq!(prior.settlement(c).unwrap().stock(Resource::Food), 5);
        assert_eq!(prior.ration_summary_v15().unwrap().issued, [0; 3]);
        assert_eq!(
            WorldV3::load_checkpoint_v14(&d.0)
                .unwrap()
                .0
                .hash()
                .unwrap(),
            old.hash().unwrap()
        );
    }
    // Insert inside last spatial11_checkpoint_tests module (existing Temp helper).
    #[test]
    fn finite_shelter_v16_checkpoint_recovers_prior_claim_history() {
        let d = Temp::new();
        let old = WorldV3::canonical_v15(7);
        old.save_checkpoint_v15(&d.0).unwrap();
        assert!(matches!(
            WorldV3::load_checkpoint_v16(&d.0),
            Err(CheckpointErrorV9::NoValidGeneration)
        ));
        let mut w = WorldV3::synthetic_region_v16(7, 4).unwrap();
        let c = w.establish_settlement(1, "Shelter").unwrap();
        for id in 2..=4 {
            let _ = w.invite_member(c, id).unwrap();
        }
        for (r, n) in [
            (Resource::Wood, 10),
            (Resource::Stone, 4),
            (Resource::Fiber, 2),
        ] {
            w.gather(1, r, n).unwrap();
            w.deposit(1, c, r, n).unwrap();
        }
        w.propose_structure(1, c, StructureKind::BasicShelter)
            .unwrap();
        for _ in 0..150 {
            if w.settlement(c).unwrap().has_shelter() {
                break;
            }
            w.advance(1, u32::MAX).unwrap();
        }
        assert!(w.settlement(c).unwrap().has_shelter());
        let p = w.settlement(c).unwrap().position();
        for _ in 0..8 {
            let actor = w.spawn_synthetic(SpeciesId::Human, 25, p).unwrap();
            if w.invite_member(c, actor).unwrap() {
                w.entities.get_mut(&actor).unwrap().health = 75;
            }
        }
        w.set_finite_shelter_v16(true).unwrap();
        let h = w.hash().unwrap();
        w.save_checkpoint_v16(&d.0).unwrap();
        w.advance(1, u32::MAX).unwrap();
        assert!(w.shelter_summary_v16().unwrap().total_protected_days > 0);
        let s = w.save_checkpoint_v16(&d.0).unwrap();
        assert_eq!(
            WorldV3::load_checkpoint_v16(&d.0)
                .unwrap()
                .0
                .hash()
                .unwrap(),
            w.hash().unwrap()
        );
        std::fs::write(
            d.0.join(FORMAT17_SPATIAL16.slots[s.slot as usize]),
            b"damaged",
        )
        .unwrap();
        let (prior, r) = WorldV3::load_checkpoint_v16(&d.0).unwrap();
        assert!(r.invalid_peer);
        assert_eq!(prior.hash().unwrap(), h);
        assert!(prior.settlement(c).unwrap().has_shelter());
        assert_eq!(prior.shelter_summary_v16().unwrap().total_protected_days, 0);
        assert_eq!(
            WorldV3::load_checkpoint_v15(&d.0)
                .unwrap()
                .0
                .hash()
                .unwrap(),
            old.hash().unwrap()
        );
    }
}
