//! Explicit spatial20 upgrade, no invented earlier soil fertility history.
use super::*;
pub type MigrationV20Error = MigrationV19Error;
pub type MigrationReceiptV20 = MigrationReceiptV19;
fn map(e: V3Error) -> MigrationV20Error {
    match e {
        V3Error::Busy | V3Error::Invalid => MigrationV20Error::UnsafeBoundary,
        V3Error::Capacity => MigrationV20Error::Capacity,
        _ => MigrationV20Error::BadSave,
    }
}
pub fn migrate_to_v20(bytes: &[u8]) -> Result<(WorldV3, MigrationReceiptV20), MigrationV20Error> {
    if bytes.starts_with(&COMPACT_MAGIC_V20) {
        WorldV3::from_compact_v20(bytes).map_err(map)?;
        return Err(MigrationV20Error::AlreadyModern);
    }
    let parsed = if bytes.starts_with(&COMPACT_MAGIC_V19) {
        Some(CompatibleWorld::Spatial(Box::new(
            WorldV3::from_compact_v19(bytes).map_err(map)?,
        )))
    } else if bytes.starts_with(b"OAI") {
        None
    } else {
        Some(load_compatible_json(bytes).map_err(map)?)
    };
    let (mut w, source_version, source_hash, initialized_positions) = match parsed {
        Some(CompatibleWorld::Spatial(w)) if w.spatial_version() >= 20 => {
            return Err(MigrationV20Error::AlreadyModern)
        }
        Some(CompatibleWorld::Spatial(w)) if w.spatial_version() == 19 => {
            let hash = w.hash().map_err(map)?;
            (*w, 19, hash, false)
        }
        _ => {
            let (w, r) = migrate_to_v19(bytes)?;
            (w, r.source_version, r.source_hash, r.initialized_positions)
        }
    };
    w.enable_v20().map_err(map)?;
    if !w.valid() {
        return Err(MigrationV20Error::BadSave);
    }
    let r = MigrationReceiptV20 {
        source_version,
        spatial_version: 20,
        source_hash,
        spatial_hash: w.hash().map_err(map)?,
        completed_day: w.day,
        pending_days: w.pending_days,
        entity_records: w.entities.len() as u32,
        initialized_positions,
    };
    Ok((w, r))
}
