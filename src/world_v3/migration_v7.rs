//! Explicit v7 boundary upgrade. No community or authority is invented in
//! existing settlements; all older source bytes and their original hash remain.
use super::*;
pub type MigrationV7Error = MigrationV6Error;
pub type MigrationReceiptV7 = MigrationReceiptV6;
fn map(e: V3Error) -> MigrationV7Error {
    match e {
        V3Error::Busy | V3Error::Invalid => MigrationV7Error::UnsafeBoundary,
        V3Error::Capacity => MigrationV7Error::Capacity,
        _ => MigrationV7Error::BadSave,
    }
}
pub fn migrate_to_v7(bytes: &[u8]) -> Result<(WorldV3, MigrationReceiptV7), MigrationV7Error> {
    if bytes.starts_with(&COMPACT_MAGIC_V7) {
        WorldV3::from_compact_v7(bytes).map_err(map)?;
        return Err(MigrationV7Error::AlreadyModern);
    }
    let parsed = if bytes.starts_with(&COMPACT_MAGIC_V6) {
        CompatibleWorld::Spatial(Box::new(WorldV3::from_compact_v6(bytes).map_err(map)?))
    } else if bytes.starts_with(&COMPACT_MAGIC_V5) {
        CompatibleWorld::Spatial(Box::new(WorldV3::from_compact_v5(bytes).map_err(map)?))
    } else if bytes.starts_with(&COMPACT_MAGIC_V4) {
        CompatibleWorld::Spatial(Box::new(WorldV3::from_compact_v4(bytes).map_err(map)?))
    } else {
        load_compatible_json(bytes).map_err(map)?
    };
    let (mut world, source_version, source_hash, initialized_positions) = match parsed {
        CompatibleWorld::Spatial(w) if w.spatial_version() >= 7 => {
            return Err(MigrationV7Error::AlreadyModern)
        }
        CompatibleWorld::Spatial(w) if w.spatial_version() == 6 => {
            let hash = w.hash().map_err(map)?;
            (*w, 6, hash, false)
        }
        _ => {
            let (w, r) = migrate_to_v6(bytes)?;
            (w, r.source_version, r.source_hash, r.initialized_positions)
        }
    };
    world.enable_v7().map_err(map)?;
    if !world.valid() {
        return Err(MigrationV7Error::BadSave);
    }
    let r = MigrationReceiptV7 {
        source_version,
        spatial_version: 7,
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
    fn v6_upgrade_preserves_existing_settlement_without_inventing_authority() {
        let mut w = WorldV3::synthetic_region_v6(7, 4).unwrap();
        let c = w.establish_settlement(1, "Camp").unwrap();
        for actor in 2..=4 {
            let _ = w.invite_member(c, actor).unwrap();
        }
        w.advance(2, u32::MAX).unwrap();
        let source = w.to_compact_v6().unwrap();
        let h = w.hash().unwrap();
        let (n, r) = migrate_to_v7(&source).unwrap();
        assert_eq!(r.source_hash, h);
        assert_eq!(r.source_version, 6);
        assert_eq!(r.spatial_version, 7);
        assert_eq!(n.entities, w.entities);
        assert_eq!(n.gathered, w.gathered);
        assert_eq!(n.consumed, w.consumed);
        assert_eq!(n.settlements, w.settlements);
        assert!(n.council_v7(c).is_none());
        assert!(n.council_events_v7().next().is_none());
        assert_eq!(
            WorldV3::from_compact_v6(&source).unwrap().hash().unwrap(),
            h
        );
        let new = n.to_compact_v7().unwrap();
        assert!(WorldV3::from_compact_v6(&new).is_err());
        assert!(matches!(
            migrate_to_v7(&new),
            Err(MigrationV7Error::AlreadyModern)
        ));
        assert_eq!(
            WorldV3::from_compact_v7(&new).unwrap().hash().unwrap(),
            r.spatial_hash
        );
        w.advance(3, 1).unwrap();
        assert!(matches!(
            migrate_to_v7(&w.to_compact_v6().unwrap()),
            Err(MigrationV7Error::UnsafeBoundary)
        ));
    }
    #[test]
    fn v7_compact_resume_and_checksums() {
        let mut a = WorldV3::synthetic_region_v7(7, 64).unwrap();
        a.advance(3, 31).unwrap();
        let bytes = a.to_compact_v7().unwrap();
        let mut b = WorldV3::from_compact_v7(&bytes).unwrap();
        a.advance(0, u32::MAX).unwrap();
        b.advance(0, u32::MAX).unwrap();
        assert_eq!(a.hash().unwrap(), b.hash().unwrap());
        let mut bad = bytes.clone();
        *bad.last_mut().unwrap() ^= 1;
        assert!(WorldV3::from_compact_v7(&bad).is_err());
        let mut trailing = bytes;
        trailing.push(0);
        assert!(WorldV3::from_compact_v7(&trailing).is_err());
    }
}
