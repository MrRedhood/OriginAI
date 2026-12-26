//! Optional persistent soil fertility for the existing one-plot fictional farm.
//! All quantities are game balance only; no agronomic or environmental advice.
use super::*;
const SOIL_FLOOR: u8 = 30;
const FALLOW_INTERVAL: u32 = 30;
const AMEND_GAIN: u8 = 6;
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SoilPlantV20 {
    pub planted_day: u32,
    pub fertility: u8,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SoilSiteV20 {
    pub settlement: u64,
    pub base: u8,
    pub current: u8,
    pub last_day: u32,
    pub active_plant: Option<SoilPlantV20>,
    pub fallow_anchor: Option<u32>,
    pub harvests: u32,
    pub last_harvest_day: Option<u32>,
    pub depleted: u64,
    pub natural_recovered: u64,
    pub amendments: u32,
    pub compost_recovered: u64,
    pub last_amender: Option<u64>,
    pub last_amend_day: Option<u32>,
    pub last_amend_gain: u8,
}
impl SoilSiteV20 {
    fn new(settlement: u64, base: u8, day: u32) -> Self {
        Self {
            settlement,
            base,
            current: base,
            last_day: day,
            active_plant: None,
            fallow_anchor: Some(day),
            harvests: 0,
            last_harvest_day: None,
            depleted: 0,
            natural_recovered: 0,
            amendments: 0,
            compost_recovered: 0,
            last_amender: None,
            last_amend_day: None,
            last_amend_gain: 0,
        }
    }
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SoilV20 {
    started_day: u32,
    enabled: bool,
    baseline_compost_used: u64,
    pub(super) sites: BTreeMap<u64, SoilSiteV20>,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SoilSummaryV20 {
    pub enabled: bool,
    pub sites: u32,
    pub harvests: u64,
    pub depleted: u64,
    pub natural_recovered: u64,
    pub compost_used: u64,
    pub compost_recovered: u64,
}
impl WorldV3 {
    pub(in crate::world_v3) fn soil_compost_spent_v20(&self) -> u64 {
        self.soil_v20.as_ref().map_or(0, |b| {
            b.sites.values().map(|r| u64::from(r.amendments)).sum()
        })
    }
    pub fn enable_v20(&mut self) -> Result<(), V3Error> {
        self.ensure_boundary()?;
        if self.pending_days != 0 {
            return Err(V3Error::Busy);
        }
        if self.soil_v20.is_some() {
            return Ok(());
        }
        if self.spatial_version() != 19 {
            return Err(V3Error::Invalid);
        }
        let baseline_compost_used =
            self.processing_totals_v6().ok_or(V3Error::BadSave)?.3[GoodV6::Compost as usize];
        self.soil_v20 = Some(SoilV20 {
            started_day: self.day,
            enabled: false,
            baseline_compost_used,
            sites: BTreeMap::new(),
        });
        Ok(())
    }
    pub fn canonical_v20(seed: u64) -> Self {
        let mut w = Self::canonical_v19(seed);
        w.enable_v20().expect("arrival");
        w
    }
    pub fn synthetic_region_v20(seed: u64, count: usize) -> Result<Self, V3Error> {
        let mut w = Self::synthetic_region_v19(seed, count)?;
        w.enable_v20()?;
        Ok(w)
    }
    pub fn synthetic_region_with_record_limit_v20(
        seed: u64,
        count: usize,
        limit: u32,
    ) -> Result<Self, V3Error> {
        let mut w = Self::synthetic_region_with_record_limit_v19(seed, count, limit)?;
        w.enable_v20()?;
        Ok(w)
    }
    /// Disabling freezes new depletion/recovery/amendment, not magically
    /// restoring already changed soil. No catch-up for disabled fallow days.
    pub fn set_soil_care_v20(&mut self, enabled: bool) -> Result<(), V3Error> {
        self.ensure_boundary()?;
        if self.pending_days != 0 {
            return Err(V3Error::Busy);
        }
        let b = self.soil_v20.as_mut().ok_or(V3Error::Invalid)?;
        if b.enabled != enabled {
            b.enabled = enabled;
            for r in b.sites.values_mut() {
                if r.fallow_anchor.is_some() {
                    r.fallow_anchor = Some(self.day);
                    r.last_day = self.day;
                }
            }
        }
        Ok(())
    }
    fn soil_enabled_v20(&self) -> bool {
        self.soil_v20.as_ref().is_some_and(|b| b.enabled)
    }
    pub fn soil_site_v20(&self, id: u64) -> Option<&SoilSiteV20> {
        self.soil_v20.as_ref()?.sites.get(&id)
    }
    pub fn soil_summary_v20(&self) -> Option<SoilSummaryV20> {
        let b = self.soil_v20.as_ref()?;
        let mut s = SoilSummaryV20 {
            enabled: b.enabled,
            sites: b.sites.len() as u32,
            harvests: 0,
            depleted: 0,
            natural_recovered: 0,
            compost_used: 0,
            compost_recovered: 0,
        };
        for r in b.sites.values() {
            s.harvests += u64::from(r.harvests);
            s.depleted += r.depleted;
            s.natural_recovered += r.natural_recovered;
            s.compost_used += u64::from(r.amendments);
            s.compost_recovered += r.compost_recovered;
        }
        Some(s)
    }
    pub fn soil_fertility_v20(&self, id: u64) -> Option<u8> {
        self.field_fertility_v6(id)
            .map(|base| self.soil_site_v20(id).map_or(base, |r| r.current))
    }
    pub(super) fn prepare_soil_plant_v20(
        &self,
        id: u64,
        day: u32,
    ) -> Result<(u8, Option<SoilSiteV20>), V3Error> {
        let base = self.field_fertility_v6(id).ok_or(V3Error::Invalid)?;
        if !self.soil_enabled_v20() && self.soil_site_v20(id).is_none() {
            return Ok((base, None));
        }
        let mut r = self
            .soil_site_v20(id)
            .copied()
            .unwrap_or_else(|| SoilSiteV20::new(id, base, day));
        if r.active_plant.is_some() || r.last_day > day {
            return Err(V3Error::BadSave);
        }
        r.active_plant = Some(SoilPlantV20 {
            planted_day: day,
            fertility: r.current,
        });
        r.fallow_anchor = None;
        r.last_day = day;
        Ok((r.current, Some(r)))
    }
    pub(super) fn prepare_soil_harvest_v20(
        &self,
        id: u64,
        day: u32,
        yield_units: u32,
    ) -> Result<Option<SoilSiteV20>, V3Error> {
        let base = self.field_fertility_v6(id).ok_or(V3Error::Invalid)?;
        if !self.soil_enabled_v20() && self.soil_site_v20(id).is_none() {
            return Ok(None);
        }
        let mut r = self
            .soil_site_v20(id)
            .copied()
            .unwrap_or_else(|| SoilSiteV20::new(id, base, day));
        let p = self.farm_plot_v6(id).ok_or(V3Error::BadSave)?;
        if p.fertility != r.current
            || r.last_day > day
            || self.soil_site_v20(id).is_some()
                && r.active_plant
                    != Some(SoilPlantV20 {
                        planted_day: p.planted_day,
                        fertility: p.fertility,
                    })
        {
            return Err(V3Error::BadSave);
        }
        if self.soil_enabled_v20() {
            // Actual harvested material only, never merely planting or failed
            // crop. Max 8 provisional fertility units; bounded floor.
            let requested = (2 + yield_units / 3).min(8) as u8;
            let loss = requested.min(r.current.saturating_sub(SOIL_FLOOR));
            r.current -= loss;
            r.depleted = r
                .depleted
                .checked_add(u64::from(loss))
                .ok_or(V3Error::Overflow)?;
            r.harvests = r.harvests.checked_add(1).ok_or(V3Error::Overflow)?;
            r.last_harvest_day = Some(day);
        }
        r.active_plant = None;
        r.fallow_anchor = Some(day);
        r.last_day = day;
        Ok(Some(r))
    }
    pub(super) fn prepare_soil_failed_crop_v20(
        &self,
        id: u64,
        day: u32,
    ) -> Result<Option<SoilSiteV20>, V3Error> {
        let Some(mut r) = self.soil_site_v20(id).copied() else {
            return Ok(None);
        };
        if r.last_day > day || r.active_plant.is_none() {
            return Err(V3Error::BadSave);
        }
        r.active_plant = None;
        r.fallow_anchor = Some(day);
        r.last_day = day;
        Ok(Some(r))
    }
    pub(super) fn commit_soil_v20(&mut self, r: SoilSiteV20) {
        self.soil_v20
            .as_mut()
            .expect("prepared")
            .sites
            .insert(r.settlement, r);
    }
    /// Existing bounded settlement tick, one indexed site only. No crop or
    /// recovery labor conjured; at most one unit per 30 full fallow days.
    pub(super) fn soil_fallow_tick_v20(&mut self, id: u64, day: u32) -> Result<(), V3Error> {
        if !self.soil_enabled_v20() {
            return Ok(());
        }
        let Some(mut r) = self.soil_site_v20(id).copied() else {
            return Ok(());
        };
        let Some(anchor) = r.fallow_anchor else {
            return Ok(());
        };
        if self.farm_plot_v6(id).is_some() || anchor > day {
            return Err(V3Error::BadSave);
        }
        let periods = (day - anchor) / FALLOW_INTERVAL;
        let gain = periods.min(u32::from(r.base - r.current)) as u8;
        if gain == 0 {
            return Ok(());
        }
        r.current += gain;
        r.natural_recovered = r
            .natural_recovered
            .checked_add(u64::from(gain))
            .ok_or(V3Error::Overflow)?;
        r.fallow_anchor = Some(anchor + periods * FALLOW_INTERVAL);
        r.last_day = day;
        self.commit_soil_v20(r);
        Ok(())
    }
    /// Adult actual local voluntary work, after survival and other higher work.
    /// Only existing free communal Compost is spent; one actual actor-day and
    /// one amendment per site/day, no new farming resource.
    pub(super) fn soil_amend_work_v20(&mut self, actor: u64, day: u32) -> Result<bool, V3Error> {
        if !self.soil_enabled_v20() {
            return Ok(false);
        }
        let Some(&id) = self.memberships.get(&actor) else {
            return Ok(false);
        };
        let Some(mut r) = self.soil_site_v20(id).copied() else {
            return Ok(false);
        };
        if r.current >= r.base
            || r.fallow_anchor.is_none()
            || r.last_amend_day == Some(day)
            || self.farm_plot_v6(id).is_some()
        {
            return Ok(false);
        }
        let a = &self.entities[&actor];
        if a.life != Life::Alive
            || a.species != SpeciesId::Human
            || self.minor_v5(actor)
            || a.position != self.settlements[&id].position()
            || a.health < 60
            || a.fatigue > 70
            || a.hunger > 0
            || a.thirst > 0
            || a.medical.injury() >= 50
            || a.medical.illness() >= 50
            || self.worker_v4(actor).is_some()
            || self.has_processing_v6(actor)
            || self.migrating_v4(actor)
            || self.cargo_active_v10(actor)
            || self.expedition_active_v8(actor)
        {
            return Ok(false);
        }
        let p = a.mind.personality();
        let willingness = (u16::from(p.cooperation) + u16::from(p.patience)) / 2;
        if p.cooperation < 35
            || mix(self.seed
                ^ actor.rotate_left(29)
                ^ id.rotate_left(11)
                ^ u64::from(day)
                ^ 0xd2a7_118c_32e9_f650)
                % 100
                >= u64::from(willingness)
        {
            return Ok(false);
        }
        let gain = (r.base - r.current).min(AMEND_GAIN);
        r.amendments = r.amendments.checked_add(1).ok_or(V3Error::Overflow)?;
        r.compost_recovered = r
            .compost_recovered
            .checked_add(u64::from(gain))
            .ok_or(V3Error::Overflow)?;
        r.current += gain;
        r.last_amender = Some(actor);
        r.last_amend_day = Some(day);
        r.last_amend_gain = gain;
        r.last_day = day;
        if !self.consume_soil_compost_v20(id)? {
            return Ok(false);
        }
        // No outstanding task lease is forced; release any obsolete original
        // processing lease before recording this exclusive successful workday.
        self.release_processing_worker_v6(actor);
        let e = self.entities.get_mut(&actor).unwrap();
        e.fatigue = e.fatigue.saturating_add(6).min(100);
        e.mind.practice_v4();
        self.commit_soil_v20(r);
        Ok(true)
    }
    pub(super) fn valid_plot_fertility_v20(&self, id: u64, p: &FarmPlotV6) -> bool {
        let Some(base) = self.field_fertility_v6(id) else {
            return false;
        };
        match self.soil_site_v20(id) {
            None => p.fertility == base,
            Some(r) => {
                r.active_plant
                    == Some(SoilPlantV20 {
                        planted_day: p.planted_day,
                        fertility: p.fertility,
                    })
                    && r.current == p.fertility
            }
        }
    }
    pub(super) fn validate_soil_v20(&self, latest: u32) -> bool {
        let Some(b) = self.soil_v20.as_ref() else {
            return true;
        };
        if self.proficiency_v19.is_none()
            || b.started_day > self.day
            || b.sites.len() > self.settlements.len()
        {
            return false;
        }
        let mut harvests = BTreeMap::<u64, u32>::new();
        for j in self.processing_jobs_v6() {
            if j.recipe == RecipeV6::HarvestCrop && j.state == ProcessingStateV6::Completed {
                *harvests.entry(j.settlement).or_default() += 1;
            }
        }
        let mut total_compost = 0u64;
        for (&id, r) in &b.sites {
            let elapsed = u64::from(latest - b.started_day);
            if r.settlement != id
                || self.field_fertility_v6(id) != Some(r.base)
                || r.current < SOIL_FLOOR
                || r.current > r.base
                || r.last_day <= b.started_day
                || r.last_day > latest
                || r.harvests > harvests.get(&id).copied().unwrap_or(0)
                || r.depleted > 8 * u64::from(r.harvests)
                || r.natural_recovered > elapsed / u64::from(FALLOW_INTERVAL)
                || u64::from(r.amendments) > elapsed
                || r.compost_recovered < u64::from(r.amendments)
                || r.compost_recovered > u64::from(AMEND_GAIN) * u64::from(r.amendments)
                || u64::from(r.base)
                    .checked_add(r.natural_recovered)
                    .and_then(|n| n.checked_add(r.compost_recovered))
                    != u64::from(r.current).checked_add(r.depleted)
                || (r.harvests > 0) != r.last_harvest_day.is_some()
                || r.last_harvest_day
                    .is_some_and(|d| d <= b.started_day || d > r.last_day)
                || (r.amendments > 0) != r.last_amend_day.is_some()
                || (r.amendments > 0) != r.last_amender.is_some()
                || (r.amendments == 0 && r.last_amend_gain != 0)
                || (r.amendments > 0 && !(1..=AMEND_GAIN).contains(&r.last_amend_gain))
                || r.last_amend_day
                    .is_some_and(|d| d <= b.started_day || d > r.last_day)
                || r.last_amender.is_some_and(|a| {
                    !self.entities.get(&a).is_some_and(|e| {
                        e.species == SpeciesId::Human
                            && e.last_update >= r.last_amend_day.unwrap_or(u32::MAX)
                    })
                })
            {
                return false;
            }
            match (r.active_plant, r.fallow_anchor, self.farm_plot_v6(id)) {
                (Some(p), None, Some(f))
                    if p.planted_day == f.planted_day
                        && p.planted_day == r.last_day
                        && p.fertility == r.current
                        && p.fertility == f.fertility => {}
                (None, Some(anchor), None) if anchor <= r.last_day && anchor > b.started_day => (),
                _ => return false,
            }
            total_compost += u64::from(r.amendments);
        }
        self.processing_totals_v6().is_some_and(|t| {
            b.baseline_compost_used.checked_add(total_compost)
                == Some(t.3[GoodV6::Compost as usize])
        })
    }
}
