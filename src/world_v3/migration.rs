//! Explicit safe migration for pristine legacy canonical arrival snapshots.
//! Existing progressed snapshots must continue on the original model until a
//! non-lossy rule for placing legacy shared ledgers and spatial facts is approved.
use super::*;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MigrationError {
    InvalidSnapshot,
    NotLegacy,
    NotCanonical,
    LegacyProgress,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MigrationReceipt {
    pub source_version: u32,
    pub source_hash: String,
    pub spatial_version: u32,
    pub spatial_hash: String,
    pub carried_resource_units: u64,
}

/// Convert only a replay-verified, pristine day-zero canonical legacy world. No
/// past days, pending work, directives, shared stock, memories or decisions can
/// be dropped. The new procedural natural resources follow the v3 terrain model;
/// the prior unlocated wild ledger is not copied or fabricated into deposits.
/// This explicit operation starts the new model at original arrival, preserving
/// the seed and exact canonical founders. It is never invoked by the ordinary
/// backward-compatible loader, which retains v1/v2 trajectories.
pub fn migrate_pristine_arrival(
    bytes: &[u8],
) -> Result<(WorldV3, MigrationReceipt), MigrationError> {
    let parsed = load_compatible_json(bytes).map_err(|_| MigrationError::InvalidSnapshot)?;
    let CompatibleWorld::Legacy(old) = parsed else {
        return Err(MigrationError::NotLegacy);
    };
    if old.state.scenario != crate::Scenario::FiveFounders {
        return Err(MigrationError::NotCanonical);
    }
    if old.day() != 0 {
        return Err(MigrationError::LegacyProgress);
    }
    let source_version = old.version();
    let source_hash = old
        .hash_hex()
        .map_err(|_| MigrationError::InvalidSnapshot)?;
    let pristine = if source_version == 1 {
        crate::World::new(old.state.seed, crate::Scenario::FiveFounders)
    } else {
        crate::World::autonomous(old.state.seed, crate::Scenario::FiveFounders)
    };
    if pristine
        .hash_hex()
        .map_err(|_| MigrationError::InvalidSnapshot)?
        != source_hash
    {
        // Includes future commands and pending days, even at day zero.
        return Err(MigrationError::LegacyProgress);
    }
    let spatial = WorldV3::canonical(old.state.seed);
    let spatial_hash = spatial
        .hash()
        .map_err(|_| MigrationError::InvalidSnapshot)?;
    Ok((
        spatial,
        MigrationReceipt {
            source_version,
            source_hash,
            spatial_version: 3,
            spatial_hash,
            carried_resource_units: 0,
        },
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pristine_v1_and_v2_migrate_without_losing_progress() {
        for version in [1, 2] {
            let old = if version == 1 {
                crate::World::new(42, crate::Scenario::FiveFounders)
            } else {
                crate::World::autonomous(42, crate::Scenario::FiveFounders)
            };
            let bytes = old.to_json().unwrap();
            let (w, receipt) = migrate_pristine_arrival(&bytes).unwrap();
            assert_eq!(receipt.source_version, version);
            assert_eq!(receipt.source_hash, old.hash_hex().unwrap());
            assert_eq!(receipt.spatial_hash, w.hash().unwrap());
            assert_eq!(w.get_living_humans(), 5);
            for f in old.founders() {
                let e = w.entity(u64::from(f.id)).unwrap();
                assert_eq!(e.name(), f.name);
                assert_eq!(e.age_years(), f.age);
                if let Some(s) = old.society() {
                    assert_eq!(
                        e.mind().personality(),
                        &s.minds[(f.id - 1) as usize].personality
                    );
                    assert_eq!(e.mind().emotions(), &s.minds[(f.id - 1) as usize].emotions);
                }
            }
        }
    }
    #[test]
    fn progressed_or_pending_legacy_never_silently_converts() {
        let mut old = crate::World::autonomous(42, crate::Scenario::FiveFounders);
        old.schedule(crate::Directive {
            day: 1,
            founder: 1,
            action: crate::Action::Gather,
        })
        .unwrap();
        assert!(matches!(
            migrate_pristine_arrival(&old.to_json().unwrap()),
            Err(MigrationError::LegacyProgress)
        ));
        old.advance(4).unwrap();
        let bytes = old.to_json().unwrap();
        assert!(matches!(
            migrate_pristine_arrival(&bytes),
            Err(MigrationError::LegacyProgress)
        ));
        assert_eq!(
            load_compatible_json(&bytes).unwrap().to_json().unwrap(),
            bytes
        );
        let drought = crate::World::new(42, crate::Scenario::Drought);
        assert!(matches!(
            migrate_pristine_arrival(&drought.to_json().unwrap()),
            Err(MigrationError::NotCanonical)
        ));
    }
}
