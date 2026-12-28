//! Bounded, individual knowledge and two working simulation-detail tiers.
//! Uses the legacy personality/emotion/history types unchanged. Spatial facts
//! complement the episodic History; they are not emitted globally.
use super::*;
use crate::mind::{Emotions, History, Kind, Personality};

const KNOWLEDGE_CAPACITY: usize = 24;
const LOCAL_COGNITION_PERIOD: u32 = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum LodTier {
    S0,
    S1,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LodConfig {
    pub focus: Option<Position>,
    pub detailed_radius_cells: u32,
}
impl LodConfig {
    fn valid(self) -> bool {
        self.detailed_radius_cells <= ROUTE_LIMIT as u32 && self.focus.is_none_or(Position::valid)
    }
    fn tier(self, p: Position) -> LodTier {
        if self
            .focus
            .is_none_or(|f| f.distance(p) <= self.detailed_radius_cells)
        {
            LodTier::S0
        } else {
            LodTier::S1
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum FactKind {
    Terrain(Terrain),
    Resource(Resource),
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KnowledgeFact {
    pub kind: FactKind,
    pub position: Position,
    pub confidence: u8,
    pub first_day: u32,
    pub last_day: u32,
    pub learned_from: Option<u64>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpatialMind {
    personality: Personality,
    emotions: Emotions,
    history: History,
    facts: Vec<KnowledgeFact>,
    skill: u8,
    last_contact: u32,
    cognition_steps: u32,
    lessons_received: u32,
    lod: LodTier,
    transitions: u32,
}
impl SpatialMind {
    pub(super) fn new(seed: u64, id: u64, canonical: bool) -> Self {
        // Reuse the exact legacy constructor for the five canonical founders.
        // Synthetic archetypes use a separate entity-keyed seed, never indexing an
        // array with a dynamic ID.
        let p = if canonical {
            Personality::seeded(seed, id as u32)
        } else {
            Personality::seeded(
                seed ^ mix(id ^ 0x8d19_4a7c_2c23_a61b),
                ((id - 1) % 5 + 1) as u32,
            )
        };
        let emotions = Emotions::initial(&p);
        Self {
            personality: p,
            emotions,
            history: History::default(),
            facts: Vec::new(),
            skill: 0,
            last_contact: 0,
            cognition_steps: 0,
            lessons_received: 0,
            lod: LodTier::S0,
            transitions: 0,
        }
    }
    pub fn personality(&self) -> &Personality {
        &self.personality
    }
    pub fn emotions(&self) -> &Emotions {
        &self.emotions
    }
    pub fn history(&self) -> &History {
        &self.history
    }
    pub fn knowledge(&self) -> &[KnowledgeFact] {
        &self.facts
    }
    pub(super) fn retained_buffer_usage(&self) -> (BufferUsage, BufferUsage) {
        (
            BufferUsage::of::<crate::mind::Memory>(
                self.history.entries.len(),
                self.history.entries.capacity(),
            ),
            BufferUsage::of::<KnowledgeFact>(self.facts.len(), self.facts.capacity()),
        )
    }
    pub(super) fn shrink_retained_buffers(&mut self) {
        self.history.entries.shrink_to_fit();
        self.facts.shrink_to_fit();
    }
    #[cfg(test)]
    pub(super) fn reserve_retained_test_buffers(&mut self) {
        self.history.entries.reserve(64);
        self.facts.reserve(64);
    }
    pub fn skill(&self) -> u8 {
        self.skill
    }
    pub fn detail(&self) -> LodTier {
        self.lod
    }
    pub fn transitions(&self) -> u32 {
        self.transitions
    }
    pub fn cognition_steps(&self) -> u32 {
        self.cognition_steps
    }
    pub fn lessons_received(&self) -> u32 {
        self.lessons_received
    }

    pub(super) fn react_vitals_v4(
        &mut self,
        actor: u64,
        day: u32,
        medical: HealthEffects,
        sheltered: bool,
    ) {
        if medical.hunger_damage > 0 || medical.thirst_damage > 0 {
            self.emotions.react(Kind::Empty, &self.personality);
        }
        if medical.exposure_damage > 0 || medical.new_injury > 0 || medical.new_illness > 0 {
            self.history
                .remember(actor as u32, day, Kind::Warning, None, 0);
            self.emotions.react(Kind::Warning, &self.personality);
        }
        if sheltered && medical.health_recovered > 0 {
            self.emotions.hope = self.emotions.hope.saturating_add(1).min(100);
        }
    }
    pub(super) fn react_goal_v4(&mut self, achieved: bool) {
        if achieved {
            self.emotions.confidence = self.emotions.confidence.saturating_add(2).min(100);
            self.emotions.happiness = self.emotions.happiness.saturating_add(1).min(100);
        } else {
            self.emotions.stress = self.emotions.stress.saturating_add(2).min(100);
            self.emotions.confidence = self.emotions.confidence.saturating_sub(1);
        }
    }
    pub(super) fn apply_predispositions_v5(&mut self, genome: [u8; 5]) {
        // Weak starting predispositions; experience remains authoritative.
        for (actual, inherited) in [
            &mut self.personality.curiosity,
            &mut self.personality.sociability,
            &mut self.personality.patience,
            &mut self.personality.sensitivity,
            &mut self.personality.risk_tolerance,
        ]
        .into_iter()
        .zip(genome)
        {
            *actual = ((3 * u16::from(*actual) + u16::from(inherited)) / 4) as u8;
        }
    }
    pub(super) fn react_abuse_v5(&mut self) {
        self.emotions.stress = self.emotions.stress.saturating_add(10).min(100);
        self.emotions.anger = self.emotions.anger.saturating_add(6).min(100);
        self.emotions.trust = self.emotions.trust.saturating_sub(5);
    }
    pub(super) fn practice_v4(&mut self) {
        self.skill = self.skill.saturating_add(1).min(100);
    }
    pub(super) fn adapt_cooperation_v4(&mut self, delta: i16) {
        self.personality.cooperation =
            (i16::from(self.personality.cooperation) + delta).clamp(0, 100) as u8;
    }
    pub(super) fn record_social_v4(
        &mut self,
        actor: u64,
        peer: u64,
        day: u32,
        kind: SocialOutcome,
    ) {
        self.last_contact = day;
        let event = match kind {
            SocialOutcome::Aid => Some(Kind::Aid),
            SocialOutcome::Refusal => Some(Kind::Rejected),
            _ => None,
        };
        if let Some(event) = event {
            self.history
                .remember(actor as u32, day, event, Some(peer as u32), 0);
            self.emotions.react(event, &self.personality);
        }
    }
    pub(super) fn record_loss_v4(&mut self, actor: u64, peer: u64, day: u32) {
        self.history
            .remember(actor as u32, day, Kind::Loss, Some(peer as u32), 0);
        self.emotions.react(Kind::Loss, &self.personality);
    }
    fn facts_match(a: &KnowledgeFact, b: &KnowledgeFact) -> bool {
        a.kind == b.kind && a.position == b.position
    }
    fn record(&mut self, fact: KnowledgeFact) -> bool {
        if let Some(old) = self.facts.iter_mut().find(|f| Self::facts_match(f, &fact)) {
            old.last_day = old.last_day.max(fact.last_day);
            if fact.confidence > old.confidence {
                old.confidence = fact.confidence;
                old.learned_from = fact.learned_from;
            }
            return false;
        }
        if self.facts.len() == KNOWLEDGE_CAPACITY {
            // Lowest confidence, then oldest information, then existing vector
            // order. Bounded tie-breaking independent of map insertion order.
            let Some((i, _)) = self
                .facts
                .iter()
                .enumerate()
                .min_by_key(|(i, f)| (f.confidence, f.last_day, *i))
            else {
                return false;
            };
            if self.facts[i].confidence > fact.confidence {
                return false;
            }
            self.facts.remove(i);
        }
        self.facts.push(fact);
        true
    }
    pub(super) fn observe_harvest(&mut self, id: u64, pos: Position, r: Resource, day: u32) {
        let new = self.record(KnowledgeFact {
            kind: FactKind::Resource(r),
            position: pos,
            confidence: 100,
            first_day: day,
            last_day: day,
            learned_from: None,
        });
        self.history.remember(
            id as u32,
            day,
            if new { Kind::Discovery } else { Kind::Harvest },
            None,
            r as u8,
        );
        self.emotions.react(Kind::Harvest, &self.personality);
        // Practice saturates intentionally at 100; no expensive training loop.
        if day.is_multiple_of(3) {
            self.skill = self.skill.saturating_add(1).min(100);
        }
    }
    pub(super) fn observe_survey_v8(&mut self, id: u64, pos: Position, r: Resource, day: u32) {
        if self.record(KnowledgeFact {
            kind: FactKind::Resource(r),
            position: pos,
            confidence: 80,
            first_day: day,
            last_day: day,
            learned_from: None,
        }) {
            self.history
                .remember(id as u32, day, Kind::Discovery, None, r as u8);
            self.emotions.react(Kind::Discovery, &self.personality);
        }
    }
    fn observe_terrain(&mut self, terrain: Terrain, pos: Position, id: u64, day: u32) {
        let c = pos.chunk();
        let anchor = Position {
            x: c.x * CHUNK_SIDE,
            y: c.y * CHUNK_SIDE,
        };
        if self.record(KnowledgeFact {
            kind: FactKind::Terrain(terrain),
            position: anchor,
            confidence: 100,
            first_day: day,
            last_day: day,
            learned_from: None,
        }) {
            self.history
                .remember(id as u32, day, Kind::Discovery, None, 7);
            self.emotions.react(Kind::Discovery, &self.personality);
        }
    }
    fn valid(&self, owner: u64, latest: u32, world: &WorldV3) -> bool {
        if !self.history.valid_for_owner(owner as u32, latest) {
            return false;
        }
        if self.skill > 100
            || self.facts.len() > KNOWLEDGE_CAPACITY
            || self.last_contact > latest
            || self.history.entries.len() > crate::mind::MEMORY_LIMIT
            || self.personality.inputs().into_iter().any(|v| v > 100)
            || self.emotions.inputs().into_iter().any(|v| v > 100)
        {
            return false;
        }
        for (i, f) in self.facts.iter().enumerate() {
            if !f.position.valid()
                || world.terrain_at(f.position.chunk()) == Terrain::Unmapped
                || f.confidence > 100
                || f.first_day > f.last_day
                || f.last_day > latest
                || f.learned_from
                    .is_some_and(|id| id == owner || !world.entities.contains_key(&id))
                || self.facts[..i].iter().any(|a| Self::facts_match(a, f))
            {
                return false;
            }
            if let FactKind::Terrain(t) = f.kind {
                if world.terrain_at(f.position.chunk()) != t {
                    return false;
                }
            }
        }
        self.history.entries.iter().all(|m| {
            (m.id >> 32) == owner
                && m.first <= m.last
                && m.last <= latest
                && m.confidence <= 100
                && m.other
                    .is_none_or(|id| world.entities.contains_key(&u64::from(id)))
        })
    }
}

#[derive(Default, Clone, Debug)]
pub(super) struct SpatialIndex {
    cells: BTreeMap<u64, BTreeSet<u64>>,
    regions: BTreeMap<u64, usize>,
    settlement_positions: BTreeMap<u64, u64>,
    region_settlements: BTreeMap<u64, BTreeSet<u64>>,
}
fn cell_key(p: Position) -> u64 {
    (u64::from(p.x as u32) << 32) | u64::from(p.y as u32)
}
impl SpatialIndex {
    pub(super) fn add(&mut self, id: u64, p: Position) {
        if self.cells.entry(cell_key(p)).or_default().insert(id) {
            *self
                .regions
                .entry(RegionCoord::from_position(p).key())
                .or_default() += 1;
        }
    }
    pub(super) fn remove(&mut self, id: u64, p: Position) {
        let key = cell_key(p);
        if let Some(ids) = self.cells.get_mut(&key) {
            if ids.remove(&id) {
                let key = RegionCoord::from_position(p).key();
                if let Some(n) = self.regions.get_mut(&key) {
                    *n -= 1;
                    if *n == 0 {
                        self.regions.remove(&key);
                    }
                }
            }
            if ids.is_empty() {
                self.cells.remove(&key);
            }
        }
    }
    pub(super) fn relocate(&mut self, id: u64, old: Position, new: Position) {
        if old != new {
            self.remove(id, old);
            self.add(id, new);
        }
    }
    pub(super) fn region_population(&self, c: RegionCoord) -> usize {
        self.regions.get(&c.key()).copied().unwrap_or(0)
    }
    pub(super) fn settlements_in_region(&self, c: RegionCoord) -> Vec<u64> {
        self.region_settlements
            .get(&c.key())
            .map_or_else(Vec::new, |ids| ids.iter().copied().collect())
    }
    pub(super) fn settlement_at(&self, p: Position) -> Option<u64> {
        self.settlement_positions.get(&cell_key(p)).copied()
    }
    pub(super) fn add_settlement(&mut self, id: u64, p: Position) {
        self.settlement_positions.insert(cell_key(p), id);
        self.region_settlements
            .entry(RegionCoord::from_position(p).key())
            .or_default()
            .insert(id);
    }
    pub(super) fn family_candidates(&self, p: Position, actor: u64, pivot: u64) -> Vec<u64> {
        let Some(ids) = self.cells.get(&cell_key(p)) else {
            return Vec::new();
        };
        ids.range(pivot..)
            .chain(ids.range(..pivot))
            .copied()
            .filter(|id| *id != actor)
            .take(8)
            .collect()
    }
    pub(super) fn neighbor(&self, p: Position, id: u64) -> Option<u64> {
        let ids = self.cells.get(&cell_key(p))?;
        ids.range((Excluded(id), Unbounded))
            .next()
            .copied()
            .or_else(|| ids.iter().next().copied().filter(|i| *i != id))
    }
}

impl WorldV3 {
    /// Occupied tiles only. No per-resident profile or empty terrain traversal.
    pub(crate) fn occupied_tiles(&self) -> impl Iterator<Item = (Position, u32)> + '_ {
        self.spatial_index.cells.iter().map(|(&key, ids)| {
            (
                Position {
                    x: (key >> 32) as i32,
                    y: key as u32 as i32,
                },
                ids.len() as u32,
            )
        })
    }
    pub(crate) fn settlement_tiles(&self) -> impl Iterator<Item = Position> + '_ {
        self.settlements.values().map(|s| s.position())
    }
    pub(crate) fn require_idle_view(&self) -> Result<(), V3Error> {
        self.ensure_boundary()?;
        if self.pending_days != 0 {
            return Err(V3Error::Busy);
        }
        Ok(())
    }
    /// Read a completed-day rectangle in row-major order, plot before residents.
    /// The continuation key encodes the next tile and minimum record ID.
    /// Record IDs are bounded by MAX_SYNTHETIC_RECORDS_V10 and fit in 32 bits.
    pub(crate) fn visible_records(
        &self,
        origin: Position,
        width: u32,
        height: u32,
        start: u64,
    ) -> Result<impl Iterator<Item = (u64, Position, Option<&Entity>)> + '_, V3Error> {
        self.require_idle_view()?;
        if !origin.valid()
            || !(1..=64).contains(&width)
            || !(1..=64).contains(&height)
            || !(Position {
                x: origin.x + width as i32 - 1,
                y: origin.y + height as i32 - 1,
            })
            .valid()
            || start >> 32 >= u64::from(width * height)
            || start as u32 > MAX_SYNTHETIC_RECORDS_V10 as u32 + 1
        {
            return Err(V3Error::Invalid);
        }
        let first = (start >> 32) as u32;
        Ok((first..width * height).flat_map(move |tile| {
            let pos = Position {
                x: origin.x + (tile % width) as i32,
                y: origin.y + (tile / width) as i32,
            };
            let min = if tile == first {
                start as u32 as u64
            } else {
                0
            };
            let base = u64::from(tile) << 32;
            let terrain = (min == 0 && self.plot(pos).is_some()).then_some((base, pos, None));
            let living = self
                .spatial_index
                .cells
                .get(&cell_key(pos))
                .into_iter()
                .flat_map(move |ids| ids.range(min..))
                .map(move |&id| (base | id, pos, Some(&self.entities[&id])));
            terrain.into_iter().chain(living)
        }))
    }
    pub fn lod_config(&self) -> LodConfig {
        self.lod_config
    }
    /// Changes simulation interest, not camera/render state. Takes effect when
    /// each actor reaches its next deterministic scheduled day.
    pub fn configure_lod(&mut self, config: LodConfig) -> Result<(), V3Error> {
        self.ensure_boundary()?;
        if !config.valid() {
            return Err(V3Error::Invalid);
        }
        self.lod_config = config;
        Ok(())
    }
    pub fn tier_counts(&self) -> (usize, usize) {
        let detailed = self
            .living
            .iter()
            .filter(|id| self.entities[*id].mind.lod == LodTier::S0)
            .count();
        (detailed, self.living.len() - detailed)
    }

    pub(super) fn rebuild_spatial_index(&mut self) {
        self.spatial_index = SpatialIndex::default();
        for &id in &self.living {
            if let Some(e) = self.entities.get(&id) {
                self.spatial_index.add(id, e.position);
            }
        }
        for s in self.settlements.values() {
            self.spatial_index.add_settlement(s.id(), s.position());
        }
    }

    /// Debug/test query only; no full population scan in actor decisions.
    pub fn local_neighbor(&self, actor: u64) -> Option<u64> {
        let e = self.entities.get(&actor)?;
        if e.life != Life::Alive {
            return None;
        }
        self.spatial_index.neighbor(e.position, actor)
    }

    fn teach_one(&mut self, teacher: u64, student: u64, day: u32) {
        let a = &self.entities[&teacher];
        let b = &self.entities[&student];
        if a.position != b.position
            || a.life != Life::Alive
            || b.life != Life::Alive
            || u16::from(a.mind.personality.cooperation)
                + self.culture_bonus_v7(teacher, PracticeV7::Teaching)
                < 40
            || a.mind.emotions.stress > 85
        {
            return;
        }
        let fact = a
            .mind
            .facts
            .iter()
            .find(|f| {
                f.confidence >= 70 && !b.mind.facts.iter().any(|g| SpatialMind::facts_match(f, g))
            })
            .cloned();
        let skill = a.mind.skill;
        if fact.is_none() && skill <= b.mind.skill {
            return;
        }
        let mut accepted = false;
        let b = self.entities.get_mut(&student).expect("live student");
        if let Some(mut lesson) = fact {
            lesson.first_day = day;
            lesson.last_day = day;
            lesson.confidence = lesson.confidence.saturating_sub(20);
            lesson.learned_from = Some(teacher);
            accepted = b.mind.record(lesson);
        }
        if skill > b.mind.skill {
            b.mind.skill += 1;
            accepted = true;
        }
        if accepted {
            b.mind
                .history
                .remember(student as u32, day, Kind::Lesson, Some(teacher as u32), 0);
            b.mind.emotions.react(Kind::Lesson, &b.mind.personality);
            b.mind.last_contact = day;
            b.mind.lessons_received += 1;
            let a = self.entities.get_mut(&teacher).expect("live teacher");
            a.mind.last_contact = day;
            self.social_event_v4(teacher, student, day, SocialOutcome::Lesson);
            self.social_event_v4(student, teacher, day, SocialOutcome::Lesson);
        }
    }

    /// Young people learn/observe but never receive adult goal, romance or labor
    /// decisions. Existing health and emotional time still update every day.
    pub(super) fn child_cognition_v5(&mut self, actor: u64, day: u32, missing: Option<Resource>) {
        let (tier, due) = self
            .cognition_schedule_v4(actor, day, missing)
            .expect("v5 has v4 scheduling");
        let guardians = self.human_profile_v5(actor).unwrap().guardians.clone();
        let e = self.entities.get_mut(&actor).unwrap();
        let legacy = if tier == SimulationTier::S0 {
            LodTier::S0
        } else {
            LodTier::S1
        };
        if e.mind.lod != legacy {
            e.mind.lod = legacy;
            e.mind.transitions += 1;
        }
        e.mind.history.decay();
        e.mind
            .emotions
            .morning(&e.mind.personality, missing.is_some(), guardians.is_empty());
        if due {
            e.mind.cognition_steps += 1;
            e.mind.observe_terrain(
                local_terrain_v1::terrain_from(
                    self.seed,
                    self.local_terrain_v1.as_ref(),
                    e.position.chunk(),
                ),
                e.position,
                actor,
                day,
            );
            let pos = e.position;
            if let Some(g) = guardians.into_iter().find(|&g| {
                self.entities[&g].life == Life::Alive && self.entities[&g].position == pos
            }) {
                self.teach_one(g, actor, day);
            }
        }
    }
    /// Reduced-frequency cognition never skips baseline survival or movement.
    /// S0 computes facts/teaching/goal planning daily; S1 on every fourth day
    /// offset by stable ID; promotion forces a full update immediately.
    pub(super) fn cognition_step(&mut self, actor: u64, day: u32, missing: Option<Resource>) {
        let v4_schedule = self.cognition_schedule_v4(actor, day, missing);
        let tier = v4_schedule.map_or_else(
            || self.lod_config.tier(self.entities[&actor].position),
            |(tier, _)| {
                if tier == SimulationTier::S0 {
                    LodTier::S0
                } else {
                    LodTier::S1
                }
            },
        );
        let (due, pos, needs_plan) = {
            let e = self.entities.get_mut(&actor).expect("live actor");
            let changed = e.mind.lod != tier;
            if changed {
                e.mind.lod = tier;
                e.mind.transitions += 1;
            }
            let due = v4_schedule.map_or_else(
                || {
                    changed
                        || tier == LodTier::S0
                        || (u64::from(day) + actor)
                            .is_multiple_of(u64::from(LOCAL_COGNITION_PERIOD))
                },
                |(_, due)| due,
            );
            // Baseline emotional time remains daily at both tiers; only expensive
            // discovery/teaching/goal search is reduced.
            e.mind.history.decay();
            e.mind.emotions.morning(
                &e.mind.personality,
                missing.is_some(),
                day.saturating_sub(e.mind.last_contact) > 2,
            );
            if due {
                e.mind.cognition_steps += 1;
                e.mind.observe_terrain(
                    local_terrain_v1::terrain_from(
                        self.seed,
                        self.local_terrain_v1.as_ref(),
                        e.position.chunk(),
                    ),
                    e.position,
                    actor,
                    day,
                );
            }
            (
                due,
                e.position,
                e.destination.is_none() && missing.is_some(),
            )
        };
        if !due {
            return;
        }
        let peer = self.spatial_index.neighbor(pos, actor);
        if let Some(peer) = peer {
            self.teach_one(actor, peer, day);
            if self.cognition_v4 {
                self.social_event_v4(actor, peer, day, SocialOutcome::Observed);
                self.remember_cargo_contact_v10(actor, peer, day);
                self.remember_task_demand_v18(actor, peer, day);
            }
        }
        if self.cognition_v4 {
            self.cognitive_v4(actor, day, missing, peer);
            return;
        }
        if self.return_to_safety(actor, day) {
            return;
        }
        // Scarcity gives spatial knowledge practical value. Attempt only one
        // bounded known route; if unavailable, explore one valid neighboring cell.
        if needs_plan {
            let r = missing.expect("checked shortage");
            let target = self.entities[&actor]
                .mind
                .facts
                .iter()
                .filter(|f| {
                    f.kind == FactKind::Resource(r)
                        && f.confidence >= 55
                        && f.position != pos
                        && pos.distance(f.position) <= ROUTE_LIMIT as u32
                })
                .min_by_key(|f| (pos.distance(f.position), u8::MAX - f.confidence, f.position))
                .map(|f| f.position);
            let path = target
                .and_then(|p| self.route(pos, p).ok())
                .filter(|p| !p.is_empty())
                .or_else(|| {
                    let candidates = pos.neighbors();
                    let start = (mix(self.seed ^ actor ^ u64::from(day)) % 4) as usize;
                    (0..4)
                        .map(|k| candidates[(start + k) % 4])
                        .find(|&p| p.valid() && self.terrain_at(p.chunk()).travel_cost().is_some())
                        .map(|p| VecDeque::from([p]))
                });
            if let Some(route) = path {
                let e = self.entities.get_mut(&actor).expect("live actor");
                e.destination = route.back().copied();
                e.route = route;
            }
        }
    }

    pub(super) fn valid_cognition(&self, latest: u32) -> bool {
        self.lod_config.valid()
            && self
                .entities
                .values()
                .all(|e| e.mind.valid(e.id, latest, self))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn visible_pages_match_living_entities_across_save_and_movement() {
        let mut w = WorldV3::synthetic_region_v20(29, 150).unwrap();
        let pos = Position { x: -5, y: -5 };
        w.add_plot(pos, 6, Some(1)).unwrap();
        w.advance(3, 1).unwrap();
        assert!(matches!(
            w.visible_records(pos, 10, 10, 0),
            Err(V3Error::Busy)
        ));
        w.advance(0, 10000).unwrap();
        let w = WorldV3::from_compact_v20(&w.to_compact_v20().unwrap()).unwrap();
        let before = w.hash().unwrap();
        let mut expected = vec![(pos, 0)];
        for e in w.entities().filter(|e| e.life() == Life::Alive) {
            let p = e.position();
            if (-5..5).contains(&p.x) && (-5..5).contains(&p.y) {
                expected.push((p, e.id()));
            }
        }
        expected.sort_by_key(|(p, id)| (p.y, p.x, *id));
        let mut actual = Vec::new();
        let mut cursor = 0;
        loop {
            let old = cursor;
            for (k, p, e) in w.visible_records(pos, 10, 10, cursor).unwrap().take(3) {
                actual.push((p, e.map_or(0, Entity::id)));
                cursor = k + 1;
            }
            if old == cursor {
                break;
            }
        }
        assert_eq!(actual, expected);
        assert_eq!(before, w.hash().unwrap());
        assert!(w.visible_records(pos, 65, 1, 0).is_err());
        assert!(w.visible_records(pos, 1, 1, 1 << 32).is_err());
        assert!(w
            .visible_records(
                Position {
                    x: WORLD_LIMIT - 1,
                    y: 0
                },
                2,
                1,
                0
            )
            .is_err());
    }
    #[test]
    fn only_local_teaching_and_individual_facts() {
        let mut w = WorldV3::canonical(7);
        w.gather(2, Resource::Medicine, 1).unwrap();
        assert!(w.entities[&2]
            .mind
            .facts
            .iter()
            .any(|f| f.kind == FactKind::Resource(Resource::Medicine)));
        assert!(!w.entities[&3]
            .mind
            .facts
            .iter()
            .any(|f| f.kind == FactKind::Resource(Resource::Medicine)));
        w.advance(1, u32::MAX).unwrap();
        assert!(
            w.entities[&3]
                .mind
                .facts
                .iter()
                .any(|f| f.kind == FactKind::Resource(Resource::Medicine)
                    && f.learned_from == Some(2))
        );
        assert!(w.entities[&3].mind.lessons_received > 0);
        let copy = WorldV3::from_json(&w.to_json().unwrap()).unwrap();
        assert_eq!(copy.hash().unwrap(), w.hash().unwrap());
        assert_eq!(copy.local_neighbor(2), Some(3));
    }
    #[test]
    fn lod_is_real_and_preserves_ids_and_survival_time() {
        let mut detailed = WorldV3::canonical(7);
        let mut low = detailed.clone();
        low.configure_lod(LodConfig {
            focus: Some(Position { x: 100, y: 100 }),
            detailed_radius_cells: 0,
        })
        .unwrap();
        detailed.advance(8, u32::MAX).unwrap();
        low.advance(8, u32::MAX).unwrap();
        assert_eq!(low.tier_counts(), (0, 5));
        assert_eq!(detailed.tier_counts(), (5, 0));
        assert_eq!(low.get_living_humans(), detailed.get_living_humans());
        assert!(low.entities[&1].mind.cognition_steps < detailed.entities[&1].mind.cognition_steps);
        assert_eq!(
            low.entities[&1].last_update,
            detailed.entities[&1].last_update
        );
        low.configure_lod(LodConfig {
            focus: Some(Position::ORIGIN),
            detailed_radius_cells: 2,
        })
        .unwrap();
        low.advance(1, u32::MAX).unwrap();
        assert_eq!(low.tier_counts(), (5, 0));
        assert_eq!(low.entities[&1].mind.transitions, 2);
        assert!(low.valid());
    }
}
