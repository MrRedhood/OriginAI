//! Explicit spatial15 upgrade, no invented earlier ration history.
use super::*;
pub type MigrationV15Error = MigrationV14Error;
pub type MigrationReceiptV15 = MigrationReceiptV14;
fn map(e: V3Error) -> MigrationV15Error {
    match e {
        V3Error::Busy | V3Error::Invalid => MigrationV15Error::UnsafeBoundary,
        V3Error::Capacity => MigrationV15Error::Capacity,
        _ => MigrationV15Error::BadSave,
    }
}
pub fn migrate_to_v15(bytes: &[u8]) -> Result<(WorldV3, MigrationReceiptV15), MigrationV15Error> {
    if bytes.starts_with(&COMPACT_MAGIC_V15) {
        WorldV3::from_compact_v15(bytes).map_err(map)?;
        return Err(MigrationV15Error::AlreadyModern);
    }
    let parsed = if bytes.starts_with(&COMPACT_MAGIC_V14) {
        Some(CompatibleWorld::Spatial(Box::new(
            WorldV3::from_compact_v14(bytes).map_err(map)?,
        )))
    } else if bytes.starts_with(b"OAI") {
        None
    } else {
        Some(load_compatible_json(bytes).map_err(map)?)
    };
    let (mut w, source_version, source_hash, initialized_positions) = match parsed {
        Some(CompatibleWorld::Spatial(w)) if w.spatial_version() >= 15 => {
            return Err(MigrationV15Error::AlreadyModern)
        }
        Some(CompatibleWorld::Spatial(w)) if w.spatial_version() == 14 => {
            let hash = w.hash().map_err(map)?;
            (*w, 14, hash, false)
        }
        _ => {
            let (w, r) = migrate_to_v14(bytes)?;
            (w, r.source_version, r.source_hash, r.initialized_positions)
        }
    };
    w.enable_v15().map_err(map)?;
    if !w.valid() {
        return Err(MigrationV15Error::BadSave);
    }
    let r = MigrationReceiptV15 {
        source_version,
        spatial_version: 15,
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
    fn communal_ration_migration_preserves_existing_stock_and_queued_work_boundary() {
        let mut a = WorldV3::synthetic_region_with_record_limit_v14(7, 1, 110000).unwrap();
        let c = a.establish_settlement(1, "Stock camp").unwrap();
        a.gather(1, Resource::Food, 5).unwrap();
        a.deposit(1, c, Resource::Food, 5).unwrap();
        a.gather(1, Resource::Water, 5).unwrap();
        a.deposit(1, c, Resource::Water, 5).unwrap();
        let old = a.to_compact_v14().unwrap();
        let h = a.hash().unwrap();
        let (mut b, r) = migrate_to_v15(&old).unwrap();
        let (q, s) = migrate_to_v15(&a.to_json().unwrap()).unwrap();
        assert_eq!(r, s);
        assert_eq!(r.source_version, 14);
        assert_eq!(r.source_hash, h);
        assert_eq!(b.entities, a.entities);
        assert_eq!(b.settlements, a.settlements);
        assert_eq!(b.record_capacity_v10().lifetime_limit, 110000);
        assert_eq!(b.hash().unwrap(), q.hash().unwrap());
        assert!(!b.ration_summary_v15().unwrap().enabled);
        assert_eq!(b.ration_summary_v15().unwrap().issued, [0; 3]);
        assert_eq!(a.to_compact_v14().unwrap(), old);
        b.set_rationing_v15(true).unwrap();
        let mut p = b.advance(2, 1).unwrap();
        let raw = b.to_compact_v15().unwrap();
        assert!(raw.starts_with(&COMPACT_MAGIC_V15));
        assert!(WorldV3::from_compact_v14(&raw).is_err());
        assert!(WorldV3::from_compact_v15(&old).is_err());
        assert!(matches!(
            migrate_to_v15(&raw),
            Err(MigrationV15Error::AlreadyModern)
        ));
        let mut restored = WorldV3::from_compact_v15(&raw).unwrap();
        assert_eq!(restored.hash().unwrap(), b.hash().unwrap());
        while p.pending_days > 0 {
            p = b.advance(0, 1).unwrap();
        }
        restored.advance(0, u32::MAX).unwrap();
        assert_eq!(restored.hash().unwrap(), b.hash().unwrap());
        let mut interrupted = a;
        interrupted.advance(2, 0).unwrap();
        assert!(matches!(
            migrate_to_v15(&interrupted.to_compact_v14().unwrap()),
            Err(MigrationV15Error::UnsafeBoundary)
        ));
    }
}
