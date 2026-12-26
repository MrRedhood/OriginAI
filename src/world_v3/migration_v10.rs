//! Explicit v10 boundary upgrade. No shipments or reserved goods are invented.
use super::*;
pub type MigrationV10Error = MigrationV9Error;
pub type MigrationReceiptV10 = MigrationReceiptV9;
fn map(e: V3Error) -> MigrationV10Error {
    match e {
        V3Error::Busy | V3Error::Invalid => MigrationV10Error::UnsafeBoundary,
        V3Error::Capacity => MigrationV10Error::Capacity,
        _ => MigrationV10Error::BadSave,
    }
}
impl WorldV3 {
    pub fn canonical_v10(seed: u64) -> Self {
        let mut w = Self::canonical_v9(seed);
        w.cargo_v10 = Some(CargoBookV10::default());
        w
    }
    pub fn synthetic_region_v10(seed: u64, count: usize) -> Result<Self, V3Error> {
        let mut w = Self::synthetic_region_v9(seed, count)?;
        w.cargo_v10 = Some(CargoBookV10::default());
        Ok(w)
    }
    pub fn enable_v10(&mut self) -> Result<(), V3Error> {
        self.ensure_boundary()?;
        if self.spatial_version() != 9 {
            return Err(V3Error::Invalid);
        }
        self.cargo_v10 = Some(CargoBookV10::default());
        Ok(())
    }
}
pub fn migrate_to_v10(bytes: &[u8]) -> Result<(WorldV3, MigrationReceiptV10), MigrationV10Error> {
    if bytes.starts_with(&COMPACT_MAGIC_V10) {
        WorldV3::from_compact_v10(bytes).map_err(map)?;
        return Err(MigrationV10Error::AlreadyModern);
    }
    let parsed = if bytes.starts_with(&COMPACT_MAGIC_V9) {
        CompatibleWorld::Spatial(Box::new(WorldV3::from_compact_v9(bytes).map_err(map)?))
    } else if bytes.starts_with(&COMPACT_MAGIC_V8) {
        CompatibleWorld::Spatial(Box::new(WorldV3::from_compact_v8(bytes).map_err(map)?))
    } else if bytes.starts_with(&COMPACT_MAGIC_V7) {
        CompatibleWorld::Spatial(Box::new(WorldV3::from_compact_v7(bytes).map_err(map)?))
    } else if bytes.starts_with(&COMPACT_MAGIC_V6) {
        CompatibleWorld::Spatial(Box::new(WorldV3::from_compact_v6(bytes).map_err(map)?))
    } else if bytes.starts_with(&COMPACT_MAGIC_V5) {
        CompatibleWorld::Spatial(Box::new(WorldV3::from_compact_v5(bytes).map_err(map)?))
    } else if bytes.starts_with(&COMPACT_MAGIC_V4) {
        CompatibleWorld::Spatial(Box::new(WorldV3::from_compact_v4(bytes).map_err(map)?))
    } else {
        load_compatible_json(bytes).map_err(map)?
    };
    let (mut w, source_version, source_hash, initialized_positions) = match parsed {
        CompatibleWorld::Spatial(w) if w.spatial_version() >= 10 => {
            return Err(MigrationV10Error::AlreadyModern)
        }
        CompatibleWorld::Spatial(w) if w.spatial_version() == 9 => {
            let h = w.hash().map_err(map)?;
            (*w, 9, h, false)
        }
        _ => {
            let (w, r) = migrate_to_v9(bytes)?;
            (w, r.source_version, r.source_hash, r.initialized_positions)
        }
    };
    w.enable_v10().map_err(map)?;
    if !w.valid() {
        return Err(MigrationV10Error::BadSave);
    }
    let r = MigrationReceiptV10 {
        source_version,
        spatial_version: 10,
        source_hash,
        spatial_hash: w.hash().map_err(map)?,
        completed_day: w.day,
        pending_days: w.pending_days,
        entity_records: w.entities.len() as u32,
        initialized_positions,
    };
    Ok((w, r))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn v9_migration_retains_exact_history_and_starts_empty_transport_book() {
        let mut old = WorldV3::synthetic_region_v9(7, 4).unwrap();
        old.enable_footpaths_v8().unwrap();
        old.gather(1, Resource::Wood, 8).unwrap();
        old.advance(3, u32::MAX).unwrap();
        let bytes = old.to_compact_v9().unwrap();
        let hash = old.hash().unwrap();
        let (new, r) = migrate_to_v10(&bytes).unwrap();
        assert_eq!(r.source_hash, hash);
        assert_eq!((r.source_version, r.spatial_version), (9, 10));
        assert_eq!(new.cargos_v10().count(), 0);
        assert_eq!(new.cargo_delivered_v10().unwrap(), [0; 6]);
        assert_eq!(new.entities, old.entities);
        assert_eq!(new.settlements, old.settlements);
        assert_eq!(new.resilience_v9, old.resilience_v9);
        assert_eq!(new.footpath_summary_v8(), old.footpath_summary_v8());
        assert_eq!(
            WorldV3::from_compact_v9(&bytes).unwrap().hash().unwrap(),
            hash
        );
        let compact = new.to_compact_v10().unwrap();
        assert!(WorldV3::from_compact_v9(&compact).is_err());
        assert_eq!(
            WorldV3::from_compact_v10(&compact).unwrap().hash().unwrap(),
            r.spatial_hash
        );
        assert!(matches!(
            migrate_to_v10(&compact),
            Err(MigrationV10Error::AlreadyModern)
        ));
        old.advance(3, 1).unwrap();
        assert!(matches!(
            migrate_to_v10(&old.to_compact_v9().unwrap()),
            Err(MigrationV10Error::UnsafeBoundary)
        ));
    }
}
