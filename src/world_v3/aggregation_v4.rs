//! Budgeted spatial reductions across explicit S0..S4 responsibility tiers.
//! Offscreen tiers reduce cognitive work, not biological time or identity.
//! Settlement planning submits actual voluntary supply tasks; regional events
//! reflect real shortages/exposure/migration. Planet sums modified chunks only.
use super::*;
#[repr(u8)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum SimulationTier {
    #[default]
    S0,
    S1,
    S2,
    S3,
    S4,
}
impl SimulationTier {
    pub(super) fn period(self) -> u32 {
        [1, 4, 8, 16, 32][self as usize]
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InterestV4 {
    pub focus: Option<Position>,
    pub detailed: u32,
    pub local: u32,
    pub settlement: u32,
    pub regional: u32,
}
impl InterestV4 {
    fn valid(self) -> bool {
        self.focus.is_none_or(Position::valid)
            && self.detailed <= self.local
            && self.local <= self.settlement
            && self.settlement <= self.regional
            && self.regional <= 1_000_000
    }
    fn tier(self, p: Position, member: bool) -> SimulationTier {
        let Some(f) = self.focus else {
            return SimulationTier::S0;
        };
        let d = f.distance(p);
        if d <= self.detailed {
            SimulationTier::S0
        } else if d <= self.local {
            SimulationTier::S1
        } else if member && d <= self.settlement {
            SimulationTier::S2
        } else if d <= self.regional {
            SimulationTier::S3
        } else {
            SimulationTier::S4
        }
    }
}
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DailyPeopleV4 {
    pub day: u32,
    pub living: u32,
    pub humans: u32,
    pub health_sum: u64,
    pub shortages: u32,
    pub exposed: u32,
    pub migrants: u32,
    pub deaths: u32,
    pub labor: u32,
    pub tiers: [u32; 5],
    pub personal_stock: [u64; 6],
    pub gathered: [u64; 6],
    pub consumed: [u64; 6],
}
impl DailyPeopleV4 {
    fn add(&mut self, other: &Self) {
        self.living += other.living;
        self.humans += other.humans;
        self.health_sum += other.health_sum;
        self.shortages += other.shortages;
        self.exposed += other.exposed;
        self.migrants += other.migrants;
        self.deaths += other.deaths;
        self.labor += other.labor;
        for i in 0..5 {
            self.tiers[i] += other.tiers[i];
        }
        for i in 0..6 {
            self.personal_stock[i] += other.personal_stock[i];
            self.gathered[i] += other.gathered[i];
            self.consumed[i] += other.consumed[i];
        }
    }
    fn valid(&self, latest: u32) -> bool {
        self.day <= latest
            && self.living as usize <= MAX_POPULATION
            && self.humans <= self.living
            && self.health_sum <= u64::from(self.living) * 100
            && self.shortages <= self.living
            && self.exposed <= self.living
            && self.migrants <= self.living
            && self.deaths as usize <= MAX_POPULATION
            && self.labor as usize <= MAX_POPULATION
            && self.tiers.iter().map(|v| u64::from(*v)).sum::<u64>() == u64::from(self.living)
            && self
                .personal_stock
                .iter()
                .all(|&v| v <= MAX_POPULATION as u64 * u64::from(INVENTORY_CAPACITY))
            && self.personal_stock.iter().sum::<u64>()
                <= u64::from(self.living) * u64::from(INVENTORY_CAPACITY)
            && self
                .gathered
                .into_iter()
                .chain(self.consumed)
                .all(|v| v <= MAX_POPULATION as u64 * 200)
    }
}
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SettlementDailyV4 {
    pub people: DailyPeopleV4,
    pub onsite: u32,
    pub stock: [u64; 6],
    pub project_progress: u32,
    pub project_required: u32,
    pub shelter: bool,
    pub weather_danger: u8,
    pub supply_proposals: u32,
}
impl SettlementDailyV4 {
    fn reset_for(&mut self, day: u32) {
        if self.people.day != day {
            *self = Self {
                people: DailyPeopleV4 {
                    day,
                    ..Default::default()
                },
                ..Default::default()
            };
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum RegionEventKind {
    Scarcity,
    Exposure,
    Migration,
    Stable,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RegionEventV4 {
    pub day: u32,
    pub kind: RegionEventKind,
    pub occurrences: u32,
}
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RegionDailyV4 {
    pub people: DailyPeopleV4,
    pub settlements: u32,
    pub settlement_stock: [u64; 6],
    pub modified_chunks: u32,
    pub known_capacity: [u64; 6],
    pub available: [u64; 6],
    pub last_event: Option<RegionEventV4>,
    pub event_days: u32,
    pub event_counts: [u32; 4],
}
impl RegionDailyV4 {
    fn reset_for(&mut self, day: u32) {
        if self.people.day != day {
            let event = self.last_event;
            let event_days = self.event_days;
            let event_counts = self.event_counts;
            *self = Self {
                people: DailyPeopleV4 {
                    day,
                    ..Default::default()
                },
                last_event: event,
                event_days,
                event_counts,
                ..Default::default()
            };
        }
    }
}
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlanetDailyV4 {
    pub people: DailyPeopleV4,
    pub completed: bool,
    pub resource_day: u32,
    pub regions: u32,
    pub settlements: u32,
    pub modified_chunks: u32,
    pub known_capacity: [u64; 6],
    pub available: [u64; 6],
    pub communal_stock: [u64; 6],
    pub extinct: bool,
    pub renewal: bool,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
enum Phase {
    #[default]
    Idle,
    Actors,
    Residents,
    Settlements,
    Chunks,
    Regions,
    Final,
}
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AggregationV4 {
    interest: InterestV4,
    day: u32,
    phase: Phase,
    after: Option<u64>,
    regions: BTreeMap<u64, RegionDailyV4>,
    settlements: BTreeMap<u64, SettlementDailyV4>,
    planet: PlanetDailyV4,
    work_items: u64,
    cumulative_events: [u64; 4],
    start_gathered: [u64; 6],
    start_consumed: [u64; 6],
    end_gathered: [u64; 6],
    end_consumed: [u64; 6],
}
fn next_key<T>(m: &BTreeMap<u64, T>, after: Option<u64>) -> Option<u64> {
    match after {
        Some(k) => m.range((Excluded(k), Unbounded)).next().map(|(&k, _)| k),
        None => m.first_key_value().map(|(&k, _)| k),
    }
}
impl WorldV3 {
    pub fn configure_interest_v4(&mut self, interest: InterestV4) -> Result<(), V3Error> {
        self.ensure_boundary()?;
        if !interest.valid() {
            return Err(V3Error::Invalid);
        }
        self.aggregation_v4
            .as_mut()
            .ok_or(V3Error::Invalid)?
            .interest = interest;
        Ok(())
    }
    pub fn interest_v4(&self) -> Option<InterestV4> {
        self.aggregation_v4.as_ref().map(|a| a.interest)
    }
    pub fn planet_v4(&self) -> Option<&PlanetDailyV4> {
        self.aggregation_v4.as_ref().map(|a| &a.planet)
    }
    pub fn region_v4(&self, c: RegionCoord) -> Option<&RegionDailyV4> {
        self.aggregation_v4.as_ref()?.regions.get(&c.key())
    }
    pub fn settlement_daily_v4(&self, id: u64) -> Option<&SettlementDailyV4> {
        self.aggregation_v4.as_ref()?.settlements.get(&id)
    }
    /// Cumulative coalesced occurrence counts: scarcity, exposure, migration, stable.
    /// Planet counts survive pruning an empty, unmodified sparse region.
    pub fn event_counts_v4(&self, region: Option<RegionCoord>) -> Option<[u64; 4]> {
        let a = self.aggregation_v4.as_ref()?;
        match region {
            None => Some(a.cumulative_events),
            Some(r) => a
                .regions
                .get(&r.key())
                .map(|s| s.event_counts.map(u64::from)),
        }
    }
    pub fn aggregate_work_v4(&self) -> u64 {
        self.aggregation_v4.as_ref().map_or(0, |a| a.work_items)
    }
    pub fn simulation_tier_v4(&self, actor: u64) -> Option<SimulationTier> {
        self.entities.get(&actor)?.cognition_v4().map(|c| c.tier)
    }
    pub(super) fn cognition_schedule_v4(
        &mut self,
        actor: u64,
        day: u32,
        missing: Option<Resource>,
    ) -> Option<(SimulationTier, bool)> {
        let a = self.aggregation_v4.as_ref()?;
        let e = &self.entities[&actor];
        let mut tier = a
            .interest
            .tier(e.position, self.memberships.contains_key(&actor));
        // Severe individual conditions wake offscreen actors immediately.
        let emergency = missing.is_some()
            || e.health < 60
            || e.hunger > 0
            || e.thirst > 0
            || e.medical.injury() >= 45
            || e.medical.illness() >= 45;
        if tier != SimulationTier::S0
            && (emergency || self.migrating_v4(actor) || self.cargo_active_v10(actor))
        {
            tier = SimulationTier::S1;
        }
        let c = self
            .entities
            .get_mut(&actor)
            .unwrap()
            .cognition_v4
            .as_mut()
            .unwrap();
        let changed = c.tier != tier;
        if changed {
            c.tier = tier;
            c.tier_transitions = c.tier_transitions.saturating_add(1);
        }
        let due = changed
            || emergency
            || (u64::from(day) + actor).is_multiple_of(u64::from(tier.period()));
        Some((tier, due))
    }
    pub(super) fn record_settlement_consumption_v6(&mut self, id: u64, day: u32, delta: [u64; 6]) {
        let pos = self.settlements[&id].position();
        let a = self.aggregation_v4.as_mut().expect("v6 aggregate");
        let s = a.settlements.entry(id).or_default();
        s.reset_for(day);
        let r = a
            .regions
            .entry(RegionCoord::from_position(pos).key())
            .or_default();
        r.reset_for(day);
        for i in 0..6 {
            s.people.consumed[i] += delta[i];
            r.people.consumed[i] += delta[i];
        }
    }
    pub(super) fn begin_aggregates_v4(&mut self, day: u32) {
        if let Some(a) = &mut self.aggregation_v4 {
            a.day = day;
            a.phase = Phase::Actors;
            a.after = None;
            a.start_gathered = self.gathered;
            a.start_consumed = self.consumed;
            a.planet = PlanetDailyV4 {
                people: DailyPeopleV4 {
                    day,
                    ..Default::default()
                },
                resource_day: day,
                ..Default::default()
            };
        }
    }
    /// Reduction after one actual individual update. No synthetic people/stock.
    /// Gathering/consumption attributed to actor's update region; communal state
    /// read at actual settlement location during its dedicated stage.
    pub(super) fn aggregate_actor_v4(
        &mut self,
        actor: u64,
        day: u32,
        worked: bool,
        gathered: [u64; 6],
        consumed: [u64; 6],
    ) {
        if self.aggregation_v4.is_none() {
            return;
        }
        let e = &self.entities[&actor];
        let region = RegionCoord::from_position(e.position);
        let one = DailyPeopleV4 {
            day,
            gathered,
            consumed,
            labor: u32::from(worked),
            deaths: u32::from(e.life == Life::Dead),
            ..Default::default()
        };
        let membership = self.memberships.get(&actor).copied();
        let a = self.aggregation_v4.as_mut().unwrap();
        let r = a.regions.entry(region.key()).or_default();
        r.reset_for(day);
        r.people.add(&one);
        if let Some(id) = membership {
            let s = a.settlements.entry(id).or_default();
            s.reset_for(day);
            s.people.add(&one);
        }
    }
    /// Execute exactly one aggregate unit (or O(1) phase transition).
    /// True signals day completion; calling advance with split budgets cannot
    /// re-run settlement proposals or increment coalesced events twice.
    pub(super) fn aggregate_step_v4(&mut self, day: u32) -> Result<bool, V3Error> {
        let Some(a) = self.aggregation_v4.as_ref() else {
            return Ok(true);
        };
        if a.day != day {
            return Err(V3Error::BadSave);
        }
        let phase = a.phase;
        let after = a.after;
        match phase {
            Phase::Idle => return Err(V3Error::BadSave),
            Phase::Actors => {
                let a = self.aggregation_v4.as_mut().unwrap();
                a.phase = Phase::Residents;
                a.after = None;
            }
            Phase::Residents => {
                let next = match after {
                    Some(id) => self.living.range((Excluded(id), Unbounded)).next().copied(),
                    None => self.living.first().copied(),
                };
                if let Some(actor) = next {
                    let e = &self.entities[&actor];
                    let mut one = DailyPeopleV4 {
                        day,
                        living: 1,
                        humans: u32::from(e.species == SpeciesId::Human),
                        health_sum: u64::from(e.health),
                        shortages: u32::from(e.hunger > 0 || e.thirst > 0),
                        exposed: u32::from(e.medical.last_effects().exposure_damage > 0),
                        migrants: u32::from(self.migrating_v4(actor)),
                        personal_stock: e.inventory.map(u64::from),
                        ..Default::default()
                    };
                    one.tiers[e.cognition_v4().unwrap().tier as usize] = 1;
                    let membership = self.memberships.get(&actor).copied();
                    let onsite =
                        membership.is_some_and(|id| self.settlements[&id].position() == e.position);
                    let a = self.aggregation_v4.as_mut().unwrap();
                    let r = a
                        .regions
                        .entry(RegionCoord::from_position(e.position).key())
                        .or_default();
                    r.reset_for(day);
                    r.people.add(&one);
                    if let Some(id) = membership {
                        let s = a.settlements.entry(id).or_default();
                        s.reset_for(day);
                        s.people.add(&one);
                        s.onsite += u32::from(onsite);
                    }
                    a.after = Some(actor);
                } else {
                    let a = self.aggregation_v4.as_mut().unwrap();
                    a.phase = Phase::Settlements;
                    a.after = None;
                }
            }
            Phase::Settlements => {
                if let Some(id) = next_key(&self.settlements, after) {
                    self.economy_settlement_tick_v6(id, day)?;
                    self.waste_tick(id, day)?;
                    self.research_settlement_tick_v8(id, day)?;
                    self.diffusion_settlement_tick_v17(id, day);
                    self.sanitation_settlement_tick_v9(id, day)?;
                    self.council_settlement_tick_v7(id, day);
                    self.diplomacy_settlement_tick_v7(id, day);
                    self.settlement_lifecycle_tick_v11(id, day);
                    let settlement = &self.settlements[&id];
                    let pos = settlement.position();
                    let stock = [
                        Resource::Food,
                        Resource::Water,
                        Resource::Wood,
                        Resource::Stone,
                        Resource::Fiber,
                        Resource::Medicine,
                    ]
                    .map(|r| u64::from(settlement.stock(r)));
                    let project = settlement
                        .project()
                        .map(|p| (p.completed_work(), p.required_work()))
                        .unwrap_or((0, 0));
                    let sheltered = self.usable_shelter_v6(id);
                    let danger = self
                        .weather_chunk(pos.chunk(), day)
                        .exposure_damage(!sheltered);
                    let s = self
                        .aggregation_v4
                        .as_mut()
                        .unwrap()
                        .settlements
                        .entry(id)
                        .or_default();
                    s.reset_for(day);
                    s.stock = stock;
                    s.project_progress = project.0;
                    s.project_required = project.1;
                    s.shelter = sheltered;
                    s.weather_danger = danger;
                    let population = s.people.living;
                    let low_tier = s.people.tiers[2..].iter().any(|v| *v > 0);
                    // Aggregate settlement needs request actual work, but never
                    // assign labor or move ownership until individual consent.
                    let mut added = 0;
                    if population > 0 {
                        for r in [Resource::Food, Resource::Water] {
                            let governed = self.council_supply_target_v7(id, r, population);
                            if !low_tier && governed.is_none() {
                                continue;
                            }
                            let target = governed.unwrap_or((population * 2).min(16));
                            let amount = target.saturating_sub(stock[r.index()] as u32);
                            if amount > 0 && self.automatic_supply_v4(id, r, amount, day) {
                                added += 1;
                            }
                        }
                    }
                    let a = self.aggregation_v4.as_mut().unwrap();
                    a.settlements.get_mut(&id).unwrap().supply_proposals = added;
                    let r = a
                        .regions
                        .entry(RegionCoord::from_position(pos).key())
                        .or_default();
                    r.reset_for(day);
                    r.settlements += 1;
                    for (i, v) in stock.into_iter().enumerate() {
                        r.settlement_stock[i] += v;
                    }
                    a.after = Some(id);
                } else {
                    let a = self.aggregation_v4.as_mut().unwrap();
                    a.phase = Phase::Chunks;
                    a.after = None;
                }
            }
            Phase::Chunks => {
                if let Some(key) = next_key(&self.chunks, after) {
                    let mut c = self.chunks[&key].clone();
                    c.refresh(self.seed, self.terrain_at(c.coord), day, self.renewal)?;
                    let p = Position {
                        x: c.coord.x * CHUNK_SIDE,
                        y: c.coord.y * CHUNK_SIDE,
                    };
                    let a = self.aggregation_v4.as_mut().unwrap();
                    let r = a
                        .regions
                        .entry(RegionCoord::from_position(p).key())
                        .or_default();
                    r.reset_for(day);
                    r.modified_chunks += 1;
                    for i in 0..6 {
                        r.known_capacity[i] += c.original[i] * if self.renewal { 2 } else { 1 };
                        r.available[i] += c.available[i];
                    }
                    a.after = Some(key);
                } else {
                    let a = self.aggregation_v4.as_mut().unwrap();
                    a.phase = Phase::Regions;
                    a.after = None;
                }
            }
            Phase::Regions => {
                let a = self.aggregation_v4.as_mut().unwrap();
                if let Some(key) = next_key(&a.regions, after) {
                    let r = a.regions.get_mut(&key).unwrap();
                    r.reset_for(day);
                    // A region with no living residents, settlement or modified
                    // chunk and no activity today is not retained forever.
                    if r.people
                        == (DailyPeopleV4 {
                            day,
                            ..Default::default()
                        })
                        && r.settlements == 0
                        && r.modified_chunks == 0
                    {
                        a.regions.remove(&key);
                        a.after = Some(key);
                        a.work_items += 1;
                        return Ok(false);
                    }
                    let kind = if r.people.shortages > 0 {
                        RegionEventKind::Scarcity
                    } else if r.people.exposed > 0 {
                        RegionEventKind::Exposure
                    } else if r.people.migrants > 0 {
                        RegionEventKind::Migration
                    } else {
                        RegionEventKind::Stable
                    };
                    // Coalesce consecutive same-kind days with exact occurrence
                    // count and last observed day; no unbounded per-actor event log.
                    if let Some(ev) = &mut r.last_event {
                        if ev.kind == kind {
                            ev.day = day;
                            ev.occurrences = ev.occurrences.saturating_add(1);
                        } else {
                            *ev = RegionEventV4 {
                                day,
                                kind,
                                occurrences: 1,
                            };
                        }
                    } else {
                        r.last_event = Some(RegionEventV4 {
                            day,
                            kind,
                            occurrences: 1,
                        });
                    }
                    r.event_days = r.event_days.saturating_add(1);
                    let index = match kind {
                        RegionEventKind::Scarcity => 0,
                        RegionEventKind::Exposure => 1,
                        RegionEventKind::Migration => 2,
                        RegionEventKind::Stable => 3,
                    };
                    r.event_counts[index] = r.event_counts[index].saturating_add(1);
                    a.cumulative_events[index] = a.cumulative_events[index].saturating_add(1);
                    a.planet.people.add(&r.people);
                    a.planet.regions += 1;
                    a.planet.settlements += r.settlements;
                    a.planet.modified_chunks += r.modified_chunks;
                    for i in 0..6 {
                        a.planet.known_capacity[i] += r.known_capacity[i];
                        a.planet.available[i] += r.available[i];
                        a.planet.communal_stock[i] += r.settlement_stock[i];
                    }
                    a.after = Some(key);
                } else {
                    a.phase = Phase::Final;
                    a.after = None;
                }
            }
            Phase::Final => {
                let extinct = self.game_over();
                let renewal = self.renewal;
                let a = self.aggregation_v4.as_mut().unwrap();
                if a.planet.people.living as usize != self.living.len()
                    || a.planet.people.humans != self.living_humans
                {
                    return Err(V3Error::BadSave);
                }
                if (0..6).any(|i| {
                    a.start_gathered[i].checked_add(a.planet.people.gathered[i])
                        != Some(self.gathered[i])
                        || a.start_consumed[i].checked_add(a.planet.people.consumed[i])
                            != Some(self.consumed[i])
                }) {
                    return Err(V3Error::BadSave);
                }
                a.end_gathered = self.gathered;
                a.end_consumed = self.consumed;
                a.planet.completed = true;
                a.planet.extinct = extinct;
                a.planet.renewal = renewal;
                a.phase = Phase::Idle;
                a.after = None;
                a.work_items += 1;
                return Ok(true);
            }
        }
        self.aggregation_v4.as_mut().unwrap().work_items += 1;
        Ok(false)
    }
    /// Canonical ascension remains atomic (five identities). Resource capacity
    /// is exactly doubled from last completed modified-chunk summary; availability
    /// is explicitly timestamped as previous-day, not falsely called current.
    pub(super) fn aggregate_ascension_v4(&mut self, day: u32) {
        if let Some(a) = &mut self.aggregation_v4 {
            a.day = day;
            a.phase = Phase::Idle;
            a.after = None;
            a.planet.people = DailyPeopleV4 {
                day,
                ..Default::default()
            };
            a.planet.extinct = true;
            a.planet.renewal = true;
            a.planet.completed = true;
            for v in &mut a.planet.known_capacity {
                *v *= 2;
            }
        }
    }
    pub(super) fn validate_aggregate_v4(&self, latest: u32) -> bool {
        let Some(a) = &self.aggregation_v4 else {
            return !self.cognition_v4;
        };
        if !self.cognition_v4
            || !a.interest.valid()
            || a.day > latest
            || a.planet.people.day > a.day
            || a.planet.resource_day > a.day
            || !a.planet.people.valid(latest)
            || a.regions.len() > 2 * MAX_POPULATION + MAX_MODIFIED_CHUNKS + 10_000
            || a.settlements.len() > self.settlements.len()
        {
            return false;
        }
        if self.cursor.is_some() != (a.phase != Phase::Idle)
            || self.cursor.is_some() && a.day != latest
        {
            return false;
        }
        if let Some(cursor) = &self.cursor {
            if a.planet.completed
                || (a.phase != Phase::Actors
                    && self
                        .living
                        .range((Excluded(cursor.after), Unbounded))
                        .next()
                        .is_some())
            {
                return false;
            }
        }
        if a.after.is_some_and(|k| match a.phase {
            Phase::Residents => !self.living.contains(&k),
            Phase::Settlements => !self.settlements.contains_key(&k),
            Phase::Chunks => !self.chunks.contains_key(&k),
            Phase::Regions => false,
            _ => true,
        }) {
            return false;
        }
        if a.regions.values().any(|r| {
            !r.people.valid(latest)
                || r.event_counts.iter().map(|v| u64::from(*v)).sum::<u64>()
                    != u64::from(r.event_days)
                || r.event_counts.iter().any(|v| *v > latest)
                || r.last_event.is_some_and(|e| {
                    e.day > latest
                        || e.occurrences == 0
                        || e.occurrences > r.event_days
                        || r.event_days > latest
                })
                || (0..6).any(|i| {
                    r.available[i] > r.known_capacity[i]
                        || r.known_capacity[i] > u64::from(r.modified_chunks) * 20_000
                })
                || r.modified_chunks as usize > MAX_MODIFIED_CHUNKS
        }) {
            return false;
        }
        for i in 0..4 {
            let kept = a
                .regions
                .values()
                .map(|r| u64::from(r.event_counts[i]))
                .sum::<u64>();
            if a.cumulative_events[i] < kept
                || a.cumulative_events[i]
                    > u64::from(latest) * (2 * MAX_POPULATION + MAX_MODIFIED_CHUNKS + 10_000) as u64
            {
                return false;
            }
        }
        if a.settlements.iter().any(|(id, s)| {
            !self.settlements.contains_key(id)
                || !s.people.valid(latest)
                || s.onsite > s.people.living
                || s.project_progress > s.project_required
                || s.supply_proposals > 2
        }) {
            return false;
        }
        if (0..6).any(|i| {
            a.planet.available[i] > a.planet.known_capacity[i]
                || a.planet.known_capacity[i] > u64::from(a.planet.modified_chunks) * 20_000
        }) {
            return false;
        }
        if self.cursor.is_some() {
            let mut gathered = [0u64; 6];
            let mut consumed = [0u64; 6];
            for r in a.regions.values().filter(|r| r.people.day == a.day) {
                for i in 0..6 {
                    gathered[i] = match gathered[i].checked_add(r.people.gathered[i]) {
                        Some(x) => x,
                        None => return false,
                    };
                    consumed[i] = match consumed[i].checked_add(r.people.consumed[i]) {
                        Some(x) => x,
                        None => return false,
                    };
                }
            }
            if (0..6).any(|i| {
                a.start_gathered[i].checked_add(gathered[i]) != Some(self.gathered[i])
                    || a.start_consumed[i].checked_add(consumed[i]) != Some(self.consumed[i])
            }) {
                return false;
            }
            // Resident reduction is based on actual final members/positions, not
            // actor-order intermediate balances (e.g. somebody receives later aid).
            let mut regions = BTreeMap::<u64, DailyPeopleV4>::new();
            let mut settlements = BTreeMap::<u64, (DailyPeopleV4, u32)>::new();
            let resident_prefix = match a.phase {
                Phase::Actors => Some(0),
                Phase::Residents => Some(a.after.unwrap_or(0)),
                _ => None,
            };
            for id in self
                .living
                .iter()
                .copied()
                .filter(|id| resident_prefix.is_none_or(|last| *id <= last))
            {
                let e = &self.entities[&id];
                let mut p = DailyPeopleV4 {
                    day: a.day,
                    living: 1,
                    humans: u32::from(e.species == SpeciesId::Human),
                    health_sum: u64::from(e.health),
                    shortages: u32::from(e.hunger > 0 || e.thirst > 0),
                    exposed: u32::from(e.medical.last_effects().exposure_damage > 0),
                    migrants: u32::from(self.migrating_v4(id)),
                    personal_stock: e.inventory.map(u64::from),
                    ..Default::default()
                };
                p.tiers[e.cognition_v4().unwrap().tier as usize] = 1;
                regions
                    .entry(RegionCoord::from_position(e.position).key())
                    .or_insert_with(|| DailyPeopleV4 {
                        day: a.day,
                        ..Default::default()
                    })
                    .add(&p);
                if let Some(s) = self.memberships.get(&id) {
                    let item = settlements.entry(*s).or_insert_with(|| {
                        (
                            DailyPeopleV4 {
                                day: a.day,
                                ..Default::default()
                            },
                            0,
                        )
                    });
                    item.0.add(&p);
                    item.1 += u32::from(self.settlements[s].position() == e.position);
                }
            }
            let resident_match = |actual: &DailyPeopleV4, expected: &DailyPeopleV4| {
                actual.living == expected.living
                    && actual.humans == expected.humans
                    && actual.health_sum == expected.health_sum
                    && actual.shortages == expected.shortages
                    && actual.exposed == expected.exposed
                    && actual.migrants == expected.migrants
                    && actual.tiers == expected.tiers
                    && actual.personal_stock == expected.personal_stock
            };
            let zero = DailyPeopleV4 {
                day: a.day,
                ..Default::default()
            };
            if a.regions
                .iter()
                .filter(|(_, r)| r.people.day == a.day)
                .any(|(key, r)| !resident_match(&r.people, regions.get(key).unwrap_or(&zero)))
                || regions.iter().any(|(key, p)| {
                    !a.regions
                        .get(key)
                        .is_some_and(|r| r.people.day == a.day && resident_match(&r.people, p))
                })
            {
                return false;
            }
            if a.settlements
                .iter()
                .filter(|(_, s)| s.people.day == a.day)
                .any(|(id, s)| {
                    let (p, n) = settlements.get(id).map_or((&zero, 0), |(p, n)| (p, *n));
                    !resident_match(&s.people, p) || s.onsite != n
                })
                || settlements.iter().any(|(id, (p, n))| {
                    !a.settlements.get(id).is_some_and(|s| {
                        s.people.day == a.day && resident_match(&s.people, p) && s.onsite == *n
                    })
                })
            {
                return false;
            }
            // Validate already-reduced planet region prefix; a forged phase/key
            // cannot skip a region then claim a full global total.
            let mut total = DailyPeopleV4 {
                day: a.day,
                ..Default::default()
            };
            let prefix = match a.phase {
                Phase::Regions => a.after,
                Phase::Final => Some(u64::MAX),
                _ => None,
            };
            if let Some(last) = prefix {
                for (_, r) in a
                    .regions
                    .range(..=last)
                    .filter(|(_, r)| r.people.day == a.day)
                {
                    total.add(&r.people);
                    if !total.valid(latest) {
                        return false;
                    }
                }
            }
            if total != a.planet.people {
                return false;
            }
        }
        if a.planet.completed && a.planet.people.day == a.day && !a.planet.renewal {
            let mut total = DailyPeopleV4 {
                day: a.day,
                ..Default::default()
            };
            for r in a.regions.values().filter(|r| r.people.day == a.day) {
                total.add(&r.people);
                if !total.valid(latest) {
                    return false;
                }
            }
            if total != a.planet.people
                || (0..6).any(|i| {
                    a.start_gathered[i].checked_add(total.gathered[i]) != Some(a.end_gathered[i])
                        || a.start_consumed[i].checked_add(total.consumed[i])
                            != Some(a.end_consumed[i])
                })
            {
                return false;
            }
        }
        true
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn site(w: &WorldV3, lo: u32, hi: u32) -> Position {
        (-12..=12)
            .flat_map(|x| {
                (-12..=12).map(move |y| Position {
                    x: x * 16,
                    y: y * 16,
                })
            })
            .filter(|p| {
                (lo..=hi).contains(&p.distance(Position::ORIGIN))
                    && w.terrain_at(p.chunk()).travel_cost().is_some()
            })
            .min_by_key(|p| p.distance(Position::ORIGIN))
            .expect("passable fixture")
    }
    fn tiers_fixture() -> (WorldV3, u64) {
        let mut w = WorldV3::synthetic_region_v4(7, 1).unwrap();
        for (lo, hi) in [(8, 32), (40, 100), (140, 220), (260, 350)] {
            let p = site(&w, lo, hi);
            w.spawn_synthetic(SpeciesId::Human, 24, p).unwrap();
        }
        let camp = w.establish_settlement(3, "Far Camp").unwrap();
        w.configure_interest_v4(InterestV4 {
            focus: Some(Position::ORIGIN),
            detailed: 2,
            local: 35,
            settlement: 110,
            regional: 230,
        })
        .unwrap();
        (w, camp)
    }
    #[test]
    fn tiers_have_distinct_cadence_and_offscreen_settlement_proposes_real_work() {
        let (mut w, camp) = tiers_fixture();
        w.advance(1, u32::MAX).unwrap();
        for (id, tier) in [
            (1, SimulationTier::S0),
            (2, SimulationTier::S1),
            (3, SimulationTier::S2),
            (4, SimulationTier::S3),
            (5, SimulationTier::S4),
        ] {
            assert_eq!(w.simulation_tier_v4(id), Some(tier));
            assert_eq!(w.entities[&id].last_update, 1);
        }
        let daily = w.settlement_daily_v4(camp).unwrap();
        assert_eq!(daily.people.living, 1);
        assert_eq!(daily.people.tiers[2], 1);
        assert_eq!(daily.supply_proposals, 2);
        assert!(w.tasks_v4().any(|t| t.settlement == camp
            && t.kind == TaskKindV4::Supply(Resource::Water)
            && t.state == TaskStateV4::Open));
        assert_eq!(w.settlement(camp).unwrap().stock(Resource::Water), 0);
        let planet = w.planet_v4().unwrap();
        assert!(planet.completed && planet.people.tiers == [1, 1, 1, 1, 1]);
        assert!(w.valid());
        let before = w.entities[&5].mind.cognition_steps();
        w.entities.get_mut(&5).unwrap().health = 45;
        w.advance(1, u32::MAX).unwrap();
        assert_eq!(w.simulation_tier_v4(5), Some(SimulationTier::S1));
        assert!(w.entities[&5].mind.cognition_steps() > before);
    }
    #[test]
    fn aggregate_phases_split_save_resume_and_exact_reconciliation() {
        let (mut one, _) = tiers_fixture();
        let mut parts = one.clone();
        one.advance(3, u32::MAX).unwrap();
        let mut p = parts.advance(3, 1).unwrap();
        let mut phases = BTreeSet::new();
        while p.pending_days > 0 {
            phases.insert(parts.aggregation_v4.as_ref().unwrap().phase as u8);
            let raw = parts.to_json().unwrap();
            parts = WorldV3::from_json(&raw).unwrap();
            p = parts.advance(0, 1).unwrap();
        }
        assert!(phases.len() >= 6);
        assert_eq!(parts.hash().unwrap(), one.hash().unwrap());
        let a = one.aggregation_v4.as_ref().unwrap();
        let planet = one.planet_v4().unwrap();
        assert!(planet.completed && planet.people.living as usize == one.living.len());
        let mut stock = [0u64; 6];
        for id in &one.living {
            for (i, v) in one.entities[id].inventory.iter().enumerate() {
                stock[i] += u64::from(*v);
            }
        }
        assert_eq!(planet.people.personal_stock, stock);
        for i in 0..6 {
            assert_eq!(
                a.start_gathered[i] + planet.people.gathered[i],
                one.gathered[i]
            );
            assert_eq!(
                a.start_consumed[i] + planet.people.consumed[i],
                one.consumed[i]
            );
        }
        assert_eq!(planet.modified_chunks as usize, one.chunks.len());
        let mut capacity = [0u64; 6];
        let mut available = [0u64; 6];
        for chunk in one.chunks.values() {
            let mut c = chunk.clone();
            c.refresh(one.seed, one.terrain_at(c.coord), one.day, one.renewal)
                .unwrap();
            for i in 0..6 {
                capacity[i] += c.original[i];
                available[i] += c.available[i];
            }
        }
        assert_eq!(planet.known_capacity, capacity);
        assert_eq!(planet.available, available);
        assert!(a.work_items > 0);
        let mut bad = one.clone();
        bad.advance(1, 1).unwrap();
        bad.aggregation_v4.as_mut().unwrap().phase = Phase::Idle;
        assert!(WorldV3::from_json(&bad.to_json().unwrap()).is_err());
    }
    #[test]
    fn genuinely_reduced_cognition_preserves_biological_days_and_ids() {
        let mut detailed = WorldV3::synthetic_region_v4(31, 20).unwrap();
        let mut coarse = detailed.clone();
        coarse
            .configure_interest_v4(InterestV4 {
                focus: Some(Position { x: 10000, y: 10000 }),
                detailed: 2,
                local: 10,
                settlement: 20,
                regional: 30,
            })
            .unwrap();
        detailed.advance(20, u32::MAX).unwrap();
        coarse.advance(20, u32::MAX).unwrap();
        let full: u64 = detailed
            .entities
            .values()
            .map(|e| u64::from(e.mind.cognition_steps()))
            .sum();
        let reduced: u64 = coarse
            .entities
            .values()
            .map(|e| u64::from(e.mind.cognition_steps()))
            .sum();
        assert!(reduced < full);
        assert_eq!(
            detailed.entities.keys().collect::<Vec<_>>(),
            coarse.entities.keys().collect::<Vec<_>>()
        );
        assert!(coarse
            .entities
            .values()
            .filter(|e| e.life == Life::Alive)
            .all(|e| e.last_update == 20));
        assert!(detailed.valid() && coarse.valid());
    }
}

#[cfg(test)]
mod integrity_tests {
    use super::*;
    #[test]
    fn forged_partial_reduction_is_not_authoritative() {
        let mut w = WorldV3::synthetic_region_v4(7, 8).unwrap();
        w.advance(1, 1).unwrap();
        let mut forged = w.clone();
        forged.aggregation_v4.as_mut().unwrap().phase = Phase::Residents;
        assert!(WorldV3::from_json(&forged.to_json().unwrap()).is_err());
        let mut forged = w.clone();
        forged.aggregation_v4.as_mut().unwrap().planet.completed = true;
        assert!(WorldV3::from_json(&forged.to_json().unwrap()).is_err());
        let mut forged = w.clone();
        forged
            .aggregation_v4
            .as_mut()
            .unwrap()
            .regions
            .values_mut()
            .next()
            .unwrap()
            .people
            .gathered[0] += 1;
        assert!(WorldV3::from_json(&forged.to_json().unwrap()).is_err());
        while w.aggregation_v4.as_ref().unwrap().phase != Phase::Residents
            || w.aggregation_v4.as_ref().unwrap().after.is_none()
        {
            w.advance(0, 1).unwrap();
        }
        assert!(WorldV3::from_json(&w.to_json().unwrap()).is_ok());
        let r = w
            .aggregation_v4
            .as_mut()
            .unwrap()
            .regions
            .values_mut()
            .find(|r| r.people.living > 0)
            .unwrap();
        r.people.personal_stock[0] += 1;
        assert!(WorldV3::from_json(&w.to_json().unwrap()).is_err());
    }
}
#[cfg(test)]
mod event_tests {
    use super::*;
    #[test]
    fn coalesced_category_counts_survive_reset_and_checkpoint() {
        let mut w = WorldV3::canonical_v4(7);
        let region = RegionCoord::from_position(Position::ORIGIN);
        w.advance(1, u32::MAX).unwrap();
        let before = w.event_counts_v4(Some(region)).unwrap();
        assert_eq!(before.iter().sum::<u64>(), 1);
        let mut copy = WorldV3::from_json(&w.to_json().unwrap()).unwrap();
        w.advance(1, u32::MAX).unwrap();
        let mut progress = copy.advance(1, 1).unwrap();
        while progress.pending_days > 0 {
            copy = WorldV3::from_json(&copy.to_json().unwrap()).unwrap();
            progress = copy.advance(0, 1).unwrap();
        }
        assert_eq!(w.hash().unwrap(), copy.hash().unwrap());
        let after = w.event_counts_v4(Some(region)).unwrap();
        assert_eq!(after.iter().sum::<u64>(), 2);
        assert!((0..4).all(|i| after[i] >= before[i]));
        let global = w.event_counts_v4(None).unwrap();
        assert!((0..4).all(|i| global[i] >= after[i]));
        let mut forged = w.clone();
        forged
            .aggregation_v4
            .as_mut()
            .unwrap()
            .regions
            .get_mut(&region.key())
            .unwrap()
            .event_counts[0] += 1;
        assert!(WorldV3::from_json(&forged.to_json().unwrap()).is_err());
        let mut forged = w.clone();
        forged.aggregation_v4.as_mut().unwrap().cumulative_events = [0; 4];
        assert!(WorldV3::from_json(&forged.to_json().unwrap()).is_err());
    }
}
