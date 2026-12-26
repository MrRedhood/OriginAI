//! Explicit spatial-11 upgrade. Prior settlement history is not fabricated.
//! OAI11D is old-format dictionary for spatial10; OAI12D carries spatial11.
use super::*;
pub type MigrationV11Error = MigrationV10Error;
pub type MigrationReceiptV11 = MigrationReceiptV10;
fn map(e: V3Error) -> MigrationV11Error {
    match e {
        V3Error::Busy | V3Error::Invalid => MigrationV11Error::UnsafeBoundary,
        V3Error::Capacity => MigrationV11Error::Capacity,
        _ => MigrationV11Error::BadSave,
    }
}
pub fn migrate_to_v11(bytes: &[u8]) -> Result<(WorldV3, MigrationReceiptV11), MigrationV11Error> {
    if bytes.starts_with(&COMPACT_MAGIC_V11) {
        WorldV3::from_compact_v11(bytes).map_err(map)?;
        return Err(MigrationV11Error::AlreadyModern);
    }
    let parsed = if bytes.starts_with(&COMPACT_DICTIONARY_MAGIC_V11) {
        CompatibleWorld::Spatial(Box::new(
            WorldV3::from_compact_dictionary_v11(bytes).map_err(map)?,
        ))
    } else if bytes.starts_with(&COMPACT_MAGIC_V10) {
        CompatibleWorld::Spatial(Box::new(WorldV3::from_compact_v10(bytes).map_err(map)?))
    } else if bytes.starts_with(&COMPACT_MAGIC_V9) {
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
        CompatibleWorld::Spatial(w) if w.spatial_version() >= 11 => {
            return Err(MigrationV11Error::AlreadyModern)
        }
        CompatibleWorld::Spatial(w) if w.spatial_version() == 10 => {
            let h = w.hash().map_err(map)?;
            (*w, 10, h, false)
        }
        _ => {
            let (w, r) = migrate_to_v10(bytes)?;
            (w, r.source_version, r.source_hash, r.initialized_positions)
        }
    };
    w.enable_v11().map_err(map)?;
    if !w.valid() {
        return Err(MigrationV11Error::BadSave);
    }
    let r = MigrationReceiptV11 {
        source_version,
        spatial_version: 11,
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
    fn dictionary_format12_spatial11_migrates_actual_v10_both_formats_without_inventing_old_dates()
    {
        let mut old = WorldV3::synthetic_region_with_record_limit_v10(7, 5, 110_000).unwrap();
        let site = old.establish_settlement(1, "Old site").unwrap();
        old.gather(1, Resource::Wood, 8).unwrap();
        old.deposit(1, site, Resource::Wood, 8).unwrap();
        old.leave_settlement(1).unwrap();
        old.advance(4, u32::MAX).unwrap();
        let plain = old.to_compact_v10().unwrap();
        let dictionary = old.to_compact_dictionary_v11().unwrap();
        let hash = old.hash().unwrap();
        let (a, r) = migrate_to_v11(&plain).unwrap();
        let (mut b, s) = migrate_to_v11(&dictionary).unwrap();
        assert_eq!(r.source_hash, hash);
        assert_eq!(r.source_version, 10);
        assert_eq!(r.spatial_version, 11);
        assert_eq!(r, s);
        assert_eq!(a.hash().unwrap(), b.hash().unwrap());
        assert_eq!(a.entities, old.entities);
        assert_eq!(a.settlements, old.settlements);
        assert_eq!(a.record_capacity_v10().lifetime_limit, 110_000);
        assert_eq!(a.cargo_delivered_v10(), old.cargo_delivered_v10());
        let l = a.settlement_lifecycle_v11(site).unwrap();
        assert_eq!(l.record.founded_day, None);
        assert_eq!(l.record.empty_since, Some(4));
        assert_eq!(l.status, SettlementLifecycleV11::Vacant);
        assert_eq!(a.settlement_autonomy_v11(), Some(false));
        assert_eq!(a.settlement(site).unwrap().stock(Resource::Wood), 8);
        assert_eq!(
            WorldV3::from_compact_v10(&plain).unwrap().hash().unwrap(),
            hash
        );
        assert_eq!(
            WorldV3::from_compact_dictionary_v11(&dictionary)
                .unwrap()
                .hash()
                .unwrap(),
            hash
        );
        b.advance(3, 1).unwrap();
        let wire = b.to_compact_v11().unwrap();
        assert!(wire.starts_with(b"OAI12D"));
        assert!(WorldV3::from_compact_v10(&wire).is_err());
        assert!(WorldV3::from_compact_dictionary_v11(&wire).is_err());
        assert!(WorldV3::from_compact_v11(&dictionary).is_err());
        let mut copy = WorldV3::from_compact_v11(&wire).unwrap();
        assert_eq!(b.hash().unwrap(), copy.hash().unwrap());
        b.advance(0, u32::MAX).unwrap();
        copy.advance(0, u32::MAX).unwrap();
        assert_eq!(b.hash().unwrap(), copy.hash().unwrap());
        assert!(matches!(
            migrate_to_v11(&wire),
            Err(MigrationV11Error::AlreadyModern)
        ));
        old.advance(2, 1).unwrap();
        assert!(matches!(
            migrate_to_v11(&old.to_compact_dictionary_v11().unwrap()),
            Err(MigrationV11Error::UnsafeBoundary)
        ));
    }
    #[test]
    fn dictionary_format12_rejects_corruption_and_reports_exact_wire_size() {
        let w = WorldV3::canonical_v11(7);
        assert_eq!(w.get_living_humans(), 5);
        let bytes = w.to_compact_v11().unwrap();
        let CompactPreflightV10::Fits(m) = w.compact_preflight_spatial_v11().unwrap() else {
            panic!("small canonical fits")
        };
        assert_eq!(m.raw_bytes, w.dictionary_raw_bytes_spatial_v11().unwrap());
        assert_eq!(m.container_bytes, bytes.len() as u64);
        let mut bad = bytes.clone();
        let end = bad.len() - 1;
        bad[end] ^= 1;
        assert!(WorldV3::from_compact_v11(&bad).is_err());
        let mut trailing = bytes;
        trailing.push(0);
        assert!(WorldV3::from_compact_v11(&trailing).is_err());
        assert!(WorldV3::canonical_v10(7).to_compact_v11().is_err());
    }
}
