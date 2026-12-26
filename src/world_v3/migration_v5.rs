//! Explicit version 5 boundary upgrade; never modifies the caller's save.
use super::*;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MigrationV5Error {
    BadSave,
    AlreadyModern,
    UnsafeBoundary,
    NonSpatialHistory,
    NotCanonical,
    Capacity,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MigrationReceiptV5 {
    pub source_version: u32,
    pub spatial_version: u32,
    pub source_hash: String,
    pub spatial_hash: String,
    pub completed_day: u32,
    pub pending_days: u32,
    pub entity_records: u32,
    pub initialized_positions: bool,
}
fn map(e: V3Error) -> MigrationV5Error {
    match e {
        V3Error::Capacity => MigrationV5Error::Capacity,
        V3Error::Busy | V3Error::Invalid => MigrationV5Error::UnsafeBoundary,
        _ => MigrationV5Error::BadSave,
    }
}
pub fn migrate_to_v5(bytes: &[u8]) -> Result<(WorldV3, MigrationReceiptV5), MigrationV5Error> {
    if bytes.starts_with(&COMPACT_MAGIC_V5) {
        WorldV3::from_compact_v5(bytes).map_err(map)?;
        return Err(MigrationV5Error::AlreadyModern);
    }
    let parsed = if bytes.starts_with(&COMPACT_MAGIC_V4) {
        CompatibleWorld::Spatial(Box::new(WorldV3::from_compact_v4(bytes).map_err(map)?))
    } else {
        load_compatible_json(bytes).map_err(map)?
    };
    let (mut world, source_version, source_hash, initialized_positions) = match parsed {
        CompatibleWorld::Spatial(w) if w.spatial_version() == 5 => {
            return Err(MigrationV5Error::AlreadyModern)
        }
        CompatibleWorld::Spatial(w) if w.spatial_version() == 4 => {
            let hash = w.hash().map_err(map)?;
            (*w, 4, hash, false)
        }
        _ => {
            let (w, r) = migrate_to_v4(bytes).map_err(|e| match e {
                MigrationV4Error::InvalidSnapshot => MigrationV5Error::BadSave,
                MigrationV4Error::AlreadyModern => MigrationV5Error::AlreadyModern,
                MigrationV4Error::NotCanonical => MigrationV5Error::NotCanonical,
                MigrationV4Error::NonSpatialHistory => MigrationV5Error::NonSpatialHistory,
                MigrationV4Error::PartialSpatialDay => MigrationV5Error::UnsafeBoundary,
                MigrationV4Error::Capacity => MigrationV5Error::Capacity,
            })?;
            (w, r.source_version, r.source_hash, r.initialized_positions)
        }
    };
    world.enable_v5().map_err(map)?;
    if !world.valid() {
        return Err(MigrationV5Error::BadSave);
    }
    let receipt = MigrationReceiptV5 {
        source_version,
        spatial_version: 5,
        source_hash,
        spatial_hash: world.hash().map_err(map)?,
        completed_day: world.day,
        pending_days: world.pending_days,
        entity_records: world.entities.len() as u32,
        initialized_positions,
    };
    Ok((world, receipt))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn v4_compact_to_v5_preserves_progress_and_original_hash() {
        let mut old = WorldV3::canonical_v4(7);
        old.advance(8, u32::MAX).unwrap();
        old.advance(2, 0).unwrap();
        let bytes = old.to_compact_v4().unwrap();
        let before = old.hash().unwrap();
        let (v5, r) = migrate_to_v5(&bytes).unwrap();
        assert_eq!(
            (
                r.source_version,
                r.spatial_version,
                r.completed_day,
                r.pending_days
            ),
            (4, 5, 8, 2)
        );
        assert_eq!(r.source_hash, before);
        assert!(!r.initialized_positions);
        assert_eq!(v5.entities, old.entities);
        assert_eq!(v5.gathered, old.gathered);
        assert_eq!(old.to_compact_v4().unwrap(), bytes);
        assert_eq!(
            WorldV3::from_compact_v4(&bytes).unwrap().hash().unwrap(),
            before
        );
        let compact = v5.to_compact_v5().unwrap();
        assert!(compact.starts_with(&COMPACT_MAGIC_V5));
        assert!(WorldV3::from_compact_v4(&compact).is_err());
        assert!(WorldV3::from_compact_v5(&bytes).is_err());
        assert_eq!(
            WorldV3::from_compact_v5(&compact).unwrap().hash().unwrap(),
            r.spatial_hash
        );
        old.advance(0, 1).unwrap();
        assert!(matches!(
            migrate_to_v5(&old.to_json().unwrap()),
            Err(MigrationV5Error::UnsafeBoundary)
        ));
    }
    #[test]
    fn v5_compact_partial_survival_family_replay() {
        let mut w = WorldV3::synthetic_region_v5(31, 100).unwrap();
        w.advance(20, 137).unwrap();
        let compact = w.to_compact_v5().unwrap();
        assert!(compact.len() < w.to_json().unwrap().len() / 2);
        let mut resumed = WorldV3::from_compact_v5(&compact).unwrap();
        assert_eq!(resumed.hash().unwrap(), w.hash().unwrap());
        w.advance(0, u32::MAX).unwrap();
        resumed.advance(0, u32::MAX).unwrap();
        assert_eq!(resumed.hash().unwrap(), w.hash().unwrap());
        assert!(matches!(
            migrate_to_v5(&compact),
            Err(MigrationV5Error::AlreadyModern)
        ));
    }
}
