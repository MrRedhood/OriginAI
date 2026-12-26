//! Versioned, explicit migration. A source snapshot is immutable input, never
//! rewritten. Historical v1/v2 shared unlocated ledgers and discrete location
//! memories cannot be made spatial without inventing ownership or geography.
use super::*;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MigrationV4Error {
    InvalidSnapshot,
    AlreadyModern,
    NotCanonical,
    NonSpatialHistory,
    PartialSpatialDay,
    Capacity,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MigrationReceiptV4 {
    pub source_version: u32,
    pub spatial_version: u32,
    pub source_hash: String,
    pub spatial_hash: String,
    pub completed_day: u32,
    pub pending_days: u32,
    pub entity_records: u32,
    pub gathered: [u64; 6],
    pub consumed: [u64; 6],
    pub initialized_positions: bool,
}
fn err(e: V3Error) -> MigrationV4Error {
    match e {
        V3Error::Capacity => MigrationV4Error::Capacity,
        V3Error::Busy => MigrationV4Error::PartialSpatialDay,
        _ => MigrationV4Error::InvalidSnapshot,
    }
}
pub fn migrate_to_v4(bytes: &[u8]) -> Result<(WorldV3, MigrationReceiptV4), MigrationV4Error> {
    if bytes.starts_with(&COMPACT_MAGIC_V4) {
        WorldV3::from_compact_v4(bytes).map_err(err)?;
        return Err(MigrationV4Error::AlreadyModern);
    }
    let old = load_compatible_json(bytes).map_err(err)?;
    let (mut spatial, source_version, source_hash, initialized_positions) = match old {
        CompatibleWorld::Spatial(w) => {
            if w.spatial_version() >= 4 {
                return Err(MigrationV4Error::AlreadyModern);
            }
            if w.cursor.is_some() {
                return Err(MigrationV4Error::PartialSpatialDay);
            }
            let h = w.hash().map_err(err)?;
            (*w, 3, h, false)
        }
        CompatibleWorld::Legacy(w) => {
            if w.state.scenario != crate::Scenario::FiveFounders {
                return Err(MigrationV4Error::NotCanonical);
            }
            let (s, r) = migrate_pristine_arrival(bytes).map_err(|e| match e {
                MigrationError::LegacyProgress => MigrationV4Error::NonSpatialHistory,
                MigrationError::NotCanonical => MigrationV4Error::NotCanonical,
                _ => MigrationV4Error::InvalidSnapshot,
            })?;
            (s, r.source_version, r.source_hash, true)
        }
    };
    // This changes only versioned cognitive/scheduling structures. Actor positions,
    // all owned/shared/reserved resource ledgers, historical facts, pending future
    // days, RNG seed, life states, ages, routes and past decisions remain exact.
    spatial.enable_v4().map_err(err)?;
    if !spatial.valid() {
        return Err(MigrationV4Error::InvalidSnapshot);
    }
    let receipt = MigrationReceiptV4 {
        source_version,
        spatial_version: 4,
        source_hash,
        spatial_hash: spatial.hash().map_err(err)?,
        completed_day: spatial.day,
        pending_days: spatial.pending_days,
        entity_records: spatial.entities.len() as u32,
        gathered: spatial.gathered,
        consumed: spatial.consumed,
        initialized_positions,
    };
    Ok((spatial, receipt))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn progressed_spatial_v3_migrates_losslessly_at_boundary_with_pending_days() {
        let mut w = WorldV3::canonical(7);
        let camp = w.establish_settlement(1, "Camp").unwrap();
        for (r, n) in [
            (Resource::Wood, 10),
            (Resource::Stone, 4),
            (Resource::Fiber, 2),
        ] {
            w.gather(1, r, n).unwrap();
            w.deposit(1, camp, r, n).unwrap();
        }
        w.propose_structure(1, camp, StructureKind::BasicShelter)
            .unwrap();
        w.request_destination(2, Position { x: 25, y: 0 }).unwrap();
        w.advance(3, u32::MAX).unwrap();
        w.advance(5, 0).unwrap();
        let source = w.to_json().unwrap();
        let hash = w.hash().unwrap();
        let (v4, receipt) = migrate_to_v4(&source).unwrap();
        assert_eq!(
            (
                receipt.source_version,
                receipt.spatial_version,
                receipt.completed_day,
                receipt.pending_days
            ),
            (3, 4, 3, 5)
        );
        assert!(!receipt.initialized_positions);
        assert_eq!(receipt.source_hash, hash);
        assert_eq!(receipt.gathered, w.gathered);
        assert_eq!(receipt.consumed, w.consumed);
        assert_eq!(receipt.spatial_hash, v4.hash().unwrap());
        for (&id, e) in &w.entities {
            let a = &v4.entities[&id];
            assert_eq!(
                (
                    e.position,
                    e.age_years,
                    e.life,
                    e.health,
                    e.fatigue,
                    e.inventory
                ),
                (
                    a.position,
                    a.age_years,
                    a.life,
                    a.health,
                    a.fatigue,
                    a.inventory
                )
            );
            assert_eq!(e.mind, a.mind);
            assert_eq!(e.medical, a.medical);
            assert_eq!(e.route, a.route);
        }
        assert_eq!(w.settlements, v4.settlements);
        assert_eq!(w.memberships, v4.memberships);
        assert_eq!(w.chunks, v4.chunks);
        assert_eq!(w.to_json().unwrap(), source);
        let copy = WorldV3::from_compact_v4(&v4.to_compact_v4().unwrap()).unwrap();
        assert_eq!(copy.hash().unwrap(), v4.hash().unwrap());
        w.advance(0, 1).unwrap();
        assert!(matches!(
            migrate_to_v4(&w.to_json().unwrap()),
            Err(MigrationV4Error::PartialSpatialDay)
        ));
    }
    #[test]
    fn legacy_pristine_allowed_and_progressed_rejected_without_rewrite() {
        for version in [1, 2] {
            let mut old = if version == 1 {
                crate::World::new(9, crate::Scenario::FiveFounders)
            } else {
                crate::World::autonomous(9, crate::Scenario::FiveFounders)
            };
            let raw = old.to_json().unwrap();
            let (v4, r) = migrate_to_v4(&raw).unwrap();
            assert_eq!(r.source_version, version);
            assert!(r.initialized_positions);
            assert_eq!(r.entity_records, 5);
            assert_eq!(r.source_hash, old.hash_hex().unwrap());
            assert!(v4.entities.values().all(|e| e.position == Position::ORIGIN));
            assert!(matches!(
                migrate_to_v4(&v4.to_json().unwrap()),
                Err(MigrationV4Error::AlreadyModern)
            ));
            old.advance(2).unwrap();
            let progressed = old.to_json().unwrap();
            assert!(matches!(
                migrate_to_v4(&progressed),
                Err(MigrationV4Error::NonSpatialHistory)
            ));
            assert_eq!(
                crate::World::from_json(&progressed)
                    .unwrap()
                    .to_json()
                    .unwrap(),
                progressed
            );
        }
    }
}
