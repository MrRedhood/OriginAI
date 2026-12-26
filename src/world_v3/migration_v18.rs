//! Explicit spatial18 upgrade, no invented earlier observed-demand cargo history.
use super::*;
pub type MigrationV18Error = MigrationV17Error;
pub type MigrationReceiptV18 = MigrationReceiptV17;
fn map(e: V3Error) -> MigrationV18Error {
    match e {
        V3Error::Busy | V3Error::Invalid => MigrationV18Error::UnsafeBoundary,
        V3Error::Capacity => MigrationV18Error::Capacity,
        _ => MigrationV18Error::BadSave,
    }
}
pub fn migrate_to_v18(bytes: &[u8]) -> Result<(WorldV3, MigrationReceiptV18), MigrationV18Error> {
    if bytes.starts_with(&COMPACT_MAGIC_V18) {
        WorldV3::from_compact_v18(bytes).map_err(map)?;
        return Err(MigrationV18Error::AlreadyModern);
    }
    let parsed = if bytes.starts_with(&COMPACT_MAGIC_V17) {
        Some(CompatibleWorld::Spatial(Box::new(
            WorldV3::from_compact_v17(bytes).map_err(map)?,
        )))
    } else if bytes.starts_with(b"OAI") {
        None
    } else {
        Some(load_compatible_json(bytes).map_err(map)?)
    };
    let (mut w, source_version, source_hash, initialized_positions) = match parsed {
        Some(CompatibleWorld::Spatial(w)) if w.spatial_version() >= 18 => {
            return Err(MigrationV18Error::AlreadyModern)
        }
        Some(CompatibleWorld::Spatial(w)) if w.spatial_version() == 17 => {
            let hash = w.hash().map_err(map)?;
            (*w, 17, hash, false)
        }
        _ => {
            let (w, r) = migrate_to_v17(bytes)?;
            (w, r.source_version, r.source_hash, r.initialized_positions)
        }
    };
    w.enable_v18().map_err(map)?;
    if !w.valid() {
        return Err(MigrationV18Error::BadSave);
    }
    let r = MigrationReceiptV18 {
        source_version,
        spatial_version: 18,
        source_hash,
        spatial_hash: w.hash().map_err(map)?,
        completed_day: w.day,
        pending_days: w.pending_days,
        entity_records: w.entities.len() as u32,
        initialized_positions,
    };
    Ok((w, r))
}
