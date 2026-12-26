//! Explicit spatial16 upgrade, no invented earlier shelter use history.
use super::*;
pub type MigrationV16Error = MigrationV15Error;
pub type MigrationReceiptV16 = MigrationReceiptV15;
fn map(e: V3Error) -> MigrationV16Error {
    match e {
        V3Error::Busy | V3Error::Invalid => MigrationV16Error::UnsafeBoundary,
        V3Error::Capacity => MigrationV16Error::Capacity,
        _ => MigrationV16Error::BadSave,
    }
}
pub fn migrate_to_v16(bytes: &[u8]) -> Result<(WorldV3, MigrationReceiptV16), MigrationV16Error> {
    if bytes.starts_with(&COMPACT_MAGIC_V16) {
        WorldV3::from_compact_v16(bytes).map_err(map)?;
        return Err(MigrationV16Error::AlreadyModern);
    }
    let parsed = if bytes.starts_with(&COMPACT_MAGIC_V15) {
        Some(CompatibleWorld::Spatial(Box::new(
            WorldV3::from_compact_v15(bytes).map_err(map)?,
        )))
    } else if bytes.starts_with(b"OAI") {
        None
    } else {
        Some(load_compatible_json(bytes).map_err(map)?)
    };
    let (mut w, source_version, source_hash, initialized_positions) = match parsed {
        Some(CompatibleWorld::Spatial(w)) if w.spatial_version() >= 16 => {
            return Err(MigrationV16Error::AlreadyModern)
        }
        Some(CompatibleWorld::Spatial(w)) if w.spatial_version() == 15 => {
            let hash = w.hash().map_err(map)?;
            (*w, 15, hash, false)
        }
        _ => {
            let (w, r) = migrate_to_v15(bytes)?;
            (w, r.source_version, r.source_hash, r.initialized_positions)
        }
    };
    w.enable_v16().map_err(map)?;
    if !w.valid() {
        return Err(MigrationV16Error::BadSave);
    }
    let r = MigrationReceiptV16 {
        source_version,
        spatial_version: 16,
        source_hash,
        spatial_hash: w.hash().map_err(map)?,
        completed_day: w.day,
        pending_days: w.pending_days,
        entity_records: w.entities.len() as u32,
        initialized_positions,
    };
    Ok((w, r))
}
