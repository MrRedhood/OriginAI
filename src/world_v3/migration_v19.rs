//! Explicit spatial19 upgrade, no invented earlier work proficiency history.
use super::*;
pub type MigrationV19Error = MigrationV18Error;
pub type MigrationReceiptV19 = MigrationReceiptV18;
fn map(e: V3Error) -> MigrationV19Error {
    match e {
        V3Error::Busy | V3Error::Invalid => MigrationV19Error::UnsafeBoundary,
        V3Error::Capacity => MigrationV19Error::Capacity,
        _ => MigrationV19Error::BadSave,
    }
}
pub fn migrate_to_v19(bytes: &[u8]) -> Result<(WorldV3, MigrationReceiptV19), MigrationV19Error> {
    if bytes.starts_with(&COMPACT_MAGIC_V19) {
        WorldV3::from_compact_v19(bytes).map_err(map)?;
        return Err(MigrationV19Error::AlreadyModern);
    }
    let parsed = if bytes.starts_with(&COMPACT_MAGIC_V18) {
        Some(CompatibleWorld::Spatial(Box::new(
            WorldV3::from_compact_v18(bytes).map_err(map)?,
        )))
    } else if bytes.starts_with(b"OAI") {
        None
    } else {
        Some(load_compatible_json(bytes).map_err(map)?)
    };
    let (mut w, source_version, source_hash, initialized_positions) = match parsed {
        Some(CompatibleWorld::Spatial(w)) if w.spatial_version() >= 19 => {
            return Err(MigrationV19Error::AlreadyModern)
        }
        Some(CompatibleWorld::Spatial(w)) if w.spatial_version() == 18 => {
            let hash = w.hash().map_err(map)?;
            (*w, 18, hash, false)
        }
        _ => {
            let (w, r) = migrate_to_v18(bytes)?;
            (w, r.source_version, r.source_hash, r.initialized_positions)
        }
    };
    w.enable_v19().map_err(map)?;
    if !w.valid() {
        return Err(MigrationV19Error::BadSave);
    }
    let r = MigrationReceiptV19 {
        source_version,
        spatial_version: 19,
        source_hash,
        spatial_hash: w.hash().map_err(map)?,
        completed_day: w.day,
        pending_days: w.pending_days,
        entity_records: w.entities.len() as u32,
        initialized_positions,
    };
    Ok((w, r))
}
