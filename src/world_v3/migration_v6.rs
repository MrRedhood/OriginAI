//! Explicit v6 boundary migration. Existing v1–v5 sources remain unchanged.
use super::*;
pub type MigrationV6Error = MigrationV5Error;
pub type MigrationReceiptV6 = MigrationReceiptV5;
fn map(e: V3Error) -> MigrationV6Error {
    match e {
        V3Error::Busy | V3Error::Invalid => MigrationV6Error::UnsafeBoundary,
        V3Error::Capacity => MigrationV6Error::Capacity,
        _ => MigrationV6Error::BadSave,
    }
}
pub fn migrate_to_v6(bytes: &[u8]) -> Result<(WorldV3, MigrationReceiptV6), MigrationV6Error> {
    if bytes.starts_with(&COMPACT_MAGIC_V6) {
        WorldV3::from_compact_v6(bytes).map_err(map)?;
        return Err(MigrationV6Error::AlreadyModern);
    }
    let parsed = if bytes.starts_with(&COMPACT_MAGIC_V5) {
        CompatibleWorld::Spatial(Box::new(WorldV3::from_compact_v5(bytes).map_err(map)?))
    } else if bytes.starts_with(&COMPACT_MAGIC_V4) {
        CompatibleWorld::Spatial(Box::new(WorldV3::from_compact_v4(bytes).map_err(map)?))
    } else {
        load_compatible_json(bytes).map_err(map)?
    };
    let (mut world, source_version, source_hash, initialized_positions) = match parsed {
        CompatibleWorld::Spatial(w) if w.spatial_version() >= 6 => {
            return Err(MigrationV6Error::AlreadyModern)
        }
        CompatibleWorld::Spatial(w) if w.spatial_version() == 5 => {
            let h = w.hash().map_err(map)?;
            (*w, 5, h, false)
        }
        _ => {
            let (w, r) = migrate_to_v5(bytes)?;
            (w, r.source_version, r.source_hash, r.initialized_positions)
        }
    };
    world.enable_v6().map_err(map)?;
    if !world.valid() {
        return Err(MigrationV6Error::BadSave);
    }
    let receipt = MigrationReceiptV6 {
        source_version,
        spatial_version: 6,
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
    fn v5_compact_boundary_upgrade_preserves_history_and_rejects_partial() {
        let mut w = WorldV3::synthetic_region_v5(7, 12).unwrap();
        w.advance(6, u32::MAX).unwrap();
        let old = w.to_compact_v5().unwrap();
        let h = w.hash().unwrap();
        let (n, r) = migrate_to_v6(&old).unwrap();
        assert_eq!(r.source_version, 5);
        assert_eq!(r.spatial_version, 6);
        assert_eq!(r.source_hash, h);
        assert_eq!(n.entities, w.entities);
        assert_eq!(n.gathered, w.gathered);
        assert_eq!(n.consumed, w.consumed);
        assert_eq!(WorldV3::from_compact_v5(&old).unwrap().hash().unwrap(), h);
        let compact = n.to_compact_v6().unwrap();
        assert!(WorldV3::from_compact_v5(&compact).is_err());
        assert_eq!(
            WorldV3::from_compact_v6(&compact).unwrap().hash().unwrap(),
            r.spatial_hash
        );
        assert!(matches!(
            migrate_to_v6(&compact),
            Err(MigrationV6Error::AlreadyModern)
        ));
        w.advance(3, 1).unwrap();
        assert!(matches!(
            migrate_to_v6(&w.to_compact_v5().unwrap()),
            Err(MigrationV6Error::UnsafeBoundary)
        ));
    }
    #[test]
    fn v6_compact_replay_and_strict_checksum() {
        let mut w = WorldV3::synthetic_region_v6(7, 100).unwrap();
        w.advance(3, 41).unwrap();
        let compact = w.to_compact_v6().unwrap();
        let mut n = WorldV3::from_compact_v6(&compact).unwrap();
        assert_eq!(w.hash().unwrap(), n.hash().unwrap());
        w.advance(0, u32::MAX).unwrap();
        n.advance(0, u32::MAX).unwrap();
        assert_eq!(n.hash().unwrap(), w.hash().unwrap());
        let mut bad = compact.clone();
        *bad.last_mut().unwrap() ^= 1;
        assert!(WorldV3::from_compact_v6(&bad).is_err());
        let mut trailing = compact;
        trailing.push(0);
        assert!(WorldV3::from_compact_v6(&trailing).is_err());
    }
}
