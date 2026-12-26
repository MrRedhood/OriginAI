//! Explicit spatial14 upgrade. Earlier reciprocal offers remain exactly as
//! originally posted, with no invented autonomous provenance.
use super::*;
pub type MigrationV14Error = MigrationV13Error;
pub type MigrationReceiptV14 = MigrationReceiptV13;
fn map(e: V3Error) -> MigrationV14Error {
    match e {
        V3Error::Busy | V3Error::Invalid => MigrationV14Error::UnsafeBoundary,
        V3Error::Capacity => MigrationV14Error::Capacity,
        _ => MigrationV14Error::BadSave,
    }
}
pub fn migrate_to_v14(bytes: &[u8]) -> Result<(WorldV3, MigrationReceiptV14), MigrationV14Error> {
    if bytes.starts_with(&COMPACT_MAGIC_V14) {
        WorldV3::from_compact_v14(bytes).map_err(map)?;
        return Err(MigrationV14Error::AlreadyModern);
    }
    let parsed = if bytes.starts_with(&COMPACT_MAGIC_V13) {
        Some(CompatibleWorld::Spatial(Box::new(
            WorldV3::from_compact_v13(bytes).map_err(map)?,
        )))
    } else if bytes.starts_with(b"OAI") {
        None
    } else {
        Some(load_compatible_json(bytes).map_err(map)?)
    };
    let (mut w, source_version, source_hash, initialized_positions) = match parsed {
        Some(CompatibleWorld::Spatial(w)) if w.spatial_version() >= 14 => {
            return Err(MigrationV14Error::AlreadyModern)
        }
        Some(CompatibleWorld::Spatial(w)) if w.spatial_version() == 13 => {
            let hash = w.hash().map_err(map)?;
            (*w, 13, hash, false)
        }
        _ => {
            let (w, r) = migrate_to_v13(bytes)?;
            (w, r.source_version, r.source_hash, r.initialized_positions)
        }
    };
    w.enable_v14().map_err(map)?;
    if !w.valid() {
        return Err(MigrationV14Error::BadSave);
    }
    let r = MigrationReceiptV14 {
        source_version,
        spatial_version: 14,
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
    fn auto_barter_migration_preserves_actual_prior_pending_manual_property() {
        let mut a = WorldV3::synthetic_region_with_record_limit_v13(7, 5, 110000).unwrap();
        a.gather(1, Resource::Wood, 5).unwrap();
        a.gather(2, Resource::Stone, 5).unwrap();
        let id = a
            .offer_barter_v6(
                1,
                2,
                BarterLegV6 {
                    asset: BarterAssetV6::Raw(Resource::Wood),
                    amount: 2,
                },
                BarterLegV6 {
                    asset: BarterAssetV6::Raw(Resource::Stone),
                    amount: 2,
                },
            )
            .unwrap();
        assert_eq!(
            a.barter_offer_v6(id).unwrap().status,
            BarterStatusV6::Pending
        );
        let old = a.to_compact_v13().unwrap();
        let h = a.hash().unwrap();
        let (mut b, r) = migrate_to_v14(&old).unwrap();
        let (c, q) = migrate_to_v14(&a.to_json().unwrap()).unwrap();
        assert_eq!(r, q);
        assert_eq!(r.source_hash, h);
        assert_eq!(r.source_version, 13);
        assert_eq!(b.entities, a.entities);
        assert_eq!(b.barter_offer_v6(id), a.barter_offer_v6(id));
        assert_eq!(b.record_capacity_v10().lifetime_limit, 110000);
        assert!(!b.auto_barter_summary_v14().unwrap().enabled);
        assert_eq!(b.auto_barter_summary_v14().unwrap().proposed, 0);
        assert_eq!(b.hash().unwrap(), c.hash().unwrap());
        assert_eq!(a.to_compact_v13().unwrap(), old);
        let mut p = b.advance(2, 1).unwrap();
        let raw = b.to_compact_v14().unwrap();
        assert!(raw.starts_with(&COMPACT_MAGIC_V14));
        assert!(WorldV3::from_compact_v13(&raw).is_err());
        assert!(WorldV3::from_compact_v14(&old).is_err());
        assert!(matches!(
            migrate_to_v14(&raw),
            Err(MigrationV14Error::AlreadyModern)
        ));
        let mut restored = WorldV3::from_compact_v14(&raw).unwrap();
        assert_eq!(restored.hash().unwrap(), b.hash().unwrap());
        while p.pending_days > 0 {
            p = b.advance(0, 1).unwrap();
        }
        restored.advance(0, u32::MAX).unwrap();
        assert_eq!(restored.hash().unwrap(), b.hash().unwrap());
        let mut interrupted = a;
        interrupted.advance(2, 0).unwrap();
        assert!(matches!(
            migrate_to_v14(&interrupted.to_compact_v13().unwrap()),
            Err(MigrationV14Error::UnsafeBoundary)
        ));
    }
}
