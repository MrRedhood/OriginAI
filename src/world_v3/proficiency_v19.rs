//! Optional work-proven processing specialization. Game balance, not a real
//! credential, wage model, assigned occupation, or generalized education system.
use super::*;
pub const PROFICIENCY_DOMAINS_V19: usize = 5;
pub const PRACTICE_THRESHOLD_V19: u32 = 6;
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[repr(u8)]
pub enum WorkDomainV19 {
    MaterialCraft,
    Recycling,
    Agriculture,
    StructuralUpkeep,
    Utilities,
}
impl WorkDomainV19 {
    pub fn index(self) -> usize {
        self as usize
    }
    pub fn for_recipe(recipe: RecipeV6) -> Self {
        match recipe {
            RecipeV6::PrimitiveTool
            | RecipeV6::SplitTimber
            | RecipeV6::DressStone
            | RecipeV6::TwistFiber => Self::MaterialCraft,
            RecipeV6::RecoverFuel
            | RecipeV6::RecoverAggregate
            | RecipeV6::Compost
            | RecipeV6::RecoverToolParts => Self::Recycling,
            RecipeV6::SelectSeed | RecipeV6::PlantCrop | RecipeV6::HarvestCrop => Self::Agriculture,
            RecipeV6::RepairShelter
            | RecipeV6::RepairStorage
            | RecipeV6::DemolishShelter
            | RecipeV6::DemolishStorage => Self::StructuralUpkeep,
            RecipeV6::TreatWater | RecipeV6::HeatCamp => Self::Utilities,
        }
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorkProfileV19 {
    pub actor: u64,
    pub days: [u32; PROFICIENCY_DOMAINS_V19],
    pub work: [u32; PROFICIENCY_DOMAINS_V19],
    pub last_day: u32,
    pub last_job: u64,
    pub last_domain: WorkDomainV19,
    pub last_units: u32,
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProficiencyV19 {
    started_day: u32,
    enabled: bool,
    baseline_progress: [u64; PROFICIENCY_DOMAINS_V19],
    pub(super) profiles: BTreeMap<u64, WorkProfileV19>,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ProficiencySummaryV19 {
    pub enabled: bool,
    pub profiles: u32,
    pub days: [u64; PROFICIENCY_DOMAINS_V19],
    pub work: [u64; PROFICIENCY_DOMAINS_V19],
    pub bonus: [u64; PROFICIENCY_DOMAINS_V19],
}
impl WorldV3 {
    fn domain_progress_v19(&self) -> [u64; PROFICIENCY_DOMAINS_V19] {
        let mut progress = [0; PROFICIENCY_DOMAINS_V19];
        for j in self.processing_jobs_v6() {
            progress[WorkDomainV19::for_recipe(j.recipe).index()] += u64::from(j.progress);
        }
        progress
    }
    pub fn enable_v19(&mut self) -> Result<(), V3Error> {
        self.ensure_boundary()?;
        if self.pending_days != 0 {
            return Err(V3Error::Busy);
        }
        if self.proficiency_v19.is_some() {
            return Ok(());
        }
        if self.spatial_version() != 18 {
            return Err(V3Error::Invalid);
        }
        self.proficiency_v19 = Some(ProficiencyV19 {
            started_day: self.day,
            enabled: false,
            baseline_progress: self.domain_progress_v19(),
            profiles: BTreeMap::new(),
        });
        Ok(())
    }
    pub fn canonical_v19(seed: u64) -> Self {
        let mut w = Self::canonical_v18(seed);
        w.enable_v19().expect("arrival");
        w
    }
    pub fn synthetic_region_v19(seed: u64, count: usize) -> Result<Self, V3Error> {
        let mut w = Self::synthetic_region_v18(seed, count)?;
        w.enable_v19()?;
        Ok(w)
    }
    pub fn synthetic_region_with_record_limit_v19(
        seed: u64,
        count: usize,
        limit: u32,
    ) -> Result<Self, V3Error> {
        let mut w = Self::synthetic_region_with_record_limit_v18(seed, count, limit)?;
        w.enable_v19()?;
        Ok(w)
    }
    pub fn set_work_proficiency_v19(&mut self, enabled: bool) -> Result<(), V3Error> {
        self.ensure_boundary()?;
        if self.pending_days != 0 {
            return Err(V3Error::Busy);
        }
        self.proficiency_v19
            .as_mut()
            .ok_or(V3Error::Invalid)?
            .enabled = enabled;
        Ok(())
    }
    pub fn work_profile_v19(&self, actor: u64) -> Option<&WorkProfileV19> {
        self.proficiency_v19.as_ref()?.profiles.get(&actor)
    }
    pub fn proficiency_summary_v19(&self) -> Option<ProficiencySummaryV19> {
        let b = self.proficiency_v19.as_ref()?;
        let mut s = ProficiencySummaryV19 {
            enabled: b.enabled,
            profiles: b.profiles.len() as u32,
            days: [0; PROFICIENCY_DOMAINS_V19],
            work: [0; PROFICIENCY_DOMAINS_V19],
            bonus: [0; PROFICIENCY_DOMAINS_V19],
        };
        for p in b.profiles.values() {
            for i in 0..PROFICIENCY_DOMAINS_V19 {
                s.days[i] += u64::from(p.days[i]);
                s.work[i] += u64::from(p.work[i]);
                s.bonus[i] += u64::from(p.work[i] - p.days[i]);
            }
        }
        Some(s)
    }
    /// Called only after ordinary eligibility, independent acceptance and an
    /// actual original processing lease. Prepare without mutating proficiency.
    pub(super) fn prepare_processing_proficiency_v19(
        &self,
        actor: u64,
        j: &ProcessingJobV6,
        day: u32,
    ) -> Result<(u32, Option<WorkProfileV19>), V3Error> {
        if !self.proficiency_v19.as_ref().is_some_and(|b| b.enabled) {
            return Ok((1, None));
        }
        let domain = WorkDomainV19::for_recipe(j.recipe);
        let i = domain.index();
        let remaining = j.required.checked_sub(j.progress).ok_or(V3Error::BadSave)?;
        if remaining == 0 || j.worker != Some(actor) {
            return Err(V3Error::BadSave);
        }
        let mut p = self
            .work_profile_v19(actor)
            .copied()
            .unwrap_or(WorkProfileV19 {
                actor,
                days: [0; PROFICIENCY_DOMAINS_V19],
                work: [0; PROFICIENCY_DOMAINS_V19],
                last_day: 0,
                last_job: 0,
                last_domain: domain,
                last_units: 0,
            });
        if p.last_day >= day {
            return Err(V3Error::BadSave);
        }
        // At most one extra useful labor unit. An action with only one unit
        // remaining never receives an artificial extra or alternative output.
        let bonus = p.days[i] >= PRACTICE_THRESHOLD_V19
            && remaining > 1
            && (u64::from(day) + actor).is_multiple_of(3);
        let units = 1 + u32::from(bonus);
        p.days[i] = p.days[i].checked_add(1).ok_or(V3Error::Overflow)?;
        p.work[i] = p.work[i].checked_add(units).ok_or(V3Error::Overflow)?;
        p.last_day = day;
        p.last_job = j.id;
        p.last_domain = domain;
        p.last_units = units;
        Ok((units, Some(p)))
    }
    /// Commit only after the same real existing processing work/recipe has
    /// succeeded. No additional labor lease, material transfer or tool action.
    pub(super) fn commit_processing_proficiency_v19(&mut self, p: WorkProfileV19) {
        self.proficiency_v19
            .as_mut()
            .expect("prepared")
            .profiles
            .insert(p.actor, p);
    }
    pub(super) fn validate_proficiency_v19(&self, latest: u32) -> bool {
        let Some(b) = self.proficiency_v19.as_ref() else {
            return true;
        };
        if self.demand_cargo_v18.is_none()
            || b.started_day > self.day
            || b.profiles.len() > self.entities.len()
        {
            return false;
        }
        let mut sum = [0u64; PROFICIENCY_DOMAINS_V19];
        for (&id, p) in &b.profiles {
            if p.actor != id
                || p.last_day <= b.started_day
                || p.last_day > latest
                || !(1..=2).contains(&p.last_units)
                || p.days[p.last_domain.index()] == 0
                || p.work[p.last_domain.index()] < p.last_units
                || p.days.iter().map(|&n| u64::from(n)).sum::<u64>()
                    > u64::from(latest - b.started_day)
                || !self
                    .entities
                    .get(&id)
                    .is_some_and(|e| e.species == SpeciesId::Human && e.last_update >= p.last_day)
                || !self.processing_job_v6(p.last_job).is_some_and(|j| {
                    WorkDomainV19::for_recipe(j.recipe) == p.last_domain
                        && j.posted_day <= p.last_day
                        && j.progress >= p.last_units
                })
            {
                return false;
            }
            if p.last_units == 2
                && (p.days[p.last_domain.index()] <= PRACTICE_THRESHOLD_V19
                    || !(u64::from(p.last_day) + id).is_multiple_of(3))
            {
                return false;
            }
            for (i, total) in sum.iter_mut().enumerate() {
                if p.work[i] < p.days[i]
                    || p.work[i] - p.days[i] > p.days[i].saturating_sub(PRACTICE_THRESHOLD_V19)
                {
                    return false;
                }
                *total += u64::from(p.work[i]);
            }
        }
        let progress = self.domain_progress_v19();
        (0..PROFICIENCY_DOMAINS_V19).all(|i| {
            b.baseline_progress[i]
                .checked_add(sum[i])
                .is_some_and(|v| v <= progress[i])
        })
    }
}
