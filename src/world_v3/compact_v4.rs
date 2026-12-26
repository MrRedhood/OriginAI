//! v4 streaming compressed snapshots, using the system zlib on host/Android.
//! Container: 8-byte magic/version, zlib stream, LE raw and compressed lengths,
//! 32-byte SHA256 of raw snapshot. Snapshot also contains authoritative state hash.
//! Compression bytes may vary by zlib version; canonical state hash does not.
use super::*;
use sha2::{Digest, Sha256};
use std::{
    ffi::c_void,
    fs::File,
    io::{self, BufReader, BufWriter, Read, Write},
    path::Path,
    ptr::NonNull,
};

pub const COMPACT_MAGIC_V4: [u8; 8] = *b"OAI4Z\0\x01\0";
pub const COMPACT_MAGIC_V5: [u8; 8] = *b"OAI5Z\0\x01\0";
pub const COMPACT_MAGIC_V6: [u8; 8] = *b"OAI6Z\0\x01\0";
pub const COMPACT_MAGIC_V7: [u8; 8] = *b"OAI7Z\0\x01\0";
pub const COMPACT_MAGIC_V8: [u8; 8] = *b"OAI8Z\0\x01\0";
pub const COMPACT_MAGIC_V9: [u8; 8] = *b"OAI9Z\0\x01\0";
pub const COMPACT_MAGIC_V10: [u8; 8] = *b"OAI10Z\0\x01";
pub const MAX_COMPACT_BYTES_V4: usize = 64 * 1024 * 1024;
pub const MAX_RAW_COMPACT_BYTES_V4: u64 = 512 * 1024 * 1024;
const TRAILER: usize = 48;
const BUFFER: usize = 32 * 1024;
#[repr(C)]
struct Step {
    consumed: u32,
    produced: u32,
    status: u32,
}
unsafe extern "C" {
    fn originai_compact_v4_create(mode: u32) -> *mut c_void;
    fn originai_compact_v4_destroy(context: *mut c_void);
    fn originai_compact_v4_step(
        context: *mut c_void,
        input: *const u8,
        input_len: u32,
        output: *mut u8,
        output_len: u32,
        finish: u32,
    ) -> Step;
}
struct Engine(NonNull<c_void>);
impl Engine {
    fn new(mode: u32) -> io::Result<Self> {
        // SAFETY: scalar mode selects a native opaque owned stream.
        NonNull::new(unsafe { originai_compact_v4_create(mode) })
            .map(Self)
            .ok_or_else(|| io::Error::other("compression initialization failed"))
    }
    fn step(&mut self, input: &[u8], output: &mut [u8], finish: bool) -> io::Result<Step> {
        let in_len =
            u32::try_from(input.len()).map_err(|_| io::Error::other("oversized codec input"))?;
        let out_len =
            u32::try_from(output.len()).map_err(|_| io::Error::other("oversized codec output"))?;
        // SAFETY: native module borrows disjoint slices only for this call, no pointers retained.
        let r = unsafe {
            originai_compact_v4_step(
                self.0.as_ptr(),
                input.as_ptr(),
                in_len,
                output.as_mut_ptr(),
                out_len,
                u32::from(finish),
            )
        };
        if r.consumed > in_len || r.produced > out_len || r.status > 1 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "codec rejected stream",
            ));
        }
        Ok(r)
    }
}
impl Drop for Engine {
    fn drop(&mut self) {
        unsafe { originai_compact_v4_destroy(self.0.as_ptr()) };
    }
}
fn too_large() -> io::Error {
    io::Error::new(io::ErrorKind::FileTooLarge, "compact snapshot size limit")
}
fn bad() -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        "malformed or truncated compact snapshot",
    )
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CompactMetricsV4 {
    pub raw_bytes: u64,
    pub compressed_bytes: u64,
    pub container_bytes: u64,
}
struct Encoder<'a, W: Write> {
    sink: &'a mut W,
    engine: Engine,
    raw: u64,
    compressed: u64,
    hash: Sha256,
}
impl<'a, W: Write> Encoder<'a, W> {
    fn new(sink: &'a mut W, magic: &[u8; 8]) -> io::Result<Self> {
        let engine = Engine::new(
            if magic == &COMPACT_MAGIC_V10
                || magic == &COMPACT_DICTIONARY_MAGIC_V11
                || magic == &COMPACT_MAGIC_V11
                || magic == &COMPACT_MAGIC_V12
                || magic == &COMPACT_MAGIC_V13
                || magic == &COMPACT_MAGIC_V14
                || magic == &COMPACT_MAGIC_V15
                || magic == &COMPACT_MAGIC_V16
                || magic == &COMPACT_MAGIC_V17
                || magic == &COMPACT_MAGIC_V18
                || magic == &COMPACT_MAGIC_V19
                || magic == &COMPACT_MAGIC_V20
            {
                2
            } else {
                0
            },
        )?;
        sink.write_all(magic)?;
        Ok(Self {
            sink,
            engine,
            raw: 0,
            compressed: 0,
            hash: Sha256::new(),
        })
    }
    fn emit(&mut self, bytes: &[u8]) -> io::Result<()> {
        let new = self
            .compressed
            .checked_add(bytes.len() as u64)
            .ok_or_else(too_large)?;
        if new > MAX_COMPACT_BYTES_V4 as u64 - (COMPACT_MAGIC_V4.len() + TRAILER) as u64 {
            return Err(io::Error::new(
                io::ErrorKind::FileTooLarge,
                "compact compressed size limit exceeded",
            ));
        }
        self.sink.write_all(bytes)?;
        self.compressed = new;
        Ok(())
    }
    fn finish(mut self) -> io::Result<CompactMetricsV4> {
        let mut out = [0u8; BUFFER];
        loop {
            let r = self.engine.step(&[], &mut out, true)?;
            self.emit(&out[..r.produced as usize])?;
            if r.status == 1 {
                break;
            }
            if r.produced == 0 {
                return Err(bad());
            }
        }
        let digest = self.hash.finalize();
        self.sink.write_all(&self.raw.to_le_bytes())?;
        self.sink.write_all(&self.compressed.to_le_bytes())?;
        self.sink.write_all(&digest)?;
        self.sink.flush()?;
        Ok(CompactMetricsV4 {
            raw_bytes: self.raw,
            compressed_bytes: self.compressed,
            container_bytes: self.compressed + (COMPACT_MAGIC_V4.len() + TRAILER) as u64,
        })
    }
}
impl<W: Write> Write for Encoder<'_, W> {
    fn write(&mut self, input: &[u8]) -> io::Result<usize> {
        if input.is_empty() {
            return Ok(0);
        }
        let input = &input[..input.len().min(BUFFER * 2)];
        let raw = self
            .raw
            .checked_add(input.len() as u64)
            .ok_or_else(too_large)?;
        if raw > MAX_RAW_COMPACT_BYTES_V4 {
            return Err(io::Error::new(
                io::ErrorKind::FileTooLarge,
                "compact raw size limit exceeded",
            ));
        }
        let mut out = [0u8; BUFFER];
        let mut at = 0;
        while at < input.len() {
            let r = self.engine.step(&input[at..], &mut out, false)?;
            if r.status != 0 || (r.consumed == 0 && r.produced == 0) {
                return Err(bad());
            }
            self.emit(&out[..r.produced as usize])?;
            at += r.consumed as usize;
        }
        self.hash.update(input);
        self.raw = raw;
        Ok(input.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        self.sink.flush()
    }
}
struct Decoder<'a> {
    data: &'a [u8],
    engine: Engine,
    offset: usize,
    raw: u64,
    declared: u64,
    checksum: [u8; 32],
    hash: Sha256,
    finished: bool,
}
impl<'a> Decoder<'a> {
    fn new(container: &'a [u8], magic: &[u8; 8]) -> io::Result<Self> {
        if container.len() > MAX_COMPACT_BYTES_V4 {
            return Err(too_large());
        }
        if container.len() <= COMPACT_MAGIC_V4.len() + TRAILER || !container.starts_with(magic) {
            return Err(bad());
        }
        let tail = container.len() - TRAILER;
        let declared = u64::from_le_bytes(container[tail..tail + 8].try_into().map_err(|_| bad())?);
        let zipped = u64::from_le_bytes(
            container[tail + 8..tail + 16]
                .try_into()
                .map_err(|_| bad())?,
        );
        let checksum = container[tail + 16..].try_into().map_err(|_| bad())?;
        let data = &container[COMPACT_MAGIC_V4.len()..tail];
        if declared == 0 || zipped != data.len() as u64 {
            return Err(bad());
        }
        if declared > MAX_RAW_COMPACT_BYTES_V4 {
            return Err(too_large());
        }
        Ok(Self {
            data,
            engine: Engine::new(1)?,
            offset: 0,
            raw: 0,
            declared,
            checksum,
            hash: Sha256::new(),
            finished: false,
        })
    }
}
impl Read for Decoder<'_> {
    fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
        if out.is_empty() || self.finished {
            return Ok(0);
        }
        let limit = out.len().min(BUFFER * 2);
        loop {
            let end = (self.offset + BUFFER * 2).min(self.data.len());
            let r = self
                .engine
                .step(&self.data[self.offset..end], &mut out[..limit], false)?;
            self.offset += r.consumed as usize;
            self.raw = self
                .raw
                .checked_add(u64::from(r.produced))
                .ok_or_else(too_large)?;
            if self.raw > self.declared || self.raw > MAX_RAW_COMPACT_BYTES_V4 {
                return Err(too_large());
            }
            self.hash.update(&out[..r.produced as usize]);
            if r.status == 1 {
                let digest: [u8; 32] = self.hash.clone().finalize().into();
                if self.offset != self.data.len()
                    || self.raw != self.declared
                    || digest != self.checksum
                {
                    return Err(bad());
                }
                self.finished = true;
            }
            if self.finished || r.produced > 0 {
                return Ok(r.produced as usize);
            }
            if r.consumed == 0 {
                return Err(bad());
            }
        }
    }
}
fn encode_error(e: io::Error) -> V3Error {
    if e.kind() == io::ErrorKind::FileTooLarge {
        V3Error::Capacity
    } else {
        V3Error::BadSave
    }
}
impl WorldV3 {
    /// Write bounded compressed snapshot to caller-provided sink without a raw
    /// JSON allocation. A two-pass state traversal computes the canonical hash
    /// then serializes the snapshot into 64KiB compression input blocks.
    pub fn write_compact_v4(&self, sink: &mut impl Write) -> io::Result<CompactMetricsV4> {
        self.write_compact_version(sink, 4, &COMPACT_MAGIC_V4)
    }
    pub fn write_compact_v5(&self, sink: &mut impl Write) -> io::Result<CompactMetricsV4> {
        self.write_compact_version(sink, 5, &COMPACT_MAGIC_V5)
    }
    pub fn write_compact_v6(&self, sink: &mut impl Write) -> io::Result<CompactMetricsV4> {
        self.write_compact_version(sink, 6, &COMPACT_MAGIC_V6)
    }
    pub fn write_compact_v7(&self, sink: &mut impl Write) -> io::Result<CompactMetricsV4> {
        self.write_compact_version(sink, 7, &COMPACT_MAGIC_V7)
    }
    pub fn write_compact_v8(&self, sink: &mut impl Write) -> io::Result<CompactMetricsV4> {
        self.write_compact_version(sink, 8, &COMPACT_MAGIC_V8)
    }
    pub fn write_compact_v9(&self, sink: &mut impl Write) -> io::Result<CompactMetricsV4> {
        self.write_compact_version(sink, 9, &COMPACT_MAGIC_V9)
    }
    pub fn write_compact_v10(&self, sink: &mut impl Write) -> io::Result<CompactMetricsV4> {
        self.write_compact_version(sink, 10, &COMPACT_MAGIC_V10)
    }
    fn write_compact_version(
        &self,
        sink: &mut impl Write,
        version: u32,
        magic: &[u8; 8],
    ) -> io::Result<CompactMetricsV4> {
        if self.spatial_version() != version {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "compact format requires matching spatial version",
            ));
        }
        let hash = self.hash().map_err(|_| bad())?;
        let mut enc = Encoder::new(sink, magic)?;
        {
            let mut buffered = BufWriter::with_capacity(BUFFER * 2, &mut enc);
            let snapshot = SnapshotV3Ref {
                version,
                state: self,
                hash,
            };
            if let Err(e) = serde_json::to_writer(&mut buffered, &snapshot) {
                // serde preserves underlying io ErrorKind for size limits.
                return Err(io::Error::new(
                    e.io_error_kind().unwrap_or(io::ErrorKind::InvalidData),
                    e,
                ));
            }
            buffered.flush()?;
        }
        enc.finish()
    }
    pub fn to_compact_v4(&self) -> Result<Vec<u8>, V3Error> {
        if self.spatial_version() != 4 {
            return Err(V3Error::Invalid);
        }
        let mut bytes = Vec::new();
        self.write_compact_v4(&mut bytes).map_err(encode_error)?;
        Ok(bytes)
    }
    pub fn to_compact_v5(&self) -> Result<Vec<u8>, V3Error> {
        if self.spatial_version() != 5 {
            return Err(V3Error::Invalid);
        }
        let mut bytes = Vec::new();
        self.write_compact_v5(&mut bytes).map_err(encode_error)?;
        Ok(bytes)
    }
    pub fn to_compact_v6(&self) -> Result<Vec<u8>, V3Error> {
        if self.spatial_version() != 6 {
            return Err(V3Error::Invalid);
        }
        let mut bytes = Vec::new();
        self.write_compact_v6(&mut bytes).map_err(encode_error)?;
        Ok(bytes)
    }
    pub fn to_compact_v7(&self) -> Result<Vec<u8>, V3Error> {
        if self.spatial_version() != 7 {
            return Err(V3Error::Invalid);
        }
        let mut bytes = Vec::new();
        self.write_compact_v7(&mut bytes).map_err(encode_error)?;
        Ok(bytes)
    }
    pub fn to_compact_v8(&self) -> Result<Vec<u8>, V3Error> {
        if self.spatial_version() != 8 {
            return Err(V3Error::Invalid);
        }
        let mut bytes = Vec::new();
        self.write_compact_v8(&mut bytes).map_err(encode_error)?;
        Ok(bytes)
    }
    pub fn to_compact_v9(&self) -> Result<Vec<u8>, V3Error> {
        if self.spatial_version() != 9 {
            return Err(V3Error::Invalid);
        }
        let mut bytes = Vec::new();
        self.write_compact_v9(&mut bytes).map_err(encode_error)?;
        Ok(bytes)
    }
    pub fn to_compact_v10(&self) -> Result<Vec<u8>, V3Error> {
        if self.spatial_version() != 10 {
            return Err(V3Error::Invalid);
        }
        let mut bytes = Vec::new();
        self.write_compact_v10(&mut bytes).map_err(encode_error)?;
        Ok(bytes)
    }
    /// Streaming decompression directly into typed state; neither raw JSON nor
    /// a second world is allocated. Compressed/raw lengths and two checksums
    /// must pass, and normal authoritative snapshot validation still applies.
    pub fn from_compact_v4(bytes: &[u8]) -> Result<Self, V3Error> {
        Self::from_compact_version(bytes, 4, &COMPACT_MAGIC_V4)
    }
    pub fn from_compact_v5(bytes: &[u8]) -> Result<Self, V3Error> {
        Self::from_compact_version(bytes, 5, &COMPACT_MAGIC_V5)
    }
    pub fn from_compact_v6(bytes: &[u8]) -> Result<Self, V3Error> {
        Self::from_compact_version(bytes, 6, &COMPACT_MAGIC_V6)
    }
    pub fn from_compact_v7(bytes: &[u8]) -> Result<Self, V3Error> {
        Self::from_compact_version(bytes, 7, &COMPACT_MAGIC_V7)
    }
    pub fn from_compact_v8(bytes: &[u8]) -> Result<Self, V3Error> {
        Self::from_compact_version(bytes, 8, &COMPACT_MAGIC_V8)
    }
    pub fn from_compact_v9(bytes: &[u8]) -> Result<Self, V3Error> {
        Self::from_compact_version(bytes, 9, &COMPACT_MAGIC_V9)
    }
    pub fn from_compact_v10(bytes: &[u8]) -> Result<Self, V3Error> {
        Self::from_compact_version(bytes, 10, &COMPACT_MAGIC_V10)
    }
    fn from_compact_version(bytes: &[u8], version: u32, magic: &[u8; 8]) -> Result<Self, V3Error> {
        let reader = Decoder::new(bytes, magic).map_err(encode_error)?;
        let mut buffered = BufReader::with_capacity(BUFFER * 2, reader);
        let snapshot: SnapshotV3 = serde_json::from_reader(&mut buffered).map_err(|e| {
            if e.io_error_kind() == Some(io::ErrorKind::FileTooLarge) {
                V3Error::Capacity
            } else {
                V3Error::BadSave
            }
        })?;
        let mut trailing = [0u8; 1];
        if buffered.read(&mut trailing).map_err(encode_error)? != 0
            || !buffered.get_ref().finished
            || snapshot.version != version
        {
            return Err(V3Error::BadSave);
        }
        Self::validate_snapshot(snapshot)
    }
    pub fn save_compact_atomic_v4(&self, path: &Path) -> io::Result<CompactMetricsV4> {
        self.save_compact_hook_v4(path, || ())
    }
    fn save_compact_hook_v4(
        &self,
        path: &Path,
        after_flush: impl FnOnce(),
    ) -> io::Result<CompactMetricsV4> {
        self.save_compact_hook_version(path, after_flush, 4, &COMPACT_MAGIC_V4)
    }
    pub fn save_compact_atomic_v5(&self, path: &Path) -> io::Result<CompactMetricsV4> {
        self.save_compact_hook_version(path, || (), 5, &COMPACT_MAGIC_V5)
    }
    pub fn save_compact_atomic_v6(&self, path: &Path) -> io::Result<CompactMetricsV4> {
        self.save_compact_hook_version(path, || (), 6, &COMPACT_MAGIC_V6)
    }
    pub fn save_compact_atomic_v7(&self, path: &Path) -> io::Result<CompactMetricsV4> {
        self.save_compact_hook_version(path, || (), 7, &COMPACT_MAGIC_V7)
    }
    pub fn save_compact_atomic_v8(&self, path: &Path) -> io::Result<CompactMetricsV4> {
        self.save_compact_hook_version(path, || (), 8, &COMPACT_MAGIC_V8)
    }
    pub fn save_compact_atomic_v9(&self, path: &Path) -> io::Result<CompactMetricsV4> {
        self.save_compact_hook_version(path, || (), 9, &COMPACT_MAGIC_V9)
    }
    pub fn save_compact_atomic_v10(&self, path: &Path) -> io::Result<CompactMetricsV4> {
        self.save_compact_hook_version(path, || (), 10, &COMPACT_MAGIC_V10)
    }
    fn save_compact_hook_version(
        &self,
        path: &Path,
        after_flush: impl FnOnce(),
        version: u32,
        magic: &[u8; 8],
    ) -> io::Result<CompactMetricsV4> {
        let dir = path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        let (temp, mut file) = super::persistence::create_temp(dir)?;
        let result = (|| {
            let metrics = self.write_compact_version(&mut file, version, magic)?;
            file.sync_all()?;
            after_flush();
            std::fs::rename(&temp, path)?;
            File::open(dir)?.sync_all()?;
            Ok(metrics)
        })();
        if result.is_err() {
            let _ = std::fs::remove_file(&temp);
        }
        result
    }
    pub fn load_compact_file_v4(path: &Path) -> io::Result<Self> {
        Self::load_compact_file_version(path, 4, &COMPACT_MAGIC_V4)
    }
    pub fn load_compact_file_v5(path: &Path) -> io::Result<Self> {
        Self::load_compact_file_version(path, 5, &COMPACT_MAGIC_V5)
    }
    pub fn load_compact_file_v6(path: &Path) -> io::Result<Self> {
        Self::load_compact_file_version(path, 6, &COMPACT_MAGIC_V6)
    }
    pub fn load_compact_file_v7(path: &Path) -> io::Result<Self> {
        Self::load_compact_file_version(path, 7, &COMPACT_MAGIC_V7)
    }
    pub fn load_compact_file_v8(path: &Path) -> io::Result<Self> {
        Self::load_compact_file_version(path, 8, &COMPACT_MAGIC_V8)
    }
    pub fn load_compact_file_v9(path: &Path) -> io::Result<Self> {
        Self::load_compact_file_version(path, 9, &COMPACT_MAGIC_V9)
    }
    pub fn load_compact_file_v10(path: &Path) -> io::Result<Self> {
        Self::load_compact_file_version(path, 10, &COMPACT_MAGIC_V10)
    }
    fn load_compact_file_version(path: &Path, version: u32, magic: &[u8; 8]) -> io::Result<Self> {
        let mut compressed = Vec::new();
        File::open(path)?
            .take(MAX_COMPACT_BYTES_V4 as u64 + 1)
            .read_to_end(&mut compressed)?;
        if compressed.len() > MAX_COMPACT_BYTES_V4 {
            return Err(too_large());
        }
        Self::from_compact_version(&compressed, version, magic)
            .map_err(|e| io::Error::other(format!("compact snapshot rejected: {e:?}")))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::process::Command;
    #[test]
    fn compact_roundtrip_same_state_and_partial_cursor_without_raw_buffer() {
        let mut w = WorldV3::synthetic_region_v4(19, 100).unwrap();
        w.advance(9, 173).unwrap();
        let hash = w.hash().unwrap();
        let bytes = w.to_compact_v4().unwrap();
        let plain = w.to_json().unwrap();
        assert!(bytes.len() < plain.len() / 2);
        let mut decoded = WorldV3::from_compact_v4(&bytes).unwrap();
        assert_eq!(decoded.hash().unwrap(), hash);
        assert_eq!(decoded.to_json().unwrap(), plain);
        assert_eq!(decoded.to_compact_v4().unwrap(), bytes);
        w.advance(0, u32::MAX).unwrap();
        decoded.advance(0, u32::MAX).unwrap();
        assert_eq!(w.hash().unwrap(), decoded.hash().unwrap());
        assert_eq!(WorldV3::canonical(7).to_compact_v4(), Err(V3Error::Invalid));
    }
    #[test]
    fn reject_corrupted_length_checksum_bomb_trailing_and_truncation() {
        let w = WorldV3::canonical_v4(7);
        let bytes = w.to_compact_v4().unwrap();
        for n in [0, 7, 8, bytes.len() / 2, bytes.len() - 1] {
            assert!(WorldV3::from_compact_v4(&bytes[..n]).is_err());
        }
        let mut bad = bytes.clone();
        bad[0] ^= 1;
        assert!(WorldV3::from_compact_v4(&bad).is_err());
        let mut bad = bytes.clone();
        let middle = bad.len() / 2;
        bad[middle] ^= 0x81;
        assert!(WorldV3::from_compact_v4(&bad).is_err());
        let mut bad = bytes.clone();
        let n = bad.len();
        bad[n - 1] ^= 1;
        assert!(WorldV3::from_compact_v4(&bad).is_err());
        let mut bomb = bytes.clone();
        let tail = bomb.len() - TRAILER;
        bomb[tail..tail + 8].copy_from_slice(&(MAX_RAW_COMPACT_BYTES_V4 + 1).to_le_bytes());
        assert!(matches!(
            WorldV3::from_compact_v4(&bomb),
            Err(V3Error::Capacity)
        ));
        // Valid raw digest and length, but a byte inserted after the zlib end
        // and length amended. Decoder must reject trailing compressed bytes.
        let mut trailing = bytes.clone();
        let tail = trailing.len() - TRAILER;
        let old = u64::from_le_bytes(trailing[tail + 8..tail + 16].try_into().unwrap());
        trailing.insert(tail, 0xaa);
        let new_tail = tail + 1;
        trailing[new_tail + 8..new_tail + 16].copy_from_slice(&(old + 1).to_le_bytes());
        assert!(WorldV3::from_compact_v4(&trailing).is_err());
        // Untrusted raw size must agree with actual inflated byte count, not only cap.
        let mut bad = bytes.clone();
        let tail = bad.len() - TRAILER;
        bad[tail..tail + 8].copy_from_slice(&1u64.to_le_bytes());
        assert!(WorldV3::from_compact_v4(&bad).is_err());
    }
    #[test]
    fn compact_interruption_helper() {
        let Some(path) = std::env::var_os("ORIGINAI_V4_INTERRUPTED_COMPACT") else {
            return;
        };
        let mut w = WorldV3::canonical_v4(7);
        w.advance(3, u32::MAX).unwrap();
        w.save_compact_hook_v4(Path::new(&path), || std::process::exit(74))
            .unwrap();
        panic!("interruption not reached");
    }
    #[test]
    fn compact_atomic_interrupted_write_preserves_previous_file() {
        let dir =
            std::env::temp_dir().join(format!("originai-v4-compact-test-{}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        let path = dir.join("world.oai4z");
        let mut w = WorldV3::canonical_v4(7);
        w.advance(1, u32::MAX).unwrap();
        let m = w.save_compact_atomic_v4(&path).unwrap();
        assert_eq!(std::fs::metadata(&path).unwrap().len(), m.container_bytes);
        assert_eq!(m.raw_bytes, w.to_json().unwrap().len() as u64);
        let hash = w.hash().unwrap();
        let result = Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "world_v3::compact_v4::tests::compact_interruption_helper",
                "--nocapture",
            ])
            .env("ORIGINAI_V4_INTERRUPTED_COMPACT", &path)
            .status()
            .unwrap();
        assert_eq!(result.code(), Some(74));
        assert_eq!(
            WorldV3::load_compact_file_v4(&path)
                .unwrap()
                .hash()
                .unwrap(),
            hash
        );
        w.advance(1, u32::MAX).unwrap();
        w.save_compact_atomic_v4(&path).unwrap();
        assert_eq!(
            WorldV3::load_compact_file_v4(&path)
                .unwrap()
                .hash()
                .unwrap(),
            w.hash().unwrap()
        );
        std::fs::remove_dir_all(dir).unwrap();
    }
}
// Add to compact_v4.rs after current WorldV3 impl and before/after tests.
// OAI11D is a persistence container version; it intentionally carries the
// original spatial-10 authoritative schema and its exact canonical JSON hash.
pub const COMPACT_DICTIONARY_MAGIC_V11: [u8; 8] = *b"OAI11D\0\x01";
pub const COMPACT_MAGIC_V11: [u8; 8] = *b"OAI12D\0\x01";
pub const COMPACT_MAGIC_V12: [u8; 8] = *b"OAI13D\0\x01";
pub const COMPACT_MAGIC_V13: [u8; 8] = *b"OAI14D\0\x01";
pub const COMPACT_MAGIC_V14: [u8; 8] = *b"OAI15D\0\x01";
pub const COMPACT_MAGIC_V15: [u8; 8] = *b"OAI16D\0\x01";
pub const COMPACT_MAGIC_V16: [u8; 8] = *b"OAI17D\0\x01";
pub const COMPACT_MAGIC_V17: [u8; 8] = *b"OAI18D\0\x01";
pub const COMPACT_MAGIC_V18: [u8; 8] = *b"OAI19D\0\x01";
pub const COMPACT_MAGIC_V19: [u8; 8] = *b"OAI20D\0\x01";
pub const COMPACT_MAGIC_V20: [u8; 8] = *b"OAI21D\0\x01";
impl WorldV3 {
    /// Bounded dictionary wire encoding with the existing compressed/raw caps.
    /// Canonical state hash is unchanged; encoder checksum covers dictionary JSON.
    pub fn write_compact_dictionary_v11(
        &self,
        sink: &mut impl Write,
    ) -> io::Result<CompactMetricsV4> {
        self.write_dictionary_version(sink, 10, &COMPACT_DICTIONARY_MAGIC_V11)
    }
    pub fn write_compact_v11(&self, sink: &mut impl Write) -> io::Result<CompactMetricsV4> {
        self.write_dictionary_version(sink, 11, &COMPACT_MAGIC_V11)
    }
    pub fn write_compact_v12(&self, sink: &mut impl Write) -> io::Result<CompactMetricsV4> {
        self.write_dictionary_version(sink, 12, &COMPACT_MAGIC_V12)
    }
    pub fn to_compact_v12(&self) -> Result<Vec<u8>, V3Error> {
        if self.spatial_version() != 12 {
            return Err(V3Error::Invalid);
        }
        let mut bytes = Vec::new();
        self.write_compact_v12(&mut bytes).map_err(encode_error)?;
        Ok(bytes)
    }
    pub fn from_compact_v12(bytes: &[u8]) -> Result<Self, V3Error> {
        Self::from_dictionary_version(bytes, 12, &COMPACT_MAGIC_V12)
    }
    pub fn save_compact_atomic_v12(&self, path: &Path) -> io::Result<CompactMetricsV4> {
        self.save_dictionary_atomic_for(path, 12, &COMPACT_MAGIC_V12)
    }
    pub fn load_compact_file_v12(path: &Path) -> io::Result<Self> {
        Self::load_dictionary_file_for(path, 12, &COMPACT_MAGIC_V12)
    }
    pub fn compact_preflight_spatial_v12(&self) -> Result<CompactPreflightV10, V3Error> {
        self.dictionary_preflight_for(12, &COMPACT_MAGIC_V12)
    }
    pub fn write_compact_v13(&self, sink: &mut impl Write) -> io::Result<CompactMetricsV4> {
        self.write_dictionary_version(sink, 13, &COMPACT_MAGIC_V13)
    }
    pub fn to_compact_v13(&self) -> Result<Vec<u8>, V3Error> {
        if self.spatial_version() != 13 {
            return Err(V3Error::Invalid);
        }
        let mut bytes = Vec::new();
        self.write_compact_v13(&mut bytes).map_err(encode_error)?;
        Ok(bytes)
    }
    pub fn from_compact_v13(bytes: &[u8]) -> Result<Self, V3Error> {
        Self::from_dictionary_version(bytes, 13, &COMPACT_MAGIC_V13)
    }
    pub fn save_compact_atomic_v13(&self, path: &Path) -> io::Result<CompactMetricsV4> {
        self.save_dictionary_atomic_for(path, 13, &COMPACT_MAGIC_V13)
    }
    pub fn load_compact_file_v13(path: &Path) -> io::Result<Self> {
        Self::load_dictionary_file_for(path, 13, &COMPACT_MAGIC_V13)
    }
    pub fn compact_preflight_spatial_v13(&self) -> Result<CompactPreflightV10, V3Error> {
        self.dictionary_preflight_for(13, &COMPACT_MAGIC_V13)
    }
    pub fn write_compact_v14(&self, sink: &mut impl Write) -> io::Result<CompactMetricsV4> {
        self.write_dictionary_version(sink, 14, &COMPACT_MAGIC_V14)
    }
    pub fn to_compact_v14(&self) -> Result<Vec<u8>, V3Error> {
        if self.spatial_version() != 14 {
            return Err(V3Error::Invalid);
        }
        let mut bytes = Vec::new();
        self.write_compact_v14(&mut bytes).map_err(encode_error)?;
        Ok(bytes)
    }
    pub fn from_compact_v14(bytes: &[u8]) -> Result<Self, V3Error> {
        Self::from_dictionary_version(bytes, 14, &COMPACT_MAGIC_V14)
    }
    pub fn save_compact_atomic_v14(&self, path: &Path) -> io::Result<CompactMetricsV4> {
        self.save_dictionary_atomic_for(path, 14, &COMPACT_MAGIC_V14)
    }
    pub fn load_compact_file_v14(path: &Path) -> io::Result<Self> {
        Self::load_dictionary_file_for(path, 14, &COMPACT_MAGIC_V14)
    }
    pub fn compact_preflight_spatial_v14(&self) -> Result<CompactPreflightV10, V3Error> {
        self.dictionary_preflight_for(14, &COMPACT_MAGIC_V14)
    }
    pub fn write_compact_v15(&self, sink: &mut impl Write) -> io::Result<CompactMetricsV4> {
        self.write_dictionary_version(sink, 15, &COMPACT_MAGIC_V15)
    }
    pub fn to_compact_v15(&self) -> Result<Vec<u8>, V3Error> {
        if self.spatial_version() != 15 {
            return Err(V3Error::Invalid);
        }
        let mut bytes = Vec::new();
        self.write_compact_v15(&mut bytes).map_err(encode_error)?;
        Ok(bytes)
    }
    pub fn from_compact_v15(bytes: &[u8]) -> Result<Self, V3Error> {
        Self::from_dictionary_version(bytes, 15, &COMPACT_MAGIC_V15)
    }
    pub fn save_compact_atomic_v15(&self, path: &Path) -> io::Result<CompactMetricsV4> {
        self.save_dictionary_atomic_for(path, 15, &COMPACT_MAGIC_V15)
    }
    pub fn load_compact_file_v15(path: &Path) -> io::Result<Self> {
        Self::load_dictionary_file_for(path, 15, &COMPACT_MAGIC_V15)
    }
    pub fn compact_preflight_spatial_v15(&self) -> Result<CompactPreflightV10, V3Error> {
        self.dictionary_preflight_for(15, &COMPACT_MAGIC_V15)
    }
    pub fn write_compact_v16(&self, sink: &mut impl Write) -> io::Result<CompactMetricsV4> {
        self.write_dictionary_version(sink, 16, &COMPACT_MAGIC_V16)
    }
    pub fn to_compact_v16(&self) -> Result<Vec<u8>, V3Error> {
        if self.spatial_version() != 16 {
            return Err(V3Error::Invalid);
        }
        let mut bytes = Vec::new();
        self.write_compact_v16(&mut bytes).map_err(encode_error)?;
        Ok(bytes)
    }
    pub fn from_compact_v16(bytes: &[u8]) -> Result<Self, V3Error> {
        Self::from_dictionary_version(bytes, 16, &COMPACT_MAGIC_V16)
    }
    pub fn save_compact_atomic_v16(&self, path: &Path) -> io::Result<CompactMetricsV4> {
        self.save_dictionary_atomic_for(path, 16, &COMPACT_MAGIC_V16)
    }
    pub fn load_compact_file_v16(path: &Path) -> io::Result<Self> {
        Self::load_dictionary_file_for(path, 16, &COMPACT_MAGIC_V16)
    }
    pub fn compact_preflight_spatial_v16(&self) -> Result<CompactPreflightV10, V3Error> {
        self.dictionary_preflight_for(16, &COMPACT_MAGIC_V16)
    }
    pub fn write_compact_v17(&self, sink: &mut impl Write) -> io::Result<CompactMetricsV4> {
        self.write_dictionary_version(sink, 17, &COMPACT_MAGIC_V17)
    }
    pub fn to_compact_v17(&self) -> Result<Vec<u8>, V3Error> {
        if self.spatial_version() != 17 {
            return Err(V3Error::Invalid);
        }
        let mut bytes = Vec::new();
        self.write_compact_v17(&mut bytes).map_err(encode_error)?;
        Ok(bytes)
    }
    pub fn from_compact_v17(bytes: &[u8]) -> Result<Self, V3Error> {
        Self::from_dictionary_version(bytes, 17, &COMPACT_MAGIC_V17)
    }
    pub fn save_compact_atomic_v17(&self, path: &Path) -> io::Result<CompactMetricsV4> {
        self.save_dictionary_atomic_for(path, 17, &COMPACT_MAGIC_V17)
    }
    pub fn load_compact_file_v17(path: &Path) -> io::Result<Self> {
        Self::load_dictionary_file_for(path, 17, &COMPACT_MAGIC_V17)
    }
    pub fn compact_preflight_spatial_v17(&self) -> Result<CompactPreflightV10, V3Error> {
        self.dictionary_preflight_for(17, &COMPACT_MAGIC_V17)
    }
    pub fn write_compact_v18(&self, sink: &mut impl Write) -> io::Result<CompactMetricsV4> {
        self.write_dictionary_version(sink, 18, &COMPACT_MAGIC_V18)
    }
    pub fn to_compact_v18(&self) -> Result<Vec<u8>, V3Error> {
        if self.spatial_version() != 18 {
            return Err(V3Error::Invalid);
        }
        let mut bytes = Vec::new();
        self.write_compact_v18(&mut bytes).map_err(encode_error)?;
        Ok(bytes)
    }
    pub fn from_compact_v18(bytes: &[u8]) -> Result<Self, V3Error> {
        Self::from_dictionary_version(bytes, 18, &COMPACT_MAGIC_V18)
    }
    pub fn save_compact_atomic_v18(&self, path: &Path) -> io::Result<CompactMetricsV4> {
        self.save_dictionary_atomic_for(path, 18, &COMPACT_MAGIC_V18)
    }
    pub fn load_compact_file_v18(path: &Path) -> io::Result<Self> {
        Self::load_dictionary_file_for(path, 18, &COMPACT_MAGIC_V18)
    }
    pub fn compact_preflight_spatial_v18(&self) -> Result<CompactPreflightV10, V3Error> {
        self.dictionary_preflight_for(18, &COMPACT_MAGIC_V18)
    }
    pub fn write_compact_v19(&self, sink: &mut impl Write) -> io::Result<CompactMetricsV4> {
        self.write_dictionary_version(sink, 19, &COMPACT_MAGIC_V19)
    }
    pub fn to_compact_v19(&self) -> Result<Vec<u8>, V3Error> {
        if self.spatial_version() != 19 {
            return Err(V3Error::Invalid);
        }
        let mut bytes = Vec::new();
        self.write_compact_v19(&mut bytes).map_err(encode_error)?;
        Ok(bytes)
    }
    pub fn from_compact_v19(bytes: &[u8]) -> Result<Self, V3Error> {
        Self::from_dictionary_version(bytes, 19, &COMPACT_MAGIC_V19)
    }
    pub fn save_compact_atomic_v19(&self, path: &Path) -> io::Result<CompactMetricsV4> {
        self.save_dictionary_atomic_for(path, 19, &COMPACT_MAGIC_V19)
    }
    pub fn load_compact_file_v19(path: &Path) -> io::Result<Self> {
        Self::load_dictionary_file_for(path, 19, &COMPACT_MAGIC_V19)
    }
    pub fn compact_preflight_spatial_v19(&self) -> Result<CompactPreflightV10, V3Error> {
        self.dictionary_preflight_for(19, &COMPACT_MAGIC_V19)
    }
    pub fn write_compact_v20(&self, sink: &mut impl Write) -> io::Result<CompactMetricsV4> {
        self.write_dictionary_version(sink, 20, &COMPACT_MAGIC_V20)
    }
    pub fn to_compact_v20(&self) -> Result<Vec<u8>, V3Error> {
        if self.spatial_version() != 20 {
            return Err(V3Error::Invalid);
        }
        let mut bytes = Vec::new();
        self.write_compact_v20(&mut bytes).map_err(encode_error)?;
        Ok(bytes)
    }
    pub fn from_compact_v20(bytes: &[u8]) -> Result<Self, V3Error> {
        Self::from_dictionary_version(bytes, 20, &COMPACT_MAGIC_V20)
    }
    pub fn save_compact_atomic_v20(&self, path: &Path) -> io::Result<CompactMetricsV4> {
        self.save_dictionary_atomic_for(path, 20, &COMPACT_MAGIC_V20)
    }
    pub fn load_compact_file_v20(path: &Path) -> io::Result<Self> {
        Self::load_dictionary_file_for(path, 20, &COMPACT_MAGIC_V20)
    }
    pub fn compact_preflight_spatial_v20(&self) -> Result<CompactPreflightV10, V3Error> {
        self.dictionary_preflight_for(20, &COMPACT_MAGIC_V20)
    }
    fn write_dictionary_version(
        &self,
        sink: &mut impl Write,
        version: u32,
        magic: &[u8; 8],
    ) -> io::Result<CompactMetricsV4> {
        if self.spatial_version() != version {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "dictionary format requires matching spatial version",
            ));
        }
        let snapshot = SnapshotV3Ref {
            version,
            state: self,
            hash: self.hash().map_err(|_| bad())?,
        };
        let mut enc = Encoder::new(sink, magic)?;
        {
            let mut buffered = BufWriter::with_capacity(BUFFER * 2, &mut enc);
            if let Err(e) =
                super::wire_dictionary_v11::write_dictionary_json(&mut buffered, &snapshot)
            {
                return Err(io::Error::new(
                    e.io_error_kind().unwrap_or(io::ErrorKind::InvalidData),
                    e,
                ));
            }
            buffered.flush()?;
        }
        enc.finish()
    }
    pub fn to_compact_dictionary_v11(&self) -> Result<Vec<u8>, V3Error> {
        if self.spatial_version() != 10 {
            return Err(V3Error::Invalid);
        }
        let mut bytes = Vec::new();
        self.write_compact_dictionary_v11(&mut bytes)
            .map_err(encode_error)?;
        Ok(bytes)
    }
    pub fn to_compact_v11(&self) -> Result<Vec<u8>, V3Error> {
        if self.spatial_version() != 11 {
            return Err(V3Error::Invalid);
        }
        let mut bytes = Vec::new();
        self.write_compact_v11(&mut bytes).map_err(encode_error)?;
        Ok(bytes)
    }
    pub fn from_compact_dictionary_v11(bytes: &[u8]) -> Result<Self, V3Error> {
        Self::from_dictionary_version(bytes, 10, &COMPACT_DICTIONARY_MAGIC_V11)
    }
    pub fn from_compact_v11(bytes: &[u8]) -> Result<Self, V3Error> {
        Self::from_dictionary_version(bytes, 11, &COMPACT_MAGIC_V11)
    }
    fn from_dictionary_version(
        bytes: &[u8],
        version: u32,
        magic: &[u8; 8],
    ) -> Result<Self, V3Error> {
        let reader = Decoder::new(bytes, magic).map_err(encode_error)?;
        let mut buffered = BufReader::with_capacity(BUFFER * 2, reader);
        let snapshot: SnapshotV3 = super::wire_dictionary_v11::read_dictionary_json(&mut buffered)
            .map_err(|e| {
                if e.io_error_kind() == Some(io::ErrorKind::FileTooLarge) {
                    V3Error::Capacity
                } else {
                    V3Error::BadSave
                }
            })?;
        let mut trailing = [0u8; 1];
        if buffered.read(&mut trailing).map_err(encode_error)? != 0
            || !buffered.get_ref().finished
            || snapshot.version != version
        {
            return Err(V3Error::BadSave);
        }
        Self::validate_snapshot(snapshot)
    }
    /// Atomic single-file replacement; use two-generation checkpoint API for
    /// explicit durability-uncertain reporting and previous-generation recovery.
    pub fn save_compact_dictionary_atomic_v11(&self, path: &Path) -> io::Result<CompactMetricsV4> {
        self.save_dictionary_atomic_for(path, 10, &COMPACT_DICTIONARY_MAGIC_V11)
    }
    pub fn save_compact_atomic_v11(&self, path: &Path) -> io::Result<CompactMetricsV4> {
        self.save_dictionary_atomic_for(path, 11, &COMPACT_MAGIC_V11)
    }
    fn save_dictionary_atomic_for(
        &self,
        path: &Path,
        version: u32,
        magic: &[u8; 8],
    ) -> io::Result<CompactMetricsV4> {
        let dir = path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        let (temp, mut file) = super::persistence::create_temp(dir)?;
        let result = (|| {
            let m = self.write_dictionary_version(&mut file, version, magic)?;
            file.sync_all()?;
            drop(file);
            std::fs::rename(&temp, path)?;
            File::open(dir)?.sync_all()?;
            Ok(m)
        })();
        if result.is_err() {
            let _ = std::fs::remove_file(temp);
        }
        result
    }
    pub fn load_compact_dictionary_file_v11(path: &Path) -> io::Result<Self> {
        Self::load_dictionary_file_for(path, 10, &COMPACT_DICTIONARY_MAGIC_V11)
    }
    pub fn load_compact_file_v11(path: &Path) -> io::Result<Self> {
        Self::load_dictionary_file_for(path, 11, &COMPACT_MAGIC_V11)
    }
    fn load_dictionary_file_for(path: &Path, version: u32, magic: &[u8; 8]) -> io::Result<Self> {
        let mut bytes = Vec::new();
        File::open(path)?
            .take(MAX_COMPACT_BYTES_V4 as u64 + 1)
            .read_to_end(&mut bytes)?;
        if bytes.len() > MAX_COMPACT_BYTES_V4 {
            return Err(too_large());
        }
        Self::from_dictionary_version(&bytes, version, magic)
            .map_err(|e| io::Error::other(format!("dictionary snapshot rejected: {e:?}")))
    }
    pub fn dictionary_preflight_v11(&self) -> Result<CompactPreflightV10, V3Error> {
        self.dictionary_preflight_for(10, &COMPACT_DICTIONARY_MAGIC_V11)
    }
    pub fn compact_preflight_spatial_v11(&self) -> Result<CompactPreflightV10, V3Error> {
        self.dictionary_preflight_for(11, &COMPACT_MAGIC_V11)
    }
    fn dictionary_preflight_for(
        &self,
        version: u32,
        magic: &[u8; 8],
    ) -> Result<CompactPreflightV10, V3Error> {
        if self.spatial_version() != version {
            return Err(V3Error::Invalid);
        }
        Ok(
            match self.write_dictionary_version(&mut io::sink(), version, magic) {
                Ok(m) => CompactPreflightV10::Fits(m),
                Err(e) if e.kind() == io::ErrorKind::FileTooLarge => {
                    let msg = e.to_string();
                    if msg.starts_with("compact raw") {
                        CompactPreflightV10::RawLimit
                    } else if msg.starts_with("compact compressed") {
                        CompactPreflightV10::CompressedLimit
                    } else {
                        CompactPreflightV10::OtherLimit
                    }
                }
                Err(_) => CompactPreflightV10::EncodingFailure,
            },
        )
    }
}
#[cfg(test)]
mod dictionary_container_tests {
    use super::*;
    #[test]
    fn distinct_dictionary_container_preserves_actual_v10_hash_and_old_formats() {
        let mut a = WorldV3::synthetic_region_with_record_limit_v10(7, 64, 110_000).unwrap();
        a.advance(9, 31).unwrap();
        let h = a.hash().unwrap();
        let ordinary = a.to_compact_v10().unwrap();
        let wire = a.to_compact_dictionary_v11().unwrap();
        assert!(wire.starts_with(&COMPACT_DICTIONARY_MAGIC_V11));
        assert!(WorldV3::from_compact_v10(&wire).is_err());
        assert!(WorldV3::from_compact_dictionary_v11(&ordinary).is_err());
        assert!(WorldV3::canonical_v9(7)
            .to_compact_dictionary_v11()
            .is_err());
        let mut b = WorldV3::from_compact_dictionary_v11(&wire).unwrap();
        assert_eq!(b.spatial_version(), 10);
        assert_eq!(b.hash().unwrap(), h);
        assert_eq!(b.to_json().unwrap(), a.to_json().unwrap());
        // Earlier valid OAI10Z bytes exactly preserved through new-format decode.
        assert_eq!(b.to_compact_v10().unwrap(), ordinary);
        let CompactPreflightV10::Fits(m) = a.dictionary_preflight_v11().unwrap() else {
            panic!("small fixture fits")
        };
        assert_eq!(m.raw_bytes, a.dictionary_raw_bytes_v11().unwrap());
        assert_eq!(m.container_bytes, wire.len() as u64);
        a.advance(0, u32::MAX).unwrap();
        b.advance(0, u32::MAX).unwrap();
        assert_eq!(a.hash().unwrap(), b.hash().unwrap());
    }
    #[test]
    fn dictionary_container_checksum_bounds_trailing_and_truncation() {
        let w = WorldV3::canonical_v10(7);
        let bytes = w.to_compact_dictionary_v11().unwrap();
        for n in [0, 7, 8, bytes.len() / 2, bytes.len() - 1] {
            assert!(WorldV3::from_compact_dictionary_v11(&bytes[..n]).is_err());
        }
        let mut corrupt = bytes.clone();
        let end = corrupt.len() - 1;
        corrupt[end] ^= 1;
        assert!(WorldV3::from_compact_dictionary_v11(&corrupt).is_err());
        let mut trailing = bytes.clone();
        trailing.push(0);
        assert!(WorldV3::from_compact_dictionary_v11(&trailing).is_err());
        let mut bomb = bytes.clone();
        let tail = bomb.len() - TRAILER;
        bomb[tail..tail + 8].copy_from_slice(&(MAX_RAW_COMPACT_BYTES_V4 + 1).to_le_bytes());
        assert!(WorldV3::from_compact_dictionary_v11(&bomb).is_err());
        let mut tampered = bytes;
        let mid = tampered.len() / 2;
        tampered[mid] ^= 0x80;
        assert!(WorldV3::from_compact_dictionary_v11(&tampered).is_err());
    }
}
