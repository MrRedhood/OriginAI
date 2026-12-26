//! Explicit spatial13 upgrade, no invented earlier caregiving history.
use super::*;
pub type MigrationV13Error = MigrationV12Error;
pub type MigrationReceiptV13 = MigrationReceiptV12;
fn map(e: V3Error) -> MigrationV13Error {
    match e {
        V3Error::Busy | V3Error::Invalid => MigrationV13Error::UnsafeBoundary,
        V3Error::Capacity => MigrationV13Error::Capacity,
        _ => MigrationV13Error::BadSave,
    }
}
pub fn migrate_to_v13(bytes: &[u8]) -> Result<(WorldV3, MigrationReceiptV13), MigrationV13Error> {
    if bytes.starts_with(&COMPACT_MAGIC_V13) {
        WorldV3::from_compact_v13(bytes).map_err(map)?;
        return Err(MigrationV13Error::AlreadyModern);
    }
    let parsed = if bytes.starts_with(&COMPACT_MAGIC_V12) {
        Some(CompatibleWorld::Spatial(Box::new(
            WorldV3::from_compact_v12(bytes).map_err(map)?,
        )))
    } else if bytes.starts_with(b"OAI") {
        None
    } else {
        Some(load_compatible_json(bytes).map_err(map)?)
    };
    let (mut w, source_version, source_hash, initialized_positions) = match parsed {
        Some(CompatibleWorld::Spatial(w)) if w.spatial_version() >= 13 => {
            return Err(MigrationV13Error::AlreadyModern)
        }
        Some(CompatibleWorld::Spatial(w)) if w.spatial_version() == 12 => {
            let hash = w.hash().map_err(map)?;
            (*w, 12, hash, false)
        }
        _ => {
            let (w, r) = migrate_to_v12(bytes)?;
            (w, r.source_version, r.source_hash, r.initialized_positions)
        }
    };
    w.enable_v13().map_err(map)?;
    if !w.valid() {
        return Err(MigrationV13Error::BadSave);
    }
    let r = MigrationReceiptV13 {
        source_version,
        spatial_version: 13,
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
    fn medical_aid_migration_preserves_prior_snapshot_and_pending_work_is_explicit() {
        let mut a = WorldV3::synthetic_region_with_record_limit_v12(7, 5, 110000).unwrap();
        a.gather(2, Resource::Medicine, 4).unwrap();
        a.advance(2, u32::MAX).unwrap();
        let old = a.to_compact_v12().unwrap();
        let h = a.hash().unwrap();
        let (mut b, r) = migrate_to_v13(&old).unwrap();
        let (c, q) = migrate_to_v13(&a.to_json().unwrap()).unwrap();
        assert_eq!(r, q);
        assert_eq!(r.source_version, 12);
        assert_eq!(r.source_hash, h);
        assert_eq!(b.entities, a.entities);
        assert_eq!(b.gathered, a.gathered);
        assert_eq!(b.consumed, a.consumed);
        assert_eq!(b.record_capacity_v10().lifetime_limit, 110000);
        assert_eq!(b.medical_aid_summary_v13().unwrap().total, 0);
        assert_eq!(b.hash().unwrap(), c.hash().unwrap());
        assert_eq!(a.to_compact_v12().unwrap(), old);
        let mut p = b.advance(2, 1).unwrap();
        let raw = b.to_compact_v13().unwrap();
        assert!(raw.starts_with(&COMPACT_MAGIC_V13));
        assert!(WorldV3::from_compact_v12(&raw).is_err());
        assert!(WorldV3::from_compact_v13(&old).is_err());
        assert!(matches!(
            migrate_to_v13(&raw),
            Err(MigrationV13Error::AlreadyModern)
        ));
        let mut restored = WorldV3::from_compact_v13(&raw).unwrap();
        assert_eq!(restored.hash().unwrap(), b.hash().unwrap());
        while p.pending_days > 0 {
            p = b.advance(0, 1).unwrap();
        }
        restored.advance(0, u32::MAX).unwrap();
        assert_eq!(restored.hash().unwrap(), b.hash().unwrap());
        let mut interrupted = a;
        interrupted.advance(1, 1).unwrap();
        assert!(matches!(
            migrate_to_v13(&interrupted.to_compact_v12().unwrap()),
            Err(MigrationV13Error::UnsafeBoundary)
        ));
    }
}
