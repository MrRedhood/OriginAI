//! A real narrow research loop: two independent physically returned field
//! observations, local material reservations, two comparative trials, then
//! independent validation. A failed comparison spends experimental materials.
//! Successful practical calibration reduces future survey station work 2→1 day.
use super::*;
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ResearchStatusV8 {
    Open,
    Validated,
    Failed,
    Cancelled,
    Expired,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResearchV8 {
    pub id: u64,
    pub settlement: u64,
    pub proposer: u64,
    pub observations: [u64; 2],
    pub posted_day: u32,
    pub ended_day: Option<u32>,
    pub status: ResearchStatusV8,
    pub progress: u32,
    pub last_work_day: Option<u32>,
    pub reserved: [u32; 6],
    pub lead: Option<u64>,
    pub trial_workers: [Option<u64>; 2],
    pub trial_samples: [Option<u64>; 2],
    pub validator: Option<u64>,
    pub refusals: u32,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SurveyTechnologyV8 {
    pub research: u64,
    pub learned_day: u32,
    pub survey_days: u32,
}
fn initial_materials() -> [u32; 6] {
    [0, 0, 0, 2, 2, 0]
}
fn remaining(progress: u32) -> [u32; 6] {
    let n = 2 - progress.saturating_sub(1).min(2);
    [0, 0, 0, n, n, 0]
}
pub(super) fn comparable(a: &SurveyObservationV8, b: &SurveyObservationV8) -> bool {
    a.observer != b.observer
        && a.position.chunk() == b.position.chunk()
        && a.resource == b.resource
        && a.terrain == b.terrain
        && a.capacity == b.capacity
        && a.available > 0
        && b.available > 0
}
fn consistent(a: &SurveyObservationV8, b: &SurveyObservationV8) -> bool {
    comparable(a, b) && a.available.abs_diff(b.available) <= a.capacity / 5
}
impl WorldV3 {
    pub(in crate::world_v3) fn research_member_v8(&self, actor: u64, settlement: u64) -> bool {
        self.memberships.get(&actor) == Some(&settlement)
            && self.entities.get(&actor).is_some_and(|e| {
                e.life == Life::Alive
                    && e.species == SpeciesId::Human
                    && e.position == self.settlements[&settlement].position()
                    && e.health >= 60
                    && e.fatigue <= 70
                    && e.hunger == 0
                    && e.thirst == 0
            })
            && !self.minor_v5(actor)
            && !self.expedition_active_v8(actor)
    }
    pub(in crate::world_v3) fn has_research_v8(&self, actor: u64) -> bool {
        self.memberships.get(&actor).is_some_and(|s| {
            self.science_v8
                .as_ref()
                .is_some_and(|b| b.active_research.contains_key(s))
                && self.research_member_v8(actor, *s)
                && self.entities[&actor].mind.personality().curiosity >= 30
        })
    }
    pub fn propose_survey_research_v8(
        &mut self,
        actor: u64,
        settlement: u64,
        first: u64,
        second: u64,
    ) -> Result<u64, V3Error> {
        self.ensure_boundary()?;
        self.propose_survey_research_at_v8(actor, settlement, first, second, self.day)
    }
    pub(super) fn propose_survey_research_at_v8(
        &mut self,
        actor: u64,
        settlement: u64,
        first: u64,
        second: u64,
        day: u32,
    ) -> Result<u64, V3Error> {
        if !self.research_member_v8(actor, settlement) || first == second {
            return Err(V3Error::Invalid);
        }
        let s = self.science_v8.as_ref().ok_or(V3Error::Invalid)?;
        if s.research.len() >= RESEARCH_LIMIT {
            return Err(V3Error::Capacity);
        }
        if s.active_research.contains_key(&settlement) || self.survey_already_known_v17(settlement)
        {
            return Err(V3Error::Busy);
        }
        let archive = s.archives.get(&settlement).ok_or(V3Error::Invalid)?;
        if !archive.contains(&first) || !archive.contains(&second) {
            return Err(V3Error::Invalid);
        }
        let a = s.expeditions[&first].observation.as_ref().unwrap();
        let b = s.expeditions[&second].observation.as_ref().unwrap();
        if !comparable(a, b)
            || s.failed_evidence.get(&settlement).is_some_and(|pairs| {
                let mut pair = [first, second];
                pair.sort_unstable();
                pairs.contains(&pair)
            })
        {
            return Err(V3Error::Invalid);
        }
        let id = s.next_research;
        let materials = initial_materials();
        self.reserve_raw_v6(settlement, materials)?;
        let s = self.science_v8.as_mut().unwrap();
        s.next_research += 1;
        s.research.insert(
            id,
            ResearchV8 {
                id,
                settlement,
                proposer: actor,
                observations: [first, second],
                posted_day: day,
                ended_day: None,
                status: ResearchStatusV8::Open,
                progress: 0,
                last_work_day: None,
                reserved: materials,
                lead: None,
                trial_workers: [None; 2],
                trial_samples: [None; 2],
                validator: None,
                refusals: 0,
            },
        );
        s.active_research.insert(settlement, id);
        Ok(id)
    }
    pub fn cancel_survey_research_v8(&mut self, actor: u64, id: u64) -> Result<(), V3Error> {
        self.ensure_boundary()?;
        let r = self.research_v8(id).ok_or(V3Error::Invalid)?.clone();
        if r.status != ResearchStatusV8::Open || !self.research_member_v8(actor, r.settlement) {
            return Err(V3Error::Invalid);
        }
        self.return_raw_v6(r.settlement, r.reserved)?;
        let s = self.science_v8.as_mut().unwrap();
        s.active_research.remove(&r.settlement);
        let job = s.research.get_mut(&id).unwrap();
        job.status = ResearchStatusV8::Cancelled;
        job.ended_day = Some(self.day);
        job.reserved = [0; 6];
        Ok(())
    }
    pub(in crate::world_v3) fn research_settlement_tick_v8(
        &mut self,
        settlement: u64,
        day: u32,
    ) -> Result<(), V3Error> {
        let Some(id) = self
            .science_v8
            .as_ref()
            .and_then(|s| s.active_research.get(&settlement))
            .copied()
        else {
            return Ok(());
        };
        let r = self.research_v8(id).unwrap().clone();
        if day <= r.posted_day.saturating_add(30) {
            return Ok(());
        }
        self.return_raw_v6(settlement, r.reserved)?;
        let s = self.science_v8.as_mut().unwrap();
        s.active_research.remove(&settlement);
        let j = s.research.get_mut(&id).unwrap();
        j.status = ResearchStatusV8::Expired;
        j.ended_day = Some(day);
        j.reserved = [0; 6];
        Ok(())
    }
    pub(in crate::world_v3) fn research_work_v8(
        &mut self,
        actor: u64,
        day: u32,
    ) -> Result<bool, V3Error> {
        let Some(&settlement) = self.memberships.get(&actor) else {
            return Ok(false);
        };
        let Some(id) = self
            .science_v8
            .as_ref()
            .and_then(|s| s.active_research.get(&settlement))
            .copied()
        else {
            return Ok(false);
        };
        if !self.research_member_v8(actor, settlement) {
            return Ok(false);
        }
        let r = self.research_v8(id).unwrap().clone();
        if day <= r.posted_day
            || r.last_work_day == Some(day)
            || day > r.posted_day.saturating_add(30)
        {
            return Ok(false);
        }
        let p = self.entities[&actor].mind.personality();
        let skill = self.entities[&actor].mind.skill();
        if p.curiosity < 30
            || skill == 0
            || r.progress == 3 && (r.lead == Some(actor) || r.trial_workers.contains(&Some(actor)))
        {
            return Ok(false);
        }
        let threshold =
            (u16::from(p.curiosity) + u16::from(p.patience) + u16::from(p.ambition)) / 3;
        if mix(self.seed ^ actor.rotate_left(14) ^ id.rotate_left(33) ^ u64::from(day)) % 100
            >= u64::from(threshold)
        {
            self.science_v8
                .as_mut()
                .unwrap()
                .research
                .get_mut(&id)
                .unwrap()
                .refusals += 1;
            return Ok(false);
        }
        // Independent choice reserves this actor's labor for today's research;
        // previous work leases are released, so no simultaneous job completes.
        self.release_worker_v4(actor);
        self.release_processing_worker_v6(actor);
        match r.progress {
            0 => {
                let j = self
                    .science_v8
                    .as_mut()
                    .unwrap()
                    .research
                    .get_mut(&id)
                    .unwrap();
                j.lead = Some(actor);
                j.progress = 1;
            }
            1 | 2 => {
                let k = (r.progress - 1) as usize;
                let sample = self
                    .expedition_v8(r.observations[k])
                    .unwrap()
                    .observation
                    .as_ref()
                    .unwrap()
                    .available;
                let mut consumed = self.consumed;
                for resource in [Resource::Stone, Resource::Fiber] {
                    let i = resource.index();
                    consumed[i] = consumed[i].checked_add(1).ok_or(V3Error::Overflow)?;
                }
                let j = self
                    .science_v8
                    .as_mut()
                    .unwrap()
                    .research
                    .get_mut(&id)
                    .unwrap();
                j.reserved = remaining(r.progress + 1);
                j.trial_workers[k] = Some(actor);
                j.trial_samples[k] = Some(sample);
                j.progress += 1;
                self.consumed = consumed;
            }
            3 => {
                let a = self
                    .expedition_v8(r.observations[0])
                    .unwrap()
                    .observation
                    .as_ref()
                    .unwrap();
                let b = self
                    .expedition_v8(r.observations[1])
                    .unwrap()
                    .observation
                    .as_ref()
                    .unwrap();
                let passed = consistent(a, b);
                let s = self.science_v8.as_mut().unwrap();
                s.active_research.remove(&settlement);
                let j = s.research.get_mut(&id).unwrap();
                j.validator = Some(actor);
                j.progress = 4;
                j.ended_day = Some(day);
                j.status = if passed {
                    ResearchStatusV8::Validated
                } else {
                    ResearchStatusV8::Failed
                };
                if passed {
                    s.technology.insert(
                        settlement,
                        SurveyTechnologyV8 {
                            research: id,
                            learned_day: day,
                            survey_days: 1,
                        },
                    );
                } else {
                    let mut pair = r.observations;
                    pair.sort_unstable();
                    s.failed_evidence
                        .entry(settlement)
                        .or_default()
                        .insert(pair);
                }
            }
            _ => return Err(V3Error::BadSave),
        }
        self.science_v8
            .as_mut()
            .unwrap()
            .research
            .get_mut(&id)
            .unwrap()
            .last_work_day = Some(day);
        let e = self.entities.get_mut(&actor).unwrap();
        e.mind.practice_v4();
        e.fatigue = e.fatigue.saturating_add(6).min(100);
        Ok(true)
    }
}
impl ScienceV8 {
    pub(super) fn valid_research(&self, w: &WorldV3, latest: u32, raw: &mut [u64; 6]) -> bool {
        if self.research.len() > RESEARCH_LIMIT
            || self.next_research != self.research.len() as u64 + 1
            || self.technology.len() > w.settlements.len()
        {
            return false;
        }
        let mut active = BTreeMap::new();
        let mut tech = BTreeMap::new();
        let mut failed = BTreeMap::<u64, BTreeSet<[u64; 2]>>::new();
        let mut trial_consumed = 0u64;
        for (&id, r) in &self.research {
            let human = |a: u64| {
                w.entities
                    .get(&a)
                    .is_some_and(|e| e.species == SpeciesId::Human)
            };
            if r.id != id
                || id == 0
                || id >= self.next_research
                || !w.settlements.contains_key(&r.settlement)
                || !human(r.proposer)
                || r.posted_day > latest
                || r.progress > 4
                || (r.progress > 0) != r.last_work_day.is_some()
                || r.last_work_day
                    .is_some_and(|d| d < r.posted_day.saturating_add(r.progress) || d > latest)
                || r.observations[0] == r.observations[1]
            {
                return false;
            }
            let observations = r.observations.map(|id| {
                self.expeditions
                    .get(&id)
                    .filter(|e| {
                        e.status == ExpeditionStatusV8::Completed
                            && e.settlement == r.settlement
                            && e.ended_day.is_some_and(|d| d <= r.posted_day)
                    })
                    .and_then(|e| e.observation.as_ref())
            });
            let [Some(a), Some(b)] = observations else {
                return false;
            };
            if !comparable(a, b)
                || r.lead.is_some_and(|x| !human(x))
                || (r.progress >= 1) != r.lead.is_some()
                || r.validator.is_some_and(|x| {
                    !human(x) || Some(x) == r.lead || r.trial_workers.contains(&Some(x))
                })
                || (r.progress == 4) != r.validator.is_some()
            {
                return false;
            }
            for (i, o) in [a, b].into_iter().enumerate() {
                let trial = r.progress >= i as u32 + 2;
                if r.trial_workers[i].is_some() != trial
                    || r.trial_samples[i].is_some() != trial
                    || r.trial_workers[i].is_some_and(|x| !human(x))
                    || r.trial_samples[i].is_some_and(|v| v != o.available)
                {
                    return false;
                }
                if trial {
                    trial_consumed += 1;
                }
            }
            if r.status == ResearchStatusV8::Open {
                if r.progress == 4
                    || latest > r.posted_day.saturating_add(31)
                    || r.ended_day.is_some()
                    || r.reserved != remaining(r.progress)
                    || active.insert(r.settlement, id).is_some()
                {
                    return false;
                }
                for (i, v) in r.reserved.iter().enumerate() {
                    raw[i] += u64::from(*v);
                }
            } else {
                if r.ended_day.is_none_or(|d| {
                    d < r.posted_day || d > latest || r.last_work_day.is_some_and(|last| last > d)
                }) || r.reserved != [0; 6]
                {
                    return false;
                }
                match r.status {
                    ResearchStatusV8::Validated => {
                        if r.ended_day != r.last_work_day
                            || r.progress != 4
                            || !consistent(a, b)
                            || tech
                                .insert(
                                    r.settlement,
                                    SurveyTechnologyV8 {
                                        research: id,
                                        learned_day: r.ended_day.unwrap(),
                                        survey_days: 1,
                                    },
                                )
                                .is_some()
                        {
                            return false;
                        }
                    }
                    ResearchStatusV8::Failed => {
                        if r.ended_day != r.last_work_day || r.progress != 4 || consistent(a, b) {
                            return false;
                        }
                        let mut pair = r.observations;
                        pair.sort_unstable();
                        if !failed.entry(r.settlement).or_default().insert(pair) {
                            return false;
                        }
                    }
                    ResearchStatusV8::Cancelled => {
                        if r.progress == 4 {
                            return false;
                        }
                    }
                    ResearchStatusV8::Expired => {
                        if r.progress == 4
                            || r.ended_day
                                .is_none_or(|d| d <= r.posted_day.saturating_add(30))
                        {
                            return false;
                        }
                    }
                    ResearchStatusV8::Open => unreachable!(),
                }
            }
        }
        let Some((processed, spoiled, _, _)) = w.processing_totals_v6() else {
            return false;
        };
        let Some((structural, salvage, _)) = w.structural_totals_v6() else {
            return false;
        };
        [Resource::Stone, Resource::Fiber].iter().all(|r| {
            let i = r.index();
            structural[i]
                .checked_sub(salvage[i])
                .and_then(|s| s.checked_add(processed[i]))
                .and_then(|s| s.checked_add(spoiled[i]))
                .and_then(|s| s.checked_add(trial_consumed))
                .is_some_and(|v| v <= w.consumed[i])
        }) && active == self.active_research
            && tech == self.technology
            && failed == self.failed_evidence
    }
}
