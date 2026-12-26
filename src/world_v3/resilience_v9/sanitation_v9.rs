//! Primitive fictional communal cleanup service. Actual reserved potable
//! game stock and a willing local worker are required. Environmental sickness
//! risk is modestly reduced for onsite members for two subsequent game days;
//! no contact immunity or real-world sanitation/medical claims.
use super::*;
const HISTORY_LIMIT: usize = 10_000;
const WORK_DEADLINE: u32 = 7;
const SERVICE_DAYS: u32 = 2;
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SanitationStatusV9 {
    Open,
    Completed,
    Cancelled,
    Expired,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SanitationJobV9 {
    pub id: u64,
    pub settlement: u64,
    pub proposer: u64,
    pub posted_day: u32,
    pub status: SanitationStatusV9,
    pub worker: Option<u64>,
    pub ended_day: Option<u32>,
    pub refusals: u32,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SanitationBookV9 {
    next: u64,
    jobs: BTreeMap<u64, SanitationJobV9>,
    open: BTreeMap<u64, u64>,
    last_service: BTreeMap<u64, u64>,
    spent: u64,
}
impl Default for SanitationBookV9 {
    fn default() -> Self {
        Self {
            next: 1,
            jobs: BTreeMap::new(),
            open: BTreeMap::new(),
            last_service: BTreeMap::new(),
            spent: 0,
        }
    }
}
impl WorldV3 {
    pub fn sanitation_job_v9(&self, id: u64) -> Option<&SanitationJobV9> {
        self.resilience_v9
            .as_ref()?
            .sanitation
            .as_ref()?
            .jobs
            .get(&id)
    }
    pub fn sanitation_jobs_v9(&self) -> impl Iterator<Item = &SanitationJobV9> {
        self.resilience_v9
            .iter()
            .filter_map(|s| s.sanitation.as_ref())
            .flat_map(|b| b.jobs.values())
    }
    pub fn sanitation_spent_v9(&self) -> u64 {
        self.resilience_v9
            .as_ref()
            .and_then(|s| s.sanitation.as_ref())
            .map_or(0, |b| b.spent)
    }
    pub fn sanitation_reserved_mass_v9(&self, settlement: u64) -> u32 {
        u32::from(
            self.resilience_v9
                .as_ref()
                .and_then(|s| s.sanitation.as_ref())
                .is_some_and(|b| b.open.contains_key(&settlement)),
        )
    }
    pub(in crate::world_v3) fn sanitation_reserved_total_v9(&self) -> u64 {
        self.resilience_v9
            .as_ref()
            .and_then(|s| s.sanitation.as_ref())
            .map_or(0, |b| b.open.len() as u64)
    }
    pub fn sanitation_service_v9(&self, settlement: u64, day: u32) -> bool {
        self.resilience_v9
            .as_ref()
            .and_then(|s| s.sanitation.as_ref())
            .and_then(|b| {
                b.last_service
                    .get(&settlement)
                    .and_then(|id| b.jobs.get(id))
            })
            .and_then(|j| j.ended_day)
            .is_some_and(|d| day > d && day <= d.saturating_add(SERVICE_DAYS))
    }
    pub(in crate::world_v3) fn sanitation_active_v9(&self, actor: u64, day: u32) -> bool {
        self.memberships.get(&actor).is_some_and(|s| {
            self.entities.get(&actor).is_some_and(|e| {
                e.life == Life::Alive && e.position == self.settlements[s].position()
            }) && self.sanitation_service_v9(*s, day)
        })
    }
    fn cleanup_member_v9(&self, actor: u64, settlement: u64) -> bool {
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
    pub(in crate::world_v3) fn has_cleanup_v9(&self, actor: u64) -> bool {
        self.memberships.get(&actor).is_some_and(|id| {
            self.sanitation_reserved_mass_v9(*id) > 0 && self.cleanup_member_v9(actor, *id)
        })
    }
    pub fn offer_sanitation_v9(&mut self, actor: u64, settlement: u64) -> Result<u64, V3Error> {
        self.ensure_boundary()?;
        let s = self.resilience_v9.as_ref().ok_or(V3Error::Invalid)?;
        if !self.cleanup_member_v9(actor, settlement) {
            return Err(V3Error::Invalid);
        }
        if s.sanitation
            .as_ref()
            .is_some_and(|b| b.jobs.len() >= HISTORY_LIMIT)
        {
            return Err(V3Error::Capacity);
        }
        if self.sanitation_reserved_mass_v9(settlement) > 0
            || self.sanitation_service_v9(settlement, self.day)
            || self.sanitation_service_v9(settlement, self.day.saturating_add(1))
        {
            return Err(V3Error::Busy);
        }
        self.reserve_cleanup_water_v9(settlement)?;
        let b = self
            .resilience_v9
            .as_mut()
            .unwrap()
            .sanitation
            .get_or_insert_with(Default::default);
        let id = b.next;
        b.next += 1;
        b.jobs.insert(
            id,
            SanitationJobV9 {
                id,
                settlement,
                proposer: actor,
                posted_day: self.day,
                status: SanitationStatusV9::Open,
                worker: None,
                ended_day: None,
                refusals: 0,
            },
        );
        b.open.insert(settlement, id);
        Ok(id)
    }
    fn finish_cleanup_v9(
        &mut self,
        id: u64,
        day: u32,
        status: SanitationStatusV9,
        worker: Option<u64>,
    ) -> Result<(), V3Error> {
        let r = self.sanitation_job_v9(id).ok_or(V3Error::BadSave)?.clone();
        if r.status != SanitationStatusV9::Open {
            return Err(V3Error::BadSave);
        }
        if status == SanitationStatusV9::Completed {
            self.consume_cleanup_water_v9()?;
        } else {
            self.return_cleanup_water_v9(r.settlement)?;
        }
        let b = self
            .resilience_v9
            .as_mut()
            .unwrap()
            .sanitation
            .as_mut()
            .unwrap();
        b.open.remove(&r.settlement);
        let j = b.jobs.get_mut(&id).unwrap();
        j.status = status;
        j.worker = worker;
        j.ended_day = Some(day);
        if status == SanitationStatusV9::Completed {
            b.spent += 1;
            b.last_service.insert(r.settlement, id);
        }
        Ok(())
    }
    pub fn cancel_sanitation_v9(&mut self, actor: u64, id: u64) -> Result<(), V3Error> {
        self.ensure_boundary()?;
        let r = self.sanitation_job_v9(id).ok_or(V3Error::Invalid)?;
        if r.status != SanitationStatusV9::Open || !self.cleanup_member_v9(actor, r.settlement) {
            return Err(V3Error::Invalid);
        }
        self.finish_cleanup_v9(id, self.day, SanitationStatusV9::Cancelled, None)
    }
    pub(in crate::world_v3) fn sanitation_settlement_tick_v9(
        &mut self,
        settlement: u64,
        day: u32,
    ) -> Result<(), V3Error> {
        let Some(id) = self
            .resilience_v9
            .as_ref()
            .and_then(|s| s.sanitation.as_ref())
            .and_then(|b| b.open.get(&settlement))
            .copied()
        else {
            return Ok(());
        };
        if day
            > self
                .sanitation_job_v9(id)
                .unwrap()
                .posted_day
                .saturating_add(WORK_DEADLINE)
        {
            self.finish_cleanup_v9(id, day, SanitationStatusV9::Expired, None)?;
        }
        Ok(())
    }
    pub(in crate::world_v3) fn sanitation_work_v9(
        &mut self,
        actor: u64,
        day: u32,
    ) -> Result<bool, V3Error> {
        let Some(&settlement) = self.memberships.get(&actor) else {
            return Ok(false);
        };
        let Some(id) = self
            .resilience_v9
            .as_ref()
            .and_then(|s| s.sanitation.as_ref())
            .and_then(|b| b.open.get(&settlement))
            .copied()
        else {
            return Ok(false);
        };
        let posted = self.sanitation_job_v9(id).unwrap().posted_day;
        if day <= posted
            || day > posted.saturating_add(WORK_DEADLINE)
            || !self.cleanup_member_v9(actor, settlement)
        {
            return Ok(false);
        }
        let p = self.entities[&actor].mind.personality();
        let willingness =
            (u16::from(p.cooperation) + u16::from(p.patience) + u16::from(p.empathy)) / 3;
        if mix(self.seed
            ^ actor.rotate_left(21)
            ^ id.rotate_left(13)
            ^ u64::from(day)
            ^ 0x914f_17a3_dce6_4b21)
            % 100
            >= u64::from(willingness)
        {
            self.resilience_v9
                .as_mut()
                .unwrap()
                .sanitation
                .as_mut()
                .unwrap()
                .jobs
                .get_mut(&id)
                .unwrap()
                .refusals += 1;
            return Ok(false);
        }
        self.finish_cleanup_v9(id, day, SanitationStatusV9::Completed, Some(actor))?;
        self.release_worker_v4(actor);
        self.release_processing_worker_v6(actor);
        let a = self.entities.get_mut(&actor).unwrap();
        a.fatigue = a.fatigue.saturating_add(5).min(100);
        a.mind.practice_v4();
        Ok(true)
    }
}
impl SanitationBookV9 {
    pub(super) fn valid(&self, w: &WorldV3, start: u32, latest: u32) -> bool {
        if self.jobs.len() > HISTORY_LIMIT || self.next != self.jobs.len() as u64 + 1 {
            return false;
        }
        let mut open = BTreeMap::new();
        let mut services = BTreeMap::<u64, (u32, u64)>::new();
        let mut last = BTreeMap::<u64, (u32, bool)>::new();
        let mut spent = 0u64;
        for (&id, j) in &self.jobs {
            let human = |a: u64| {
                w.entities
                    .get(&a)
                    .is_some_and(|e| e.species == SpeciesId::Human)
            };
            if id != j.id
                || id == 0
                || id >= self.next
                || !w.settlements.contains_key(&j.settlement)
                || !human(j.proposer)
                || j.posted_day < start
                || j.posted_day > latest
            {
                return false;
            }
            if last.get(&j.settlement).is_some_and(|(day, completed)| {
                j.posted_day < day.saturating_add(if *completed { SERVICE_DAYS + 1 } else { 0 })
            }) {
                return false;
            }
            if open.contains_key(&j.settlement) {
                return false;
            }
            if j.status == SanitationStatusV9::Open {
                if j.worker.is_some()
                    || j.ended_day.is_some()
                    || latest > j.posted_day.saturating_add(WORK_DEADLINE + 1)
                    || open.insert(j.settlement, id).is_some()
                {
                    return false;
                }
            } else {
                let Some(ended) = j.ended_day else {
                    return false;
                };
                if ended < j.posted_day || ended > latest {
                    return false;
                }
                last.insert(
                    j.settlement,
                    (ended, j.status == SanitationStatusV9::Completed),
                );
                match j.status {
                    SanitationStatusV9::Completed => {
                        if j.worker.is_none_or(|a| !human(a))
                            || ended <= j.posted_day
                            || ended > j.posted_day.saturating_add(WORK_DEADLINE)
                        {
                            return false;
                        }
                        spent += 1;
                        let entry = services.entry(j.settlement).or_insert((ended, id));
                        *entry = (*entry).max((ended, id));
                    }
                    SanitationStatusV9::Cancelled => {
                        if j.worker.is_some() {
                            return false;
                        }
                    }
                    SanitationStatusV9::Expired => {
                        if j.worker.is_some() || ended <= j.posted_day.saturating_add(WORK_DEADLINE)
                        {
                            return false;
                        }
                    }
                    SanitationStatusV9::Open => unreachable!(),
                }
            }
        }
        open == self.open
            && spent == self.spent
            && services
                .into_iter()
                .map(|(s, (_, id))| (s, id))
                .collect::<BTreeMap<_, _>>()
                == self.last_service
    }
}
