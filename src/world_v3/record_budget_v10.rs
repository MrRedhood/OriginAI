//! Explicit evidence-oriented synthetic lifetime-record reserve. Existing
//! canonical/default worlds retain 100,000 strict initial/living/record cap.
//! This is not a device RAM guarantee or a general million-actor policy.
use super::*;
pub const MAX_SYNTHETIC_RECORDS_V10: usize = 110_000;
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RecordBudgetV10 {
    max_lifetime_records: u32,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RecordCapacityV10 {
    pub total_records: u32,
    pub living: u32,
    pub ready_births: u32,
    pub initial_limit: u32,
    pub living_limit: u32,
    pub lifetime_limit: u32,
    pub opted_in: bool,
}
fn valid_limit(max: u32) -> bool {
    max as usize > MAX_POPULATION && max as usize <= MAX_SYNTHETIC_RECORDS_V10
}
impl WorldV3 {
    /// Exact synthetic opt-in at creation. Initial/live cap unchanged, only
    /// lifetime identities get explicit bounded extra room.
    pub fn synthetic_region_with_record_limit_v10(
        seed: u64,
        count: usize,
        max: u32,
    ) -> Result<Self, V3Error> {
        if !valid_limit(max) {
            return Err(V3Error::Invalid);
        }
        let mut w = Self::synthetic_region_v10(seed, count)?;
        w.configure_record_limit_v10(max)?;
        Ok(w)
    }
    /// Only once, before any simulation day is queued, in explicit v10
    /// synthetic scenarios. No hidden automatic bump, no canonical override.
    pub fn configure_record_limit_v10(&mut self, max: u32) -> Result<(), V3Error> {
        self.ensure_boundary()?;
        if !(10..=20).contains(&self.spatial_version())
            || self.scenario != ScenarioV3::Synthetic
            || self.day != 0
            || self.pending_days != 0
            || self.record_budget_v10.is_some()
            || !valid_limit(max)
            || self.population_size() > max as usize
        {
            return Err(V3Error::Invalid);
        }
        self.record_budget_v10 = Some(RecordBudgetV10 {
            max_lifetime_records: max,
        });
        Ok(())
    }
    pub fn lifetime_record_limit_v10(&self) -> usize {
        self.record_budget_v10
            .as_ref()
            .map_or(MAX_POPULATION, |b| b.max_lifetime_records as usize)
    }
    pub fn record_capacity_v10(&self) -> RecordCapacityV10 {
        RecordCapacityV10 {
            total_records: self.population_size() as u32,
            living: self.get_living_entities() as u32,
            ready_births: self
                .pregnancies_v5()
                .filter(|p| p.status == PregnancyStatusV5::Ready)
                .count() as u32,
            initial_limit: MAX_POPULATION as u32,
            living_limit: MAX_POPULATION as u32,
            lifetime_limit: self.lifetime_record_limit_v10() as u32,
            opted_in: self.record_budget_v10.is_some(),
        }
    }
    pub(super) fn validate_record_budget_v10(&self) -> bool {
        self.record_budget_v10.as_ref().is_none_or(|b| {
            (10..=20).contains(&self.spatial_version())
                && self.scenario == ScenarioV3::Synthetic
                && valid_limit(b.max_lifetime_records)
        })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn synthetic_reserve_is_explicit_persistent_bounded_and_never_available_to_canon() {
        let mut w = WorldV3::synthetic_region_v10(7, 5).unwrap();
        assert_eq!(w.record_capacity_v10().lifetime_limit, 100_000);
        assert!(!w.record_capacity_v10().opted_in);
        let before = w.hash().unwrap();
        for max in [0, 100_000, 110_001, u32::MAX] {
            assert_eq!(w.configure_record_limit_v10(max), Err(V3Error::Invalid));
        }
        assert_eq!(w.hash().unwrap(), before);
        w.configure_record_limit_v10(108_000).unwrap();
        let report = w.record_capacity_v10();
        assert_eq!(
            (
                report.initial_limit,
                report.living_limit,
                report.lifetime_limit
            ),
            (100_000, 100_000, 108_000)
        );
        assert!(report.opted_in);
        assert!(w.valid());
        assert_ne!(w.hash().unwrap(), before);
        let copy = WorldV3::from_compact_v10(&w.to_compact_v10().unwrap()).unwrap();
        assert_eq!(copy.record_capacity_v10(), report);
        assert_eq!(copy.hash().unwrap(), w.hash().unwrap());
        assert_eq!(w.configure_record_limit_v10(110_000), Err(V3Error::Invalid));
        let mut canonical = WorldV3::canonical_v10(7);
        let old = canonical.hash().unwrap();
        assert_eq!(
            canonical.configure_record_limit_v10(110_000),
            Err(V3Error::Invalid)
        );
        assert_eq!(canonical.hash().unwrap(), old);
        assert_eq!(canonical.record_capacity_v10().lifetime_limit, 100_000);
        let mut v9 = WorldV3::synthetic_region_v9(7, 5).unwrap();
        let old = v9.hash().unwrap();
        assert_eq!(
            v9.configure_record_limit_v10(110_000),
            Err(V3Error::Invalid)
        );
        assert_eq!(v9.hash().unwrap(), old);
        let (migrated, _) = migrate_to_v10(&v9.to_compact_v9().unwrap()).unwrap();
        assert_eq!(migrated.record_capacity_v10().lifetime_limit, 100_000);
        let mut advanced = WorldV3::synthetic_region_v10(7, 5).unwrap();
        advanced.advance(1, u32::MAX).unwrap();
        assert_eq!(
            advanced.configure_record_limit_v10(110_000),
            Err(V3Error::Invalid)
        );
    }
    #[test]
    fn malformed_record_budget_cannot_smuggle_capacity_into_canon_or_old_schema() {
        let mut canonical = WorldV3::canonical_v10(7);
        canonical.record_budget_v10 = Some(RecordBudgetV10 {
            max_lifetime_records: 110_000,
        });
        assert!(!canonical.valid());
        assert!(WorldV3::from_json(&canonical.to_json().unwrap()).is_err());
        let mut old = WorldV3::synthetic_region_v9(7, 5).unwrap();
        old.record_budget_v10 = Some(RecordBudgetV10 {
            max_lifetime_records: 110_000,
        });
        assert!(!old.valid());
        assert!(WorldV3::from_json(&old.to_json().unwrap()).is_err());
        let mut big = WorldV3::synthetic_region_v10(7, 5).unwrap();
        big.record_budget_v10 = Some(RecordBudgetV10 {
            max_lifetime_records: 110_001,
        });
        assert!(!big.valid());
        assert!(WorldV3::from_json(&big.to_json().unwrap()).is_err());
    }
    #[test]
    #[ignore = "explicit 100k identity evidence fixture; run optimized/nightly outside ordinary parallel unit gate"]
    fn actual_100k_live_cap_and_opted_in_lifetime_reserve_retain_historical_identity() {
        let mut w = WorldV3::synthetic_region_with_record_limit_v10(7, 100_000, 110_000).unwrap();
        assert_eq!(w.record_capacity_v10().living, 100_000);
        assert_eq!(
            w.spawn_synthetic(SpeciesId::Human, 22, Position::ORIGIN),
            Err(V3Error::Capacity)
        );
        w.retire_synthetic(1).unwrap();
        let id = w
            .spawn_synthetic(SpeciesId::Human, 22, Position::ORIGIN)
            .unwrap();
        assert_eq!(id, 100_001);
        assert_eq!(w.entity(1).unwrap().life(), Life::RetiredSynthetic);
        assert_eq!(w.entity(id).unwrap().life(), Life::Alive);
        assert_eq!(w.next_entity_id(), 100_002);
        let c = w.record_capacity_v10();
        assert_eq!(
            (c.total_records, c.living, c.lifetime_limit),
            (100_001, 100_000, 110_000)
        );
        assert!(w.valid());
    }
}
