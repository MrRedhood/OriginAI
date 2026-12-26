//! Explicit v9 boundary upgrade. Old chunk stock uses historical renewal
//! through migration day; no habitat damage or human disease is invented.
use super::*;
pub type MigrationV9Error = MigrationV8Error;
pub type MigrationReceiptV9 = MigrationReceiptV8;
fn map(e: V3Error) -> MigrationV9Error {
    match e {
        V3Error::Busy | V3Error::Invalid => MigrationV9Error::UnsafeBoundary,
        V3Error::Capacity => MigrationV9Error::Capacity,
        _ => MigrationV9Error::BadSave,
    }
}
pub fn migrate_to_v9(bytes: &[u8]) -> Result<(WorldV3, MigrationReceiptV9), MigrationV9Error> {
    if bytes.starts_with(&COMPACT_MAGIC_V9) {
        WorldV3::from_compact_v9(bytes).map_err(map)?;
        return Err(MigrationV9Error::AlreadyModern);
    }
    let parsed = if bytes.starts_with(&COMPACT_MAGIC_V8) {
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
    let (mut world, source_version, source_hash, initialized_positions) = match parsed {
        CompatibleWorld::Spatial(w) if w.spatial_version() >= 9 => {
            return Err(MigrationV9Error::AlreadyModern)
        }
        CompatibleWorld::Spatial(w) if w.spatial_version() == 8 => {
            let h = w.hash().map_err(map)?;
            (*w, 8, h, false)
        }
        _ => {
            let (w, r) = migrate_to_v8(bytes)?;
            (w, r.source_version, r.source_hash, r.initialized_positions)
        }
    };
    world.enable_v9().map_err(map)?;
    if !world.valid() {
        return Err(MigrationV9Error::BadSave);
    }
    let r = MigrationReceiptV9 {
        source_version,
        spatial_version: 9,
        source_hash,
        spatial_hash: world.hash().map_err(map)?,
        completed_day: world.day,
        pending_days: world.pending_days,
        entity_records: world.entities.len() as u32,
        initialized_positions,
    };
    Ok((world, r))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn v8_compact_upgrade_preserves_historical_stock_and_no_invented_disease() {
        let mut w = WorldV3::synthetic_region_v8(7, 4).unwrap();
        let c = w.establish_settlement(1, "Camp").unwrap();
        w.gather(1, Resource::Wood, 30).unwrap();
        w.advance(3, u32::MAX).unwrap();
        let old = w.query_chunk(Position::ORIGIN.chunk()).unwrap();
        let bytes = w.to_compact_v8().unwrap();
        let hash = w.hash().unwrap();
        let (mut n, r) = migrate_to_v9(&bytes).unwrap();
        assert_eq!(r.source_hash, hash);
        assert_eq!(r.source_version, 8);
        assert_eq!(r.spatial_version, 9);
        assert_eq!(n.entities, w.entities);
        assert_eq!(n.settlements, w.settlements);
        assert_eq!(n.science_v8, w.science_v8);
        assert_eq!(
            n.query_chunk(Position::ORIGIN.chunk()).unwrap().available,
            old.available
        );
        assert_eq!(n.ecology_cells_v9(), 0);
        assert_eq!(n.disease_event_counts_v9().unwrap(), [0; 9]);
        assert_eq!(
            n.disease_population_v9().unwrap(),
            [w.get_living_humans(), 0, 0, 0]
        );
        assert!(!n.sanitation_service_v9(c, n.day));
        assert_eq!(
            WorldV3::from_compact_v8(&bytes).unwrap().hash().unwrap(),
            hash
        );
        let compact = n.to_compact_v9().unwrap();
        assert!(WorldV3::from_compact_v8(&compact).is_err());
        assert!(matches!(
            migrate_to_v9(&compact),
            Err(MigrationV9Error::AlreadyModern)
        ));
        assert_eq!(
            WorldV3::from_compact_v9(&compact).unwrap().hash().unwrap(),
            r.spatial_hash
        );
        w.advance(3, 1).unwrap();
        assert!(matches!(
            migrate_to_v9(&w.to_compact_v8().unwrap()),
            Err(MigrationV9Error::UnsafeBoundary)
        ));
    }
    #[test]
    fn v9_compact_replay_and_strict_checksum() {
        let mut a = WorldV3::synthetic_region_v9(7, 64).unwrap();
        a.advance(5, 19).unwrap();
        let bytes = a.to_compact_v9().unwrap();
        let mut b = WorldV3::from_compact_v9(&bytes).unwrap();
        a.advance(0, u32::MAX).unwrap();
        b.advance(0, u32::MAX).unwrap();
        assert_eq!(a.hash().unwrap(), b.hash().unwrap());
        let mut bad = bytes.clone();
        *bad.last_mut().unwrap() ^= 1;
        assert!(WorldV3::from_compact_v9(&bad).is_err());
        let mut trailing = bytes;
        trailing.push(0);
        assert!(WorldV3::from_compact_v9(&trailing).is_err());
    }
}
