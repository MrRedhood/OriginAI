//! Actual bounded local exploration. Supplies remain actor-owned and daily
//! biological consumption is recorded; survey neither creates nor extracts stock.
use super::*;
const EXPEDITION_DAYS: u32 = 30;
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ExpeditionStatusV8 {
    Refused,
    Outbound,
    Surveying,
    Returning,
    Completed,
    Abandoned,
    ParticipantEnded,
}
impl ExpeditionStatusV8 {
    pub(super) fn active(self) -> bool {
        matches!(self, Self::Outbound | Self::Surveying | Self::Returning)
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SurveyObservationV8 {
    pub expedition: u64,
    pub observer: u64,
    pub settlement: u64,
    pub position: Position,
    pub resource: Resource,
    pub day: u32,
    pub terrain: Terrain,
    pub available: u64,
    pub capacity: u64,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExpeditionV8 {
    pub id: u64,
    pub actor: u64,
    pub settlement: u64,
    pub target: Position,
    pub resource: Resource,
    pub posted_day: u32,
    pub route_steps: u32,
    pub supply_required: u32,
    pub initial_food: u32,
    pub initial_water: u32,
    pub consent: Option<TravelReply>,
    pub status: ExpeditionStatusV8,
    pub arrived_day: Option<u32>,
    pub ended_day: Option<u32>,
    pub required_survey_days: u32,
    pub survey_progress: u32,
    pub observation: Option<SurveyObservationV8>,
    pub food_used: u32,
    pub water_used: u32,
    pub aborted: bool,
}
pub(super) fn supply_for(steps: u32) -> u32 {
    steps.div_ceil(4) * 2 + 3
}
impl WorldV3 {
    pub fn offer_expedition_v8(
        &mut self,
        actor: u64,
        target: Position,
        resource: Resource,
    ) -> Result<u64, V3Error> {
        self.ensure_boundary()?;
        self.offer_expedition_at_v8(actor, target, resource, self.day)
    }
    pub(super) fn offer_expedition_at_v8(
        &mut self,
        actor: u64,
        target: Position,
        resource: Resource,
        day: u32,
    ) -> Result<u64, V3Error> {
        let science = self.science_v8.as_ref().ok_or(V3Error::Invalid)?;
        if science.expeditions.len() >= EXPEDITION_LIMIT {
            return Err(V3Error::Capacity);
        }
        if self.expedition_active_v8(actor)
            || self.migrating_v4(actor)
            || self.cargo_active_v10(actor)
        {
            return Err(V3Error::Busy);
        }
        let e = self.entities.get(&actor).ok_or(V3Error::Invalid)?;
        let home = *self.memberships.get(&actor).ok_or(V3Error::Invalid)?;
        if e.life != Life::Alive
            || e.species != SpeciesId::Human
            || self.minor_v5(actor)
            || e.position != self.settlements[&home].position()
            || e.destination.is_some()
            || !target.valid()
            || !(1..=32).contains(&e.position.distance(target))
        {
            return Err(V3Error::Invalid);
        }
        if e.health < 60 || e.fatigue > 60 || e.hunger > 0 || e.thirst > 0 {
            return Err(V3Error::Invalid);
        }
        let path = self.route(e.position, target)?;
        let steps = path.len() as u32;
        let required = supply_for(steps);
        let food = e.inventory(Resource::Food);
        let water = e.inventory(Resource::Water);
        if food < required || water < required {
            return Err(V3Error::Insufficient);
        }
        let p = e.mind.personality();
        let interest =
            (u16::from(p.curiosity) + u16::from(p.courage) + u16::from(p.risk_tolerance)) / 3;
        let willing = mix(self.seed
            ^ actor.rotate_left(19)
            ^ u64::from(day)
            ^ u64::from(target.x as u32).rotate_left(11)
            ^ u64::from(target.y as u32))
            % 100
            < u64::from(interest);
        let survey_days = if science.technology.contains_key(&home) {
            1
        } else {
            2
        };
        let id = science.next_expedition;
        let consent = if willing {
            Some(self.offer_destination_at_v8(actor, target, day)?)
        } else {
            None
        };
        let accepted = consent == Some(TravelReply::Accepted);
        if accepted {
            self.release_worker_v4(actor);
            self.release_processing_worker_v6(actor);
            if let Some(c) = self.entities.get_mut(&actor).unwrap().cognition_v4.as_mut() {
                if let Some(plan) = &mut c.plan {
                    if plan.status == PlanStatus::Active {
                        plan.status = PlanStatus::Postponed;
                        plan.evaluated_day = day;
                        c.last_interrupted = Some(*plan);
                    }
                }
            }
        }
        let s = self.science_v8.as_mut().unwrap();
        s.next_expedition += 1;
        s.expeditions.insert(
            id,
            ExpeditionV8 {
                id,
                actor,
                settlement: home,
                target,
                resource,
                posted_day: day,
                route_steps: steps,
                supply_required: required,
                initial_food: food,
                initial_water: water,
                consent,
                status: if accepted {
                    ExpeditionStatusV8::Outbound
                } else {
                    ExpeditionStatusV8::Refused
                },
                arrived_day: None,
                ended_day: (!accepted).then_some(day),
                required_survey_days: survey_days,
                survey_progress: 0,
                observation: None,
                food_used: 0,
                water_used: 0,
                aborted: false,
            },
        );
        if accepted {
            s.active_expeditions.insert(actor, id);
        }
        Ok(id)
    }
    fn finish_expedition_v8(&mut self, id: u64, status: ExpeditionStatusV8, day: u32) {
        let s = self.science_v8.as_mut().unwrap();
        let e = s.expeditions.get_mut(&id).unwrap();
        e.status = status;
        e.ended_day = Some(day);
        s.active_expeditions.remove(&e.actor);
        if status == ExpeditionStatusV8::Completed {
            let archive = s.archives.entry(e.settlement).or_default();
            if archive.len() == ARCHIVE_LIMIT {
                archive.pop_front();
            }
            archive.push_back(id);
        }
        let actor = self.entities.get_mut(&e.actor).unwrap();
        actor.route.clear();
        actor.destination = None;
    }
    fn expedition_route_v8(&mut self, actor: u64, target: Position) -> Result<(), V3Error> {
        let route = self.route(self.entities[&actor].position, target)?;
        let a = self.entities.get_mut(&actor).unwrap();
        a.destination = route.back().copied();
        a.route = route;
        Ok(())
    }
    fn return_expedition_v8(&mut self, id: u64, day: u32, aborted: bool) -> Result<(), V3Error> {
        let e = self.expedition_v8(id).unwrap();
        let actor = e.actor;
        let home = self.settlements[&e.settlement].position();
        let pos = self.entities[&actor].position;
        let route = if pos != home {
            match self.route(pos, home) {
                Ok(r) => Some(r),
                Err(V3Error::NoRoute) => None,
                Err(e) => return Err(e),
            }
        } else {
            None
        };
        let record = self
            .science_v8
            .as_mut()
            .unwrap()
            .expeditions
            .get_mut(&id)
            .unwrap();
        record.aborted |= aborted;
        if pos == home {
            self.finish_expedition_v8(
                id,
                if aborted {
                    ExpeditionStatusV8::Abandoned
                } else {
                    ExpeditionStatusV8::Completed
                },
                day,
            );
        } else if let Some(route) = route {
            let a = self.entities.get_mut(&actor).unwrap();
            a.destination = route.back().copied();
            a.route = route;
            self.science_v8
                .as_mut()
                .unwrap()
                .expeditions
                .get_mut(&id)
                .unwrap()
                .status = ExpeditionStatusV8::Returning;
        } else {
            self.finish_expedition_v8(id, ExpeditionStatusV8::Abandoned, day);
        }
        Ok(())
    }
    pub fn cancel_expedition_v8(&mut self, actor: u64) -> Result<(), V3Error> {
        self.ensure_boundary()?;
        let id = *self
            .science_v8
            .as_ref()
            .and_then(|s| s.active_expeditions.get(&actor))
            .ok_or(V3Error::Invalid)?;
        // A cancellation is only a request to stop the assignment; actor keeps
        // all individually owned stock and may choose normal safety routes.
        self.finish_expedition_v8(id, ExpeditionStatusV8::Abandoned, self.day);
        Ok(())
    }
    pub(in crate::world_v3) fn expedition_membership_ended_v8(&mut self, actor: u64, day: u32) {
        if let Some(id) = self
            .science_v8
            .as_ref()
            .and_then(|s| s.active_expeditions.get(&actor))
            .copied()
        {
            let status = if self.entities[&actor].life == Life::Alive {
                ExpeditionStatusV8::Abandoned
            } else {
                ExpeditionStatusV8::ParticipantEnded
            };
            self.finish_expedition_v8(id, status, day);
        }
    }
    pub(in crate::world_v3) fn prepare_expedition_v8(
        &mut self,
        actor: u64,
        day: u32,
        missing: Option<Resource>,
    ) -> Result<(), V3Error> {
        let Some(id) = self
            .science_v8
            .as_ref()
            .and_then(|s| s.active_expeditions.get(&actor))
            .copied()
        else {
            return Ok(());
        };
        let e = self.expedition_v8(id).unwrap().clone();
        let a = &self.entities[&actor];
        if day > e.posted_day.saturating_add(EXPEDITION_DAYS) {
            self.finish_expedition_v8(id, ExpeditionStatusV8::Abandoned, day);
            return Ok(());
        }
        let local = weather_for(self.seed, a.position.chunk(), day);
        if e.status != ExpeditionStatusV8::Returning
            && (a.health < 45
                || a.fatigue > 85
                || a.medical.injury() >= 60
                || a.medical.illness() >= 60
                || matches!(missing, Some(Resource::Food | Resource::Water))
                || local.storm && local.exposure_damage(false) >= 4)
        {
            return self.return_expedition_v8(id, day, true);
        }
        let target = match e.status {
            ExpeditionStatusV8::Outbound => e.target,
            ExpeditionStatusV8::Returning => self.settlements[&e.settlement].position(),
            _ => return Ok(()),
        };
        if a.position != target && a.destination != Some(target) {
            match self.expedition_route_v8(actor, target) {
                Ok(()) => (),
                Err(V3Error::NoRoute) => {
                    self.finish_expedition_v8(id, ExpeditionStatusV8::Abandoned, day)
                }
                Err(e) => return Err(e),
            }
        }
        Ok(())
    }
    pub(in crate::world_v3) fn record_expedition_consumption_v8(
        &mut self,
        actor: u64,
        food: bool,
        water: bool,
    ) {
        if let Some(s) = &mut self.science_v8 {
            if let Some(id) = s.active_expeditions.get(&actor) {
                let e = s.expeditions.get_mut(id).unwrap();
                e.food_used += u32::from(food);
                e.water_used += u32::from(water);
            }
        }
    }
    pub(in crate::world_v3) fn expedition_after_move_v8(
        &mut self,
        actor: u64,
        day: u32,
    ) -> Result<bool, V3Error> {
        let Some(id) = self
            .science_v8
            .as_ref()
            .and_then(|s| s.active_expeditions.get(&actor))
            .copied()
        else {
            return Ok(false);
        };
        let e = self.expedition_v8(id).unwrap().clone();
        let pos = self.entities[&actor].position;
        match e.status {
            ExpeditionStatusV8::Outbound if pos == e.target => {
                let r = self
                    .science_v8
                    .as_mut()
                    .unwrap()
                    .expeditions
                    .get_mut(&id)
                    .unwrap();
                r.status = ExpeditionStatusV8::Surveying;
                r.arrived_day = Some(day);
                Ok(false)
            }
            ExpeditionStatusV8::Surveying
                if pos == e.target && e.arrived_day.is_some_and(|d| day > d) =>
            {
                let progress = e.survey_progress + 1;
                let sample = if progress == e.required_survey_days {
                    Some(self.query_chunk(pos.chunk())?)
                } else {
                    None
                };
                // Preflight the potential return route before committing the final
                // survey; derived caches may change but authoritative state cannot.
                if sample.is_some() {
                    let home = self.settlements[&e.settlement].position();
                    if let Err(error) = self.route(pos, home) {
                        if error != V3Error::NoRoute {
                            return Err(error);
                        }
                    }
                }
                let a = self.entities.get_mut(&actor).unwrap();
                a.fatigue = a.fatigue.saturating_add(8).min(100);
                a.mind.practice_v4();
                self.science_v8
                    .as_mut()
                    .unwrap()
                    .expeditions
                    .get_mut(&id)
                    .unwrap()
                    .survey_progress = progress;
                if let Some(chunk) = sample {
                    let i = e.resource.index();
                    let observation = SurveyObservationV8 {
                        expedition: id,
                        observer: actor,
                        settlement: e.settlement,
                        position: pos,
                        resource: e.resource,
                        day,
                        terrain: chunk.terrain,
                        available: chunk.available[i],
                        capacity: chunk.capacity[i],
                    };
                    if observation.available > 0 {
                        self.entities
                            .get_mut(&actor)
                            .unwrap()
                            .mind
                            .observe_survey_v8(actor, pos, e.resource, day);
                    }
                    self.science_v8
                        .as_mut()
                        .unwrap()
                        .expeditions
                        .get_mut(&id)
                        .unwrap()
                        .observation = Some(observation);
                    self.return_expedition_v8(id, day, false)?;
                }
                Ok(true)
            }
            ExpeditionStatusV8::Returning if pos == self.settlements[&e.settlement].position() => {
                self.finish_expedition_v8(
                    id,
                    if e.aborted {
                        ExpeditionStatusV8::Abandoned
                    } else {
                        ExpeditionStatusV8::Completed
                    },
                    day,
                );
                Ok(false)
            }
            _ => Ok(false),
        }
    }
}
impl ScienceV8 {
    pub(super) fn valid_expeditions(&self, w: &WorldV3, latest: u32) -> bool {
        if self.expeditions.len() > EXPEDITION_LIMIT
            || self.next_expedition != self.expeditions.len() as u64 + 1
            || self.archives.len() > w.settlements.len()
        {
            return false;
        }
        let mut active = BTreeMap::new();
        for (&id, e) in &self.expeditions {
            let Some(a) = w.entities.get(&e.actor) else {
                return false;
            };
            let Some(home) = w.settlements.get(&e.settlement) else {
                return false;
            };
            let tech = self
                .technology
                .get(&e.settlement)
                .is_some_and(|t| t.learned_day <= e.posted_day);
            if e.id != id
                || id == 0
                || id >= self.next_expedition
                || a.species != SpeciesId::Human
                || !e.target.valid()
                || !(1..=32).contains(&home.position().distance(e.target))
                || e.route_steps < home.position().distance(e.target)
                || e.route_steps as usize > ROUTE_LIMIT
                || e.supply_required != supply_for(e.route_steps)
                || e.initial_food < e.supply_required
                || e.initial_water < e.supply_required
                || e.initial_food.saturating_add(e.initial_water) > INVENTORY_CAPACITY
                || e.posted_day > latest
                || e.required_survey_days != (if tech { 1 } else { 2 })
                || e.survey_progress > e.required_survey_days
                || e.food_used > latest - e.posted_day
                || e.water_used > latest - e.posted_day
                || e.arrived_day
                    .is_some_and(|d| d <= e.posted_day || d > latest)
            {
                return false;
            }
            if let Some(o) = &e.observation {
                let expected = terrain_for(w.seed, o.position.chunk());
                let capacity = expected.capacities()[o.resource.index()]
                    * if w.renewal && o.day >= YEAR32 { 2 } else { 1 };
                if o.expedition != id
                    || o.observer != e.actor
                    || o.settlement != e.settlement
                    || o.position != e.target
                    || o.resource != e.resource
                    || o.terrain != expected
                    || o.capacity != capacity
                    || o.available > capacity
                    || e.arrived_day
                        .is_none_or(|d| o.day < d.saturating_add(e.required_survey_days))
                    || o.day > latest
                    || e.survey_progress != e.required_survey_days
                {
                    return false;
                }
            } else if e.survey_progress == e.required_survey_days {
                return false;
            }
            if e.status.active() {
                if e.consent != Some(TravelReply::Accepted)
                    || e.ended_day.is_some()
                    || a.life != Life::Alive
                    || w.minor_v5(e.actor)
                    || w.memberships.get(&e.actor) != Some(&e.settlement)
                    || active.insert(e.actor, id).is_some()
                    || latest > e.posted_day.saturating_add(EXPEDITION_DAYS + 1)
                {
                    return false;
                }
                match e.status {
                    ExpeditionStatusV8::Outbound => {
                        if e.arrived_day.is_some()
                            || e.observation.is_some()
                            || a.position == e.target
                            || a.destination != Some(e.target)
                        {
                            return false;
                        }
                    }
                    ExpeditionStatusV8::Surveying => {
                        if e.arrived_day.is_none()
                            || e.observation.is_some()
                            || a.position != e.target
                            || a.destination.is_some()
                        {
                            return false;
                        }
                    }
                    ExpeditionStatusV8::Returning => {
                        if !e.aborted && e.observation.is_none()
                            || a.position == home.position()
                            || a.destination != Some(home.position())
                        {
                            return false;
                        }
                    }
                    _ => return false,
                }
            } else {
                if e.ended_day.is_none_or(|d| {
                    d < e.posted_day
                        || d > latest
                        || e.arrived_day.is_some_and(|a| a > d)
                        || e.observation.as_ref().is_some_and(|o| o.day > d)
                }) {
                    return false;
                }
                if e.status == ExpeditionStatusV8::Refused {
                    if e.consent == Some(TravelReply::Accepted)
                        || e.arrived_day.is_some()
                        || e.observation.is_some()
                        || e.survey_progress != 0
                        || e.food_used != 0
                        || e.water_used != 0
                        || e.ended_day != Some(e.posted_day)
                    {
                        return false;
                    }
                } else if e.consent != Some(TravelReply::Accepted) {
                    return false;
                }
                if e.status == ExpeditionStatusV8::Completed
                    && (e.aborted
                        || e.observation
                            .as_ref()
                            .is_none_or(|o| e.ended_day.unwrap() < o.day))
                {
                    return false;
                }
            }
        }
        if active != self.active_expeditions {
            return false;
        }
        let mut completed: Vec<_> = self
            .expeditions
            .values()
            .filter(|e| e.status == ExpeditionStatusV8::Completed)
            .collect();
        completed.sort_unstable_by_key(|e| (e.ended_day.unwrap(), e.actor, e.id));
        let mut archives = BTreeMap::<u64, VecDeque<u64>>::new();
        for e in completed {
            let a = archives.entry(e.settlement).or_default();
            if a.len() == ARCHIVE_LIMIT {
                a.pop_front();
            }
            a.push_back(e.id);
        }
        self.archives == archives
    }
}
