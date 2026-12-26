//! Explicit spatial17 upgrade, no invented earlier technical diffusion history.
use super::*;
pub type MigrationV17Error = MigrationV16Error;
pub type MigrationReceiptV17 = MigrationReceiptV16;
fn map(e: V3Error) -> MigrationV17Error {
    match e {
        V3Error::Busy | V3Error::Invalid => MigrationV17Error::UnsafeBoundary,
        V3Error::Capacity => MigrationV17Error::Capacity,
        _ => MigrationV17Error::BadSave,
    }
}
pub fn migrate_to_v17(bytes: &[u8]) -> Result<(WorldV3, MigrationReceiptV17), MigrationV17Error> {
    if bytes.starts_with(&COMPACT_MAGIC_V17) {
        WorldV3::from_compact_v17(bytes).map_err(map)?;
        return Err(MigrationV17Error::AlreadyModern);
    }
    let parsed = if bytes.starts_with(&COMPACT_MAGIC_V16) {
        Some(CompatibleWorld::Spatial(Box::new(
            WorldV3::from_compact_v16(bytes).map_err(map)?,
        )))
    } else if bytes.starts_with(b"OAI") {
        None
    } else {
        Some(load_compatible_json(bytes).map_err(map)?)
    };
    let (mut w, source_version, source_hash, initialized_positions) = match parsed {
        Some(CompatibleWorld::Spatial(w)) if w.spatial_version() >= 17 => {
            return Err(MigrationV17Error::AlreadyModern)
        }
        Some(CompatibleWorld::Spatial(w)) if w.spatial_version() == 16 => {
            let hash = w.hash().map_err(map)?;
            (*w, 16, hash, false)
        }
        _ => {
            let (w, r) = migrate_to_v16(bytes)?;
            (w, r.source_version, r.source_hash, r.initialized_positions)
        }
    };
    w.enable_v17().map_err(map)?;
    if !w.valid() {
        return Err(MigrationV17Error::BadSave);
    }
    let r = MigrationReceiptV17 {
        source_version,
        spatial_version: 17,
        source_hash,
        spatial_hash: w.hash().map_err(map)?,
        completed_day: w.day,
        pending_days: w.pending_days,
        entity_records: w.entities.len() as u32,
        initialized_positions,
    };
    Ok((w, r))
}
