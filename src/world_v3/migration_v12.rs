//! Explicit spatial12 upgrade. No retroactive storms or disaster history.
use super::*;
pub type MigrationV12Error = MigrationV11Error;
pub type MigrationReceiptV12 = MigrationReceiptV11;
fn map(e: V3Error) -> MigrationV12Error {
    match e {
        V3Error::Busy | V3Error::Invalid => MigrationV12Error::UnsafeBoundary,
        V3Error::Capacity => MigrationV12Error::Capacity,
        _ => MigrationV12Error::BadSave,
    }
}
pub fn migrate_to_v12(bytes: &[u8]) -> Result<(WorldV3, MigrationReceiptV12), MigrationV12Error> {
    if bytes.starts_with(&COMPACT_MAGIC_V12) {
        WorldV3::from_compact_v12(bytes).map_err(map)?;
        return Err(MigrationV12Error::AlreadyModern);
    }
    let parsed = if bytes.starts_with(&COMPACT_MAGIC_V11) {
        Some(CompatibleWorld::Spatial(Box::new(
            WorldV3::from_compact_v11(bytes).map_err(map)?,
        )))
    } else if bytes.starts_with(b"OAI") {
        None
    } else {
        Some(load_compatible_json(bytes).map_err(map)?)
    };
    let (mut w, source_version, source_hash, initialized_positions) = match parsed {
        Some(CompatibleWorld::Spatial(w)) if w.spatial_version() >= 12 => {
            return Err(MigrationV12Error::AlreadyModern)
        }
        Some(CompatibleWorld::Spatial(w)) if w.spatial_version() == 11 => {
            let hash = w.hash().map_err(map)?;
            (*w, 11, hash, false)
        }
        _ => {
            let (w, r) = migrate_to_v11(bytes)?;
            (w, r.source_version, r.source_hash, r.initialized_positions)
        }
    };
    w.enable_v12().map_err(map)?;
    if !w.valid() {
        return Err(MigrationV12Error::BadSave);
    }
    let r = MigrationReceiptV12 {
        source_version,
        spatial_version: 12,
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
    fn inundation_v12_migration_is_lossless_at_boundary_and_new_container_is_isolated() {
        let mut a = WorldV3::synthetic_region_v11(7, 5).unwrap();
        let site = a.establish_settlement(1, "Prior camp").unwrap();
        a.gather(1, Resource::Wood, 5).unwrap();
        a.deposit(1, site, Resource::Wood, 5).unwrap();
        a.advance(3, u32::MAX).unwrap();
        let original = a.to_compact_v11().unwrap();
        let h = a.hash().unwrap();
        let (mut b, r) = migrate_to_v12(&original).unwrap();
        let (c, q) = migrate_to_v12(&a.to_json().unwrap()).unwrap();
        assert_eq!(r, q);
        assert_eq!(r.source_hash, h);
        assert_eq!(r.source_version, 11);
        assert_eq!(b.entities, a.entities);
        assert_eq!(b.settlements, a.settlements);
        assert_eq!(b.hash().unwrap(), c.hash().unwrap());
        assert_eq!(b.inundation_records_v12(), 0);
        assert_eq!(a.to_compact_v11().unwrap(), original);
        let mut p = b.advance(3, 1).unwrap();
        let raw = b.to_compact_v12().unwrap();
        assert!(raw.starts_with(&COMPACT_MAGIC_V12));
        assert!(WorldV3::from_compact_v11(&raw).is_err());
        assert!(WorldV3::from_compact_v12(&original).is_err());
        assert!(matches!(
            migrate_to_v12(&raw),
            Err(MigrationV12Error::AlreadyModern)
        ));
        let mut restored = WorldV3::from_compact_v12(&raw).unwrap();
        assert_eq!(restored.hash().unwrap(), b.hash().unwrap());
        while p.pending_days > 0 {
            p = b.advance(0, 1).unwrap();
        }
        restored.advance(0, u32::MAX).unwrap();
        assert_eq!(restored.hash().unwrap(), b.hash().unwrap());
        let mut interrupted = a;
        interrupted.advance(1, 1).unwrap();
        assert!(matches!(
            migrate_to_v12(&interrupted.to_compact_v11().unwrap()),
            Err(MigrationV12Error::UnsafeBoundary)
        ));
    }

    #[test]
    fn spatial12_reserve_migration_preserves_opt_in_without_canonical_override() {
        let mut a = WorldV3::synthetic_region_with_record_limit_v11(7, 5, 110_000).unwrap();
        a.advance(1, u32::MAX).unwrap();
        let (b, r) = migrate_to_v12(&a.to_compact_v11().unwrap()).unwrap();
        assert_eq!(r.source_version, 11);
        assert_eq!(b.record_capacity_v10().lifetime_limit, 110_000);
        assert!(b.record_capacity_v10().opted_in && b.valid());
        let c = WorldV3::from_compact_v12(&b.to_compact_v12().unwrap()).unwrap();
        assert_eq!(b.hash().unwrap(), c.hash().unwrap());
        let mut canonical = WorldV3::canonical_v12(7);
        assert!(canonical.configure_record_limit_v10(110_000).is_err());
        assert_eq!(canonical.get_living_humans(), 5);
        assert_eq!(canonical.record_capacity_v10().lifetime_limit, 100_000);
    }
    #[test]
    fn spatial12_upgrade_rejects_queued_day_before_cursor_and_preserves_source() {
        let mut w = WorldV3::canonical_v11(7);
        let progress = w.advance(2, 0).unwrap();
        assert_eq!(progress.pending_days, 2);
        assert!(w.cursor.is_none());
        let bytes = w.to_compact_v11().unwrap();
        assert!(matches!(
            migrate_to_v12(&bytes),
            Err(MigrationV12Error::UnsafeBoundary)
        ));
        assert_eq!(bytes, w.to_compact_v11().unwrap());
        w.advance(0, u32::MAX).unwrap();
        assert!(migrate_to_v12(&w.to_compact_v11().unwrap()).is_ok());
    }
}
