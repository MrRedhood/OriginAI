//! Explicit v8 boundary upgrade. Prior archives, communities, authority,
//! citizens and resources retain their existing identities and original bytes.
use super::*;
pub type MigrationV8Error = MigrationV7Error;
pub type MigrationReceiptV8 = MigrationReceiptV7;
fn map(e: V3Error) -> MigrationV8Error {
    match e {
        V3Error::Busy | V3Error::Invalid => MigrationV8Error::UnsafeBoundary,
        V3Error::Capacity => MigrationV8Error::Capacity,
        _ => MigrationV8Error::BadSave,
    }
}
pub fn migrate_to_v8(bytes: &[u8]) -> Result<(WorldV3, MigrationReceiptV8), MigrationV8Error> {
    if bytes.starts_with(&COMPACT_MAGIC_V8) {
        WorldV3::from_compact_v8(bytes).map_err(map)?;
        return Err(MigrationV8Error::AlreadyModern);
    }
    let parsed = if bytes.starts_with(&COMPACT_MAGIC_V7) {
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
        CompatibleWorld::Spatial(w) if w.spatial_version() >= 8 => {
            return Err(MigrationV8Error::AlreadyModern)
        }
        CompatibleWorld::Spatial(w) if w.spatial_version() == 7 => {
            let h = w.hash().map_err(map)?;
            (*w, 7, h, false)
        }
        _ => {
            let (w, r) = migrate_to_v7(bytes)?;
            (w, r.source_version, r.source_hash, r.initialized_positions)
        }
    };
    world.enable_v8().map_err(map)?;
    if !world.valid() {
        return Err(MigrationV8Error::BadSave);
    }
    let r = MigrationReceiptV8 {
        source_version,
        spatial_version: 8,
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
    fn v7_compact_upgrade_keeps_state_and_does_not_invent_surveys() {
        let mut w = WorldV3::synthetic_region_v7(7, 4).unwrap();
        let c = w.establish_settlement(1, "Camp").unwrap();
        for a in 2..=4 {
            let _ = w.invite_member(c, a).unwrap();
        }
        w.advance(4, u32::MAX).unwrap();
        let source = w.to_compact_v7().unwrap();
        let hash = w.hash().unwrap();
        let (n, r) = migrate_to_v8(&source).unwrap();
        assert_eq!(r.source_version, 7);
        assert_eq!(r.spatial_version, 8);
        assert_eq!(r.source_hash, hash);
        assert_eq!(n.governance_v7, w.governance_v7);
        assert_eq!(n.entities, w.entities);
        assert_eq!(n.gathered, w.gathered);
        assert!(n.expeditions_v8().next().is_none());
        assert!(n.survey_archive_v8(c).next().is_none());
        assert_eq!(
            WorldV3::from_compact_v7(&source).unwrap().hash().unwrap(),
            hash
        );
        let b = n.to_compact_v8().unwrap();
        assert!(WorldV3::from_compact_v7(&b).is_err());
        assert!(matches!(
            migrate_to_v8(&b),
            Err(MigrationV8Error::AlreadyModern)
        ));
        assert_eq!(
            WorldV3::from_compact_v8(&b).unwrap().hash().unwrap(),
            r.spatial_hash
        );
        w.advance(3, 1).unwrap();
        assert!(matches!(
            migrate_to_v8(&w.to_compact_v7().unwrap()),
            Err(MigrationV8Error::UnsafeBoundary)
        ));
    }
    #[test]
    fn partial_v8_compact_roundtrip_and_checksum() {
        let mut a = WorldV3::synthetic_region_v8(17, 64).unwrap();
        a.advance(5, 19).unwrap();
        let bytes = a.to_compact_v8().unwrap();
        let mut b = WorldV3::from_compact_v8(&bytes).unwrap();
        a.advance(0, u32::MAX).unwrap();
        b.advance(0, u32::MAX).unwrap();
        assert_eq!(a.hash().unwrap(), b.hash().unwrap());
        let mut bad = bytes.clone();
        *bad.last_mut().unwrap() ^= 1;
        assert!(WorldV3::from_compact_v8(&bad).is_err());
        let mut trailing = bytes;
        trailing.push(0);
        assert!(WorldV3::from_compact_v8(&trailing).is_err());
    }
}
