//! Optional diffusion of the already implemented fictional survey calibration.
//! No invented knowledge, remote sharing, instant adoption or recursive credentials.
use super::*;
const DEMO_WINDOW: u32 = 7;
const DEMO_RAW: [u32; 6] = [0, 0, 0, 1, 1, 0];

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SurveyDemonstrationV17 {
    pub source: u64,
    pub destination: u64,
    pub research: u64,
    pub carrier: u64,
    pub migration_started: u32,
    pub arrived_day: u32,
    pub demonstrated_day: u32,
    pub traversed: u16,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SurveyAdoptionV17 {
    pub demonstration: SurveyDemonstrationV17,
    pub learner: u64,
    pub learned_day: u32,
    pub effective_day: u32,
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DiffusionSiteV17 {
    pub settlement: u64,
    pub last_offer_day: u32,
    pub attempts: u32,
    pub refusals: u64,
    pub closed: u32,
    pub pending: Option<SurveyDemonstrationV17>,
    pub adoption: Option<SurveyAdoptionV17>,
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DiffusionV17 {
    started_day: u32,
    enabled: bool,
    baseline_consumed: [u64; 2],
    pub(super) sites: BTreeMap<u64, DiffusionSiteV17>,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DiffusionSummaryV17 {
    pub enabled: bool,
    pub sites: u32,
    pub attempts: u64,
    pub refusals: u64,
    pub closed: u64,
    pub pending: u32,
    pub adopted: u32,
}
fn documented_participant(r: &ResearchV8, actor: u64) -> bool {
    r.status == ResearchStatusV8::Validated
        && (r.lead == Some(actor)
            || r.validator == Some(actor)
            || r.trial_workers.contains(&Some(actor)))
}
impl WorldV3 {
    pub fn enable_v17(&mut self) -> Result<(), V3Error> {
        self.ensure_boundary()?;
        if self.pending_days != 0 {
            return Err(V3Error::Busy);
        }
        if self.diffusion_v17.is_some() {
            return Ok(());
        }
        if self.spatial_version() != 16 {
            return Err(V3Error::Invalid);
        }
        self.diffusion_v17 = Some(DiffusionV17 {
            started_day: self.day,
            enabled: false,
            baseline_consumed: [
                self.consumed[Resource::Stone.index()],
                self.consumed[Resource::Fiber.index()],
            ],
            sites: BTreeMap::new(),
        });
        Ok(())
    }
    pub fn canonical_v17(seed: u64) -> Self {
        let mut w = Self::canonical_v16(seed);
        w.enable_v17().expect("arrival");
        w
    }
    pub fn synthetic_region_v17(seed: u64, count: usize) -> Result<Self, V3Error> {
        let mut w = Self::synthetic_region_v16(seed, count)?;
        w.enable_v17()?;
        Ok(w)
    }
    pub fn synthetic_region_with_record_limit_v17(
        seed: u64,
        count: usize,
        limit: u32,
    ) -> Result<Self, V3Error> {
        let mut w = Self::synthetic_region_with_record_limit_v16(seed, count, limit)?;
        w.enable_v17()?;
        Ok(w)
    }
    pub fn set_survey_diffusion_v17(&mut self, enabled: bool) -> Result<(), V3Error> {
        self.ensure_boundary()?;
        if self.pending_days != 0 {
            return Err(V3Error::Busy);
        }
        self.diffusion_v17.as_mut().ok_or(V3Error::Invalid)?.enabled = enabled;
        Ok(())
    }
    pub fn diffusion_site_v17(&self, id: u64) -> Option<&DiffusionSiteV17> {
        self.diffusion_v17.as_ref()?.sites.get(&id)
    }
    pub fn diffusion_summary_v17(&self) -> Option<DiffusionSummaryV17> {
        let d = self.diffusion_v17.as_ref()?;
        let mut s = DiffusionSummaryV17 {
            enabled: d.enabled,
            sites: d.sites.len() as u32,
            attempts: 0,
            refusals: 0,
            closed: 0,
            pending: 0,
            adopted: 0,
        };
        for r in d.sites.values() {
            s.attempts += u64::from(r.attempts);
            s.refusals += r.refusals;
            s.closed += u64::from(r.closed);
            s.pending += u32::from(r.pending.is_some());
            s.adopted += u32::from(r.adoption.is_some());
        }
        Some(s)
    }
    pub fn adopted_survey_v17(&self, id: u64) -> Option<&SurveyAdoptionV17> {
        self.diffusion_site_v17(id)?.adoption.as_ref()
    }
    /// Existing original validated local research remains authoritative. Adopted
    /// method affects only future survey station duration, beginning next day.
    pub fn effective_survey_days_v17(&self, id: u64, day: u32) -> u32 {
        if self
            .survey_technology_v8(id)
            .is_some_and(|t| t.learned_day <= day)
            || self
                .adopted_survey_v17(id)
                .is_some_and(|a| a.effective_day <= day)
        {
            1
        } else {
            2
        }
    }
    pub(super) fn survey_already_known_v17(&self, id: u64) -> bool {
        self.survey_technology_v8(id).is_some() || self.adopted_survey_v17(id).is_some()
    }
    fn demo_source_v17(&self, actor: u64, id: u64, day: u32) -> Option<SurveyDemonstrationV17> {
        let m = self.migration_v4(actor)?;
        let source = m.from?;
        let arrived = m.finished_day?;
        let t = self.survey_technology_v8(source)?;
        let r = self.research_v8(t.research)?;
        if m.status != MigrationStatus::Arrived
            || m.destination != id
            || source == id
            || arrived >= day
            || t.learned_day > m.start_day
            || !documented_participant(r, actor)
            || m.traversed == 0
        {
            return None;
        }
        Some(SurveyDemonstrationV17 {
            source,
            destination: id,
            research: t.research,
            carrier: actor,
            migration_started: m.start_day,
            arrived_day: arrived,
            demonstrated_day: day,
            traversed: m.traversed,
        })
    }
    fn still_onsite_demo_v17(&self, d: SurveyDemonstrationV17, day: u32) -> bool {
        self.research_member_v8(d.carrier, d.destination)
            && !self.cargo_active_v10(d.carrier)
            && !self.migrating_v4(d.carrier)
            && self
                .demo_source_v17(d.carrier, d.destination, day)
                .is_some_and(|m| {
                    m.source == d.source
                        && m.research == d.research
                        && m.migration_started == d.migration_started
                        && m.arrived_day == d.arrived_day
                        && m.traversed == d.traversed
                })
    }
    fn willing_diffusion_v17(&self, actor: u64, id: u64, day: u32, teach: bool) -> bool {
        let e = &self.entities[&actor];
        let p = e.mind.personality();
        let threshold =
            (u16::from(p.curiosity) + u16::from(p.cooperation) + u16::from(p.patience)) / 3;
        p.curiosity >= 30
            && (!teach || p.cooperation >= 35)
            && mix(self.seed
                ^ actor.rotate_left(17)
                ^ id.rotate_left(31)
                ^ u64::from(day)
                ^ (if teach {
                    0x51ad_e319_8c4f_7280
                } else {
                    0x27c4_b912_52fa_680d
                }))
                % 100
                < u64::from(threshold)
    }
    fn diffusion_work_cost_v17(&mut self, actor: u64) {
        self.release_worker_v4(actor);
        self.release_processing_worker_v6(actor);
        let e = self.entities.get_mut(&actor).expect("actual worker");
        e.fatigue = e.fatigue.saturating_add(6).min(100);
        e.mind.practice_v4();
    }
    pub(super) fn diffusion_work_v17(&mut self, actor: u64, day: u32) -> Result<bool, V3Error> {
        if !self.diffusion_v17.as_ref().is_some_and(|b| b.enabled) {
            return Ok(false);
        }
        let Some(&id) = self.memberships.get(&actor) else {
            return Ok(false);
        };
        if self.survey_already_known_v17(id)
            || self.survey_research_pending_v17(id)
            || !self.research_member_v8(actor, id)
            || self.cargo_active_v10(actor)
            || self.migrating_v4(actor)
        {
            return Ok(false);
        }
        let pending = self.diffusion_site_v17(id).and_then(|r| r.pending);
        if let Some(d) = pending {
            if actor == d.carrier
                || self
                    .research_v8(d.research)
                    .is_some_and(|r| documented_participant(r, actor))
                || day <= d.demonstrated_day
                || day > d.demonstrated_day.saturating_add(DEMO_WINDOW)
                || !self.still_onsite_demo_v17(d, day)
            {
                return Ok(false);
            }
            if !self.willing_diffusion_v17(actor, id, day, false) {
                let r = self
                    .diffusion_v17
                    .as_mut()
                    .unwrap()
                    .sites
                    .get_mut(&id)
                    .unwrap();
                r.refusals = r.refusals.checked_add(1).ok_or(V3Error::Overflow)?;
                return Ok(false);
            }
            // Exact free communal stock; no pending material reservation. Preflight
            // both consumption counters before transferring either unit.
            let mut consumed = self.consumed;
            for resource in [Resource::Stone, Resource::Fiber] {
                let i = resource.index();
                consumed[i] = consumed[i].checked_add(1).ok_or(V3Error::Overflow)?;
            }
            let effective_day = day.checked_add(1).ok_or(V3Error::Overflow)?;
            match self.reserve_raw_v6(id, DEMO_RAW) {
                Ok(()) => (),
                Err(V3Error::Insufficient) => return Ok(false),
                Err(e) => return Err(e),
            }
            self.consumed = consumed;
            let r = self
                .diffusion_v17
                .as_mut()
                .unwrap()
                .sites
                .get_mut(&id)
                .unwrap();
            r.pending = None;
            r.adoption = Some(SurveyAdoptionV17 {
                demonstration: d,
                learner: actor,
                learned_day: day,
                effective_day,
            });
            self.diffusion_work_cost_v17(actor);
            self.social_event_v4(d.carrier, actor, day, SocialOutcome::Lesson);
            self.social_event_v4(actor, d.carrier, day, SocialOutcome::Lesson);
            return Ok(true);
        }
        let Some(demo) = self.demo_source_v17(actor, id, day) else {
            return Ok(false);
        };
        if self
            .diffusion_site_v17(id)
            .is_some_and(|r| r.last_offer_day >= day)
        {
            return Ok(false);
        }
        let willing = self.willing_diffusion_v17(actor, id, day, true);
        let r = self
            .diffusion_v17
            .as_mut()
            .unwrap()
            .sites
            .entry(id)
            .or_insert(DiffusionSiteV17 {
                settlement: id,
                last_offer_day: day,
                attempts: 0,
                refusals: 0,
                closed: 0,
                pending: None,
                adoption: None,
            });
        r.last_offer_day = day;
        if !willing {
            r.refusals = r.refusals.checked_add(1).ok_or(V3Error::Overflow)?;
            return Ok(false);
        }
        r.attempts = r.attempts.checked_add(1).ok_or(V3Error::Overflow)?;
        r.pending = Some(demo);
        self.diffusion_work_cost_v17(actor);
        Ok(true)
    }
    pub(super) fn diffusion_settlement_tick_v17(&mut self, id: u64, day: u32) {
        let Some(d) = self.diffusion_site_v17(id).and_then(|r| r.pending) else {
            return;
        };
        let enabled = self.diffusion_v17.as_ref().unwrap().enabled;
        if !enabled
            || day > d.demonstrated_day.saturating_add(DEMO_WINDOW)
            || self.survey_already_known_v17(id)
            || self.survey_research_pending_v17(id)
            || !self.still_onsite_demo_v17(d, day.saturating_add(1))
        {
            let r = self
                .diffusion_v17
                .as_mut()
                .unwrap()
                .sites
                .get_mut(&id)
                .unwrap();
            r.pending = None;
            r.closed += 1;
        }
    }
    fn valid_demo_v17(
        &self,
        d: SurveyDemonstrationV17,
        site: u64,
        latest: u32,
        started: u32,
    ) -> bool {
        d.destination == site
            && d.source != site
            && self.settlements.contains_key(&d.source)
            && self.settlements.contains_key(&site)
            && (1..=65).contains(&d.traversed)
            && u32::from(d.traversed) <= d.arrived_day.saturating_sub(d.migration_started)
            && d.migration_started < d.arrived_day
            && d.arrived_day < d.demonstrated_day
            && d.demonstrated_day > started
            && d.demonstrated_day <= latest
            && self
                .survey_technology_v8(d.source)
                .is_some_and(|t| t.research == d.research && t.learned_day <= d.migration_started)
            && self
                .research_v8(d.research)
                .is_some_and(|r| documented_participant(r, d.carrier))
            && self.entities.get(&d.carrier).is_some_and(|a| {
                a.species == SpeciesId::Human && a.last_update >= d.demonstrated_day
            })
            && self.migration_v4(d.carrier).is_some_and(|m| {
                m.start_day > d.migration_started
                    || (m.status == MigrationStatus::Arrived
                        && m.from == Some(d.source)
                        && m.destination == site
                        && m.start_day == d.migration_started
                        && m.finished_day == Some(d.arrived_day)
                        && m.traversed == d.traversed)
            })
    }
    pub(super) fn validate_diffusion_v17(&self, latest: u32) -> bool {
        let Some(b) = self.diffusion_v17.as_ref() else {
            return true;
        };
        if self.shelter_v16.is_none()
            || b.started_day > self.day
            || b.sites.len() > self.settlements.len()
        {
            return false;
        }
        let mut adoptions = 0u64;
        for (&id, r) in &b.sites {
            if r.settlement != id
                || !self.settlements.contains_key(&id)
                || r.last_offer_day <= b.started_day
                || r.last_offer_day > latest
                || r.attempts > r.last_offer_day - b.started_day
                || u64::from(r.attempts)
                    != u64::from(r.closed)
                        + u64::from(r.pending.is_some())
                        + u64::from(r.adoption.is_some())
                || r.refusals > u64::from(latest - b.started_day) * (self.entities.len() as u64 + 1)
                || (r.attempts == 0 && r.refusals == 0)
                || (r.pending.is_some() && r.adoption.is_some())
            {
                return false;
            }
            if let Some(d) = r.pending {
                if !self.valid_demo_v17(d, id, latest, b.started_day)
                    || d.demonstrated_day != r.last_offer_day
                    || latest
                        > d.demonstrated_day
                            .saturating_add(DEMO_WINDOW)
                            .saturating_add(1)
                {
                    return false;
                }
                // A partial day may serialize a departed/dead carrier before
                // settlement reconciliation; its immutable source evidence remains.
            }
            if let Some(a) = r.adoption {
                adoptions += 1;
                if !self.valid_demo_v17(a.demonstration, id, latest, b.started_day)
                    || a.demonstration.demonstrated_day != r.last_offer_day
                    || a.learner == a.demonstration.carrier
                    || self
                        .research_v8(a.demonstration.research)
                        .is_some_and(|r| documented_participant(r, a.learner))
                    || a.learned_day <= a.demonstration.demonstrated_day
                    || a.learned_day > a.demonstration.demonstrated_day.saturating_add(DEMO_WINDOW)
                    || a.learned_day > latest
                    || a.learned_day.checked_add(1) != Some(a.effective_day)
                    || self.survey_technology_v8(id).is_some()
                    || !self.entities.get(&a.learner).is_some_and(|e| {
                        e.species == SpeciesId::Human && e.last_update >= a.learned_day
                    })
                {
                    return false;
                }
            }
        }
        [Resource::Stone, Resource::Fiber]
            .into_iter()
            .enumerate()
            .all(|(i, r)| {
                b.baseline_consumed[i]
                    .checked_add(adoptions)
                    .is_some_and(|n| n <= self.consumed[r.index()])
            })
    }
}
