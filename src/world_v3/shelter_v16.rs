//! Optional finite daily protection from an actually built, usable local communal shelter.
//! A claim records one day's health benefit, not permanent residence, exclusive ownership,
//! bed assignment, or a promise that a travelling resident will arrive before others.
use super::*;
const MAX_DAILY_PLACES: u8 = 4;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ShelterClaimV16 {
    pub actor: u64,
    pub capacity_at_claim: u8,
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ShelterUseV16 {
    pub settlement: u64,
    pub last_day: u32,
    pub total_protected_days: u64,
    pub claims: Vec<ShelterClaimV16>,
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ShelterV16 {
    started_day: u32,
    enabled: bool,
    pub(super) sites: BTreeMap<u64, ShelterUseV16>,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ShelterSummaryV16 {
    pub enabled: bool,
    pub sites: u32,
    pub total_protected_days: u64,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ShelterAvailabilityV16 {
    pub day: u32,
    pub capacity: u8,
    pub used_today: u8,
    pub remaining: u8,
}

pub(super) struct PreparedShelterV16(ShelterUseV16);

impl WorldV3 {
    pub fn enable_v16(&mut self) -> Result<(), V3Error> {
        self.ensure_boundary()?;
        if self.pending_days != 0 {
            return Err(V3Error::Busy);
        }
        if self.shelter_v16.is_some() {
            return Ok(());
        }
        if self.spatial_version() != 15 {
            return Err(V3Error::Invalid);
        }
        self.shelter_v16 = Some(ShelterV16 {
            started_day: self.day,
            enabled: false,
            sites: BTreeMap::new(),
        });
        Ok(())
    }
    pub fn canonical_v16(seed: u64) -> Self {
        let mut w = Self::canonical_v15(seed);
        w.enable_v16().expect("arrival");
        w
    }
    pub fn synthetic_region_v16(seed: u64, count: usize) -> Result<Self, V3Error> {
        let mut w = Self::synthetic_region_v15(seed, count)?;
        w.enable_v16()?;
        Ok(w)
    }
    pub fn synthetic_region_with_record_limit_v16(
        seed: u64,
        count: usize,
        limit: u32,
    ) -> Result<Self, V3Error> {
        let mut w = Self::synthetic_region_with_record_limit_v15(seed, count, limit)?;
        w.enable_v16()?;
        Ok(w)
    }
    pub fn set_finite_shelter_v16(&mut self, enabled: bool) -> Result<(), V3Error> {
        self.ensure_boundary()?;
        if self.pending_days != 0 {
            return Err(V3Error::Busy);
        }
        self.shelter_v16.as_mut().ok_or(V3Error::Invalid)?.enabled = enabled;
        Ok(())
    }
    pub fn shelter_summary_v16(&self) -> Option<ShelterSummaryV16> {
        let b = self.shelter_v16.as_ref()?;
        Some(ShelterSummaryV16 {
            enabled: b.enabled,
            sites: b.sites.len() as u32,
            total_protected_days: b.sites.values().map(|r| r.total_protected_days).sum(),
        })
    }
    pub fn shelter_use_v16(&self, id: u64) -> Option<&ShelterUseV16> {
        self.shelter_v16.as_ref()?.sites.get(&id)
    }
    /// Provisional game balance, not a physical building occupancy standard.
    /// Existing construction supports one BasicShelter per site, not multiple dwellings.
    pub fn shelter_capacity_v16(&self, id: u64) -> u8 {
        if !self.usable_shelter_v6(id) {
            return 0;
        }
        self.condition_v6(id, StructureKind::BasicShelter)
            .map_or(MAX_DAILY_PLACES, |c| {
                c.durability.div_ceil(25).min(MAX_DAILY_PLACES)
            })
    }
    /// For the current scheduler day (or the next day when at a boundary).
    pub fn shelter_availability_v16(&self, id: u64) -> Option<ShelterAvailabilityV16> {
        self.shelter_v16.as_ref()?;
        self.settlements.get(&id)?;
        let day = self
            .cursor
            .as_ref()
            .map_or(self.day.saturating_add(1), |c| c.day);
        Some(self.shelter_availability_at_v16(id, day))
    }
    fn shelter_availability_at_v16(&self, id: u64, day: u32) -> ShelterAvailabilityV16 {
        let capacity = self.shelter_capacity_v16(id);
        let used_today = self
            .shelter_use_v16(id)
            .filter(|r| r.last_day == day)
            .map_or(0, |r| r.claims.len() as u8);
        ShelterAvailabilityV16 {
            day,
            capacity,
            used_today,
            remaining: capacity.saturating_sub(used_today),
        }
    }
    /// A potential shelter destination, never a reserved place for an actor who is travelling.
    pub(super) fn shelter_destination_v16(&self, id: u64, day: u32) -> bool {
        if !self.shelter_v16.as_ref().is_some_and(|b| b.enabled) {
            return self.usable_shelter_v6(id);
        }
        let day = if self.cursor.is_none() {
            day.max(self.day.saturating_add(1))
        } else {
            day
        };
        self.shelter_availability_at_v16(id, day).remaining > 0
    }
    /// Local autonomous survival choice. No relocation, inventory, family, construction,
    /// or social state changes. A used slot represents the already applied daily health
    /// benefit and cannot be reused if the actor later moves, dies or the shelter is damaged.
    pub(super) fn prepare_health_shelter_v16(
        &self,
        actor: u64,
        day: u32,
        weather: crate::environment_v3::Weather,
    ) -> Result<(bool, Option<PreparedShelterV16>), V3Error> {
        if !self.shelter_v16.as_ref().is_some_and(|b| b.enabled) {
            return Ok((self.sheltered(actor), None));
        }
        let Some(&id) = self.memberships.get(&actor) else {
            return Ok((false, None));
        };
        let Some(e) = self.entities.get(&actor) else {
            return Err(V3Error::BadSave);
        };
        if e.life != Life::Alive
            || e.species != SpeciesId::Human
            || e.position != self.settlements[&id].position()
            || e.last_update >= day
        {
            return Ok((false, None));
        }
        let available = self.shelter_availability_at_v16(id, day);
        if available.remaining == 0 {
            return Ok((false, None));
        }
        let hazard = weather.storm || weather.exposure_damage(false) > 0;
        let rest_needed =
            e.health < 85 || e.fatigue >= 45 || e.medical.injury() > 0 || e.medical.illness() > 0;
        let cautious = e.mind.personality().risk_tolerance < 50;
        if !(hazard || rest_needed || cautious) {
            return Ok((false, None));
        }
        let b = self.shelter_v16.as_ref().expect("enabled");
        let mut r = b.sites.get(&id).cloned().unwrap_or_else(|| ShelterUseV16 {
            settlement: id,
            last_day: day,
            total_protected_days: 0,
            claims: Vec::new(),
        });
        if r.last_day > day {
            return Err(V3Error::BadSave);
        }
        if r.last_day != day {
            r.last_day = day;
            r.claims.clear();
        }
        if r.claims.iter().any(|c| c.actor == actor) {
            return Err(V3Error::BadSave);
        }
        r.total_protected_days = r
            .total_protected_days
            .checked_add(1)
            .ok_or(V3Error::Overflow)?;
        r.claims.push(ShelterClaimV16 {
            actor,
            capacity_at_claim: available.capacity,
        });
        Ok((true, Some(PreparedShelterV16(r))))
    }
    pub(super) fn commit_health_shelter_v16(&mut self, p: PreparedShelterV16) {
        let r = p.0;
        self.shelter_v16
            .as_mut()
            .expect("prepared shelter")
            .sites
            .insert(r.settlement, r);
    }
    pub(super) fn validate_shelter_v16(&self, latest: u32) -> bool {
        let Some(b) = self.shelter_v16.as_ref() else {
            return true;
        };
        if self.rations_v15.is_none()
            || b.started_day > self.day
            || b.sites.len() > self.settlements.len()
        {
            return false;
        }
        let mut retained = BTreeSet::new();
        b.sites.iter().all(|(&id, r)| {
            id == r.settlement
                && self.settlements.contains_key(&id)
                && r.last_day > b.started_day
                && r.last_day <= latest
                && !r.claims.is_empty()
                && r.claims.len() <= usize::from(MAX_DAILY_PLACES)
                && r.total_protected_days >= r.claims.len() as u64
                && r.total_protected_days
                    <= u64::from(r.last_day - b.started_day) * u64::from(MAX_DAILY_PLACES)
                && r.claims.iter().enumerate().all(|(i, c)| {
                    usize::from(c.capacity_at_claim) > i
                        && c.capacity_at_claim <= MAX_DAILY_PLACES
                        && retained.insert((r.last_day, c.actor))
                        && self.entities.get(&c.actor).is_some_and(|e| {
                            e.species == SpeciesId::Human && e.last_update >= r.last_day
                        })
                })
        })
    }
}
