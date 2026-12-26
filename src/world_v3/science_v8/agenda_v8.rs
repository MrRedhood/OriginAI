//! Optional science agenda: a strategic priority, never a direct NPC command.
//! Interested actual adults independently prepare supplies, travel and observe;
//! two returned records can motivate voluntary material supply and research.
use super::*;
use super::{expedition_v8::supply_for, research_v8::comparable};
const AGENDA_ACTIVE_LIMIT: usize = 2;
const AGENDA_ATTEMPT_LIMIT: usize = 32;
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScienceAgendaV8 {
    pub settlement: u64,
    pub proposer: u64,
    pub target: Position,
    pub resource: Resource,
    pub configured_day: u32,
    active: BTreeSet<u64>,
    attempts: BTreeMap<u64, u32>,
}
impl WorldV3 {
    pub fn science_agenda_v8(&self, id: u64) -> Option<&ScienceAgendaV8> {
        self.science_v8.as_ref()?.agendas.get(&id)
    }
    pub fn configure_science_agenda_v8(
        &mut self,
        actor: u64,
        settlement: u64,
        target: Position,
        resource: Resource,
    ) -> Result<(), V3Error> {
        self.ensure_boundary()?;
        if self.science_v8.is_none()
            || !self.research_member_v8(actor, settlement)
            || !target.valid()
            || !(1..=32).contains(&self.settlements[&settlement].position().distance(target))
        {
            return Err(V3Error::Invalid);
        }
        if self.entities[&actor].mind.personality().curiosity < 40 {
            return Err(V3Error::Invalid);
        }
        self.route(self.settlements[&settlement].position(), target)?;
        self.science_v8.as_mut().unwrap().agendas.insert(
            settlement,
            ScienceAgendaV8 {
                settlement,
                proposer: actor,
                target,
                resource,
                configured_day: self.day,
                active: BTreeSet::new(),
                attempts: BTreeMap::new(),
            },
        );
        Ok(())
    }
    pub fn clear_science_agenda_v8(&mut self, actor: u64, settlement: u64) -> Result<(), V3Error> {
        self.ensure_boundary()?;
        if !self.research_member_v8(actor, settlement) {
            return Err(V3Error::Invalid);
        }
        let s = self.science_v8.as_mut().ok_or(V3Error::Invalid)?;
        if s.agendas.remove(&settlement).is_none() {
            return Err(V3Error::Invalid);
        }
        Ok(())
    }
    pub(in crate::world_v3) fn has_science_agenda_v8(&self, actor: u64) -> bool {
        self.memberships.get(&actor).is_some_and(|s| {
            self.science_agenda_v8(*s).is_some()
                && self.survey_technology_v8(*s).is_none()
                && self.research_member_v8(actor, *s)
                && self.entities[&actor].mind.personality().curiosity >= 55
        })
    }
    fn agenda_evidence_pair_v8(
        &self,
        settlement: u64,
        agenda: &ScienceAgendaV8,
    ) -> Option<[u64; 2]> {
        let s = self.science_v8.as_ref()?;
        let recent: Vec<_> = s
            .archives
            .get(&settlement)?
            .iter()
            .rev()
            .take(8)
            .filter_map(|id| s.expeditions[id].observation.as_ref())
            .filter(|o| {
                o.position.chunk() == agenda.target.chunk() && o.resource == agenda.resource
            })
            .collect();
        for (i, a) in recent.iter().enumerate() {
            for b in recent.iter().skip(i + 1) {
                let mut pair = [a.expedition, b.expedition];
                pair.sort_unstable();
                if comparable(a, b)
                    && !s
                        .failed_evidence
                        .get(&settlement)
                        .is_some_and(|failed| failed.contains(&pair))
                {
                    return Some(pair);
                }
            }
        }
        None
    }
    pub(in crate::world_v3) fn science_agenda_step_v8(
        &mut self,
        actor: u64,
        day: u32,
    ) -> Result<bool, V3Error> {
        let Some(&settlement) = self.memberships.get(&actor) else {
            return Ok(false);
        };
        let Some(agenda) = self.science_agenda_v8(settlement).cloned() else {
            return Ok(false);
        };
        let s = self.science_v8.as_ref().unwrap();
        if s.technology.contains_key(&settlement)
            || s.active_research.contains_key(&settlement)
            || !self.has_science_agenda_v8(actor)
            || self.migrating_v4(actor)
        {
            return Ok(false);
        }
        let p = self.entities[&actor].mind.personality();
        let willing = (u16::from(p.curiosity) + u16::from(p.patience) + u16::from(p.ambition)) / 3;
        if mix(self.seed
            ^ actor.rotate_left(9)
            ^ settlement.rotate_left(28)
            ^ u64::from(day)
            ^ 0xd0b1_6d41_ca73_e22f)
            % 100
            >= u64::from(willing)
        {
            return Ok(false);
        }
        if let Some(pair) = self.agenda_evidence_pair_v8(settlement, &agenda) {
            let mut posted = false;
            for resource in [Resource::Stone, Resource::Fiber] {
                let lack = 2u32.saturating_sub(self.settlements[&settlement].stock(resource));
                if lack > 0 && self.automatic_supply_v4(settlement, resource, lack, day) {
                    posted = true;
                }
            }
            if posted {
                self.release_worker_v4(actor);
                self.release_processing_worker_v6(actor);
            }
            if self.settlements[&settlement].stock(Resource::Stone) >= 2
                && self.settlements[&settlement].stock(Resource::Fiber) >= 2
            {
                return match self
                    .propose_survey_research_at_v8(actor, settlement, pair[0], pair[1], day)
                {
                    Ok(_) => {
                        self.release_worker_v4(actor);
                        self.release_processing_worker_v6(actor);
                        Ok(true)
                    }
                    Err(
                        V3Error::Capacity
                        | V3Error::Busy
                        | V3Error::Invalid
                        | V3Error::Insufficient,
                    ) => Ok(posted),
                    Err(e) => Err(e),
                };
            }
            return Ok(posted);
        }
        // Keep at most two actual in-flight agenda expeditions. Old terminal
        // records stay in authoritative history/archive; no global scan.
        let active: BTreeSet<u64> = agenda
            .active
            .iter()
            .copied()
            .filter(|id| self.expedition_v8(*id).is_some_and(|e| e.status.active()))
            .collect();
        let used = self.survey_archive_v8(settlement).any(|o| {
            o.position.chunk() == agenda.target.chunk()
                && o.resource == agenda.resource
                && o.observer == actor
        });
        let e = &self.entities[&actor];
        if active.len() >= AGENDA_ACTIVE_LIMIT || used || e.destination.is_some() {
            return Ok(false);
        }
        let route = match self.route(e.position, agenda.target) {
            Ok(route) => route,
            Err(V3Error::NoRoute | V3Error::Capacity) => return Ok(false),
            Err(e) => return Err(e),
        };
        let required = supply_for(route.len() as u32);
        // This phase follows survival consumption. Carry one additional unit
        // for the next survival update before the expedition can depart.
        let prepared = required.saturating_add(1);
        if prepared.saturating_mul(2) > INVENTORY_CAPACITY {
            return Ok(false);
        }
        if e.inventory(Resource::Food) < required || e.inventory(Resource::Water) < required {
            let mut gathered = false;
            // One actual preparation-day effort: gather small extra owned
            // reserves after biological consumption, respecting capacity.
            for resource in [Resource::Food, Resource::Water] {
                let amount = prepared
                    .saturating_sub(self.entities[&actor].inventory(resource))
                    .min(2)
                    .min(self.inventory_space_v6(actor));
                if amount > 0 {
                    match self.gather_at_day(actor, resource, amount, day) {
                        Ok(()) => gathered = true,
                        Err(V3Error::Capacity | V3Error::Insufficient) => (),
                        Err(e) => return Err(e),
                    }
                }
            }
            if gathered {
                self.release_worker_v4(actor);
                self.release_processing_worker_v6(actor);
                let e = self.entities.get_mut(&actor).unwrap();
                e.fatigue = e.fatigue.saturating_add(4).min(100);
            }
            return Ok(gathered);
        }
        // Consent refusals are recorded but cannot be repeatedly rerolled daily.
        let mut attempts = agenda.attempts;
        attempts.retain(|_, d| day <= d.saturating_add(7));
        if attempts
            .get(&actor)
            .is_some_and(|d| day <= d.saturating_add(7))
            || attempts.len() >= AGENDA_ATTEMPT_LIMIT
        {
            return Ok(false);
        }
        attempts.insert(actor, day);
        {
            let a = self
                .science_v8
                .as_mut()
                .unwrap()
                .agendas
                .get_mut(&settlement)
                .unwrap();
            a.active = active;
            a.attempts = attempts;
        }
        let id = match self.offer_expedition_at_v8(actor, agenda.target, agenda.resource, day) {
            Ok(id) => id,
            Err(
                V3Error::Capacity
                | V3Error::Busy
                | V3Error::Invalid
                | V3Error::Insufficient
                | V3Error::NoRoute,
            ) => return Ok(false),
            Err(e) => return Err(e),
        };
        if self
            .expedition_v8(id)
            .is_some_and(|e| e.status == ExpeditionStatusV8::Outbound)
        {
            self.science_v8
                .as_mut()
                .unwrap()
                .agendas
                .get_mut(&settlement)
                .unwrap()
                .active
                .insert(id);
            Ok(true)
        } else {
            Ok(false)
        }
    }
}
impl ScienceV8 {
    pub(super) fn valid_agendas(&self, w: &WorldV3, latest: u32) -> bool {
        if self.agendas.len() > w.settlements.len() {
            return false;
        }
        for (&id, a) in &self.agendas {
            let Some(s) = w.settlements.get(&id) else {
                return false;
            };
            if a.settlement != id
                || a.configured_day > latest
                || !a.target.valid()
                || !(1..=32).contains(&s.position().distance(a.target))
                || w.entities
                    .get(&a.proposer)
                    .is_none_or(|e| e.species != SpeciesId::Human)
                || a.active.len() > AGENDA_ACTIVE_LIMIT
                || a.attempts.len() > AGENDA_ATTEMPT_LIMIT
                || a.attempts.iter().any(|(actor, d)| {
                    *d < a.configured_day
                        || *d > latest
                        || w.entities
                            .get(actor)
                            .is_none_or(|e| e.species != SpeciesId::Human)
                })
                || a.active.iter().any(|e| {
                    self.expeditions.get(e).is_none_or(|e| {
                        e.settlement != id
                            || e.target != a.target
                            || e.resource != a.resource
                            || e.posted_day < a.configured_day
                            || e.consent != Some(TravelReply::Accepted)
                    })
                })
            {
                return false;
            }
        }
        true
    }
}
