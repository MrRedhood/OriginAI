//! Stream compact JSON hashing and strictly cap serialization bytes.
//! Same serializer/field order as original v3; no whole-world clone needed.
use super::V3Error;
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::io::{self, Write};

struct HashWriter(Sha256);
impl Write for HashWriter {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.update(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
pub(super) fn hash_serializable(value: &impl Serialize) -> Result<String, V3Error> {
    let mut writer = HashWriter(Sha256::new());
    serde_json::to_writer(&mut writer, value).map_err(|_| V3Error::BadSave)?;
    Ok(writer
        .0
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect())
}

struct LimitedWriter {
    bytes: Vec<u8>,
    limit: usize,
    limit_hit: bool,
}
impl Write for LimitedWriter {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        if bytes.len() > self.limit.saturating_sub(self.bytes.len()) {
            self.limit_hit = true;
            return Err(io::Error::other("snapshot byte limit"));
        }
        let needed = self.bytes.len() + bytes.len();
        if needed > self.bytes.capacity() {
            let target = self
                .bytes
                .capacity()
                .saturating_mul(2)
                .max(needed)
                .min(self.limit);
            if self
                .bytes
                .try_reserve_exact(target - self.bytes.len())
                .is_err()
            {
                self.limit_hit = true;
                return Err(io::Error::other("snapshot allocation failure"));
            }
        }
        self.bytes.extend_from_slice(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
pub(super) fn bounded_json(value: &impl Serialize, limit: usize) -> Result<Vec<u8>, V3Error> {
    let mut writer = LimitedWriter {
        bytes: Vec::new(),
        limit,
        limit_hit: false,
    };
    match serde_json::to_writer(&mut writer, value) {
        Ok(()) => Ok(writer.bytes),
        Err(_) if writer.limit_hit => Err(V3Error::Capacity),
        Err(_) => Err(V3Error::BadSave),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stream_hash_matches_compact_json_bytes() {
        let value = (3, [1u64, 2, 3], "seeded");
        let raw = serde_json::to_vec(&value).unwrap();
        let expected: String = Sha256::digest(&raw)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        assert_eq!(hash_serializable(&value).unwrap(), expected);
        assert_eq!(bounded_json(&value, raw.len()).unwrap(), raw);
        assert_eq!(bounded_json(&value, raw.len() - 1), Err(V3Error::Capacity));
    }
}
