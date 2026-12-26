//! Sparse region addressing, bounded derived local-route cache, and voluntary
//! multi-leg travel. Region and path caches are never authoritative save state.
use super::*;
pub const REGION_CELLS: i32 = CHUNK_SIDE * 8;
const CACHE_ROUTES: usize = 128;
const CHUNK_PATH_NODES: usize = 2048;
const MAX_LEGS: usize = 64;
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RegionCoord {
    pub x: i32,
    pub y: i32,
}
impl RegionCoord {
    pub fn from_position(p: Position) -> Self {
        Self {
            x: p.x.div_euclid(REGION_CELLS),
            y: p.y.div_euclid(REGION_CELLS),
        }
    }
    pub fn key(self) -> u64 {
        (u64::from(self.x as u32) << 32) | u64::from(self.y as u32)
    }
    pub fn from_key(k: u64) -> Self {
        Self {
            x: (k >> 32) as u32 as i32,
            y: k as u32 as i32,
        }
    }
}
type Route = Result<VecDeque<Position>, V3Error>;
#[derive(Clone, Debug, Default)]
pub(super) struct RouteCache {
    entries: BTreeMap<(Position, Position), Route>,
    order: VecDeque<(Position, Position)>,
}
impl RouteCache {
    pub(super) fn get(&self, a: Position, b: Position) -> Option<Route> {
        self.entries.get(&(a, b)).cloned()
    }
    pub(super) fn insert(&mut self, a: Position, b: Position, r: Route) {
        if self.entries.contains_key(&(a, b)) {
            return;
        }
        if self.entries.len() == CACHE_ROUTES {
            if let Some(k) = self.order.pop_front() {
                self.entries.remove(&k);
            }
        }
        self.order.push_back((a, b));
        self.entries.insert((a, b), r);
    }
    pub(super) fn len(&self) -> usize {
        self.entries.len()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum MigrationReply {
    Accepted,
    RefusedHealth,
    RefusedPreference,
    RefusedNoRoute,
    RefusedExisting,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum MigrationStatus {
    Travelling,
    Arrived,
    Abandoned,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MigrationOffer {
    pub day: u32,
    pub destination: u64,
    pub reply: MigrationReply,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MigrationV4 {
    pub from: Option<u64>,
    pub destination: u64,
    pub target: Position,
    pub start_day: u32,
    pub last_day: u32,
    pub status: MigrationStatus,
    pub stalled_days: u8,
    pub remaining: VecDeque<Position>,
    pub traversed: u16,
    pub finished_day: Option<u32>,
}
fn chunk_distance(a: ChunkCoord, b: ChunkCoord) -> u32 {
    a.x.abs_diff(b.x) + a.y.abs_diff(b.y)
}
fn center(c: ChunkCoord) -> Position {
    Position {
        x: c.x * CHUNK_SIDE + CHUNK_SIDE / 2,
        y: c.y * CHUNK_SIDE + CHUNK_SIDE / 2,
    }
}
fn chunk_neighbors(c: ChunkCoord) -> [ChunkCoord; 4] {
    [
        ChunkCoord { x: c.x + 1, y: c.y },
        ChunkCoord { x: c.x, y: c.y + 1 },
        ChunkCoord { x: c.x - 1, y: c.y },
        ChunkCoord { x: c.x, y: c.y - 1 },
    ]
}
impl WorldV3 {
    pub fn route_cache_size(&self) -> usize {
        self.route_cache.borrow().len()
    }
    pub fn clear_route_cache(&mut self) {
        self.route_cache = Default::default();
    }
    pub fn regional_population(&self, c: RegionCoord) -> usize {
        self.spatial_index.region_population(c)
    }
    pub fn settlements_in_region(&self, c: RegionCoord) -> Vec<u64> {
        self.spatial_index.settlements_in_region(c)
    }
    pub(super) fn hierarchical_route_v4(
        &self,
        start: Position,
        end: Position,
    ) -> Result<VecDeque<Position>, V3Error> {
        if !start.valid() || !end.valid() {
            return Err(V3Error::NoRoute);
        }
        let a = start.chunk();
        let b = end.chunk();
        if chunk_distance(a, b) > MAX_LEGS as u32
            || terrain_for(self.seed, b).travel_cost().is_none()
        {
            return Err(V3Error::NoRoute);
        }
        if a == b {
            return Ok(VecDeque::from([end]));
        }
        let mut queue = BTreeSet::from([(chunk_distance(a, b), 0u32, a)]);
        let mut prev = BTreeMap::new();
        let mut costs = BTreeMap::from([(a, 0u32)]);
        let mut expanded = 0;
        while let Some((_, cost, c)) = queue.pop_first() {
            if costs.get(&c).copied() != Some(cost) {
                continue;
            }
            if c == b {
                let mut out = VecDeque::new();
                let mut cur = b;
                while cur != a {
                    if out.len() >= MAX_LEGS {
                        return Err(V3Error::NoRoute);
                    }
                    out.push_front(center(cur));
                    cur = *prev.get(&cur).ok_or(V3Error::NoRoute)?;
                }
                // Replace final center with real settlement cell, still within
                // one adjacent chunk; split leg if local cost budget would fail.
                if out.back().copied() != Some(end) {
                    out.push_back(end);
                }
                return Ok(out);
            }
            expanded += 1;
            if expanded >= CHUNK_PATH_NODES {
                break;
            }
            for n in chunk_neighbors(c) {
                if !n.valid() || chunk_distance(a, n) > MAX_LEGS as u32 {
                    continue;
                }
                let Some(travel) = terrain_for(self.seed, n).travel_cost() else {
                    continue;
                };
                let nc = cost + u32::from(travel);
                if costs.get(&n).is_none_or(|old| nc < *old) {
                    costs.insert(n, nc);
                    prev.insert(n, c);
                    queue.insert((nc + chunk_distance(n, b), nc, n));
                }
            }
        }
        Err(V3Error::NoRoute)
    }
    pub fn migration_v4(&self, actor: u64) -> Option<&MigrationV4> {
        self.entities
            .get(&actor)?
            .cognition_v4()?
            .migration
            .as_ref()
    }
    pub fn last_migration_offer_v4(&self, actor: u64) -> Option<MigrationOffer> {
        self.entities.get(&actor)?.cognition_v4()?.migration_offer
    }
    pub(super) fn migrating_v4(&self, actor: u64) -> bool {
        self.migration_v4(actor)
            .is_some_and(|m| m.status == MigrationStatus::Travelling)
    }
    pub fn offer_migration_v4(
        &mut self,
        actor: u64,
        destination: u64,
    ) -> Result<MigrationReply, V3Error> {
        self.ensure_boundary()?;
        self.offer_migration_at_v4(actor, destination, self.day)
    }
    fn offer_migration_at_v4(
        &mut self,
        actor: u64,
        destination: u64,
        day: u32,
    ) -> Result<MigrationReply, V3Error> {
        if !self.cognition_v4 {
            return Err(V3Error::Invalid);
        }
        let e = self.entities.get(&actor).ok_or(V3Error::Invalid)?;
        if e.life != Life::Alive || e.species != SpeciesId::Human || self.minor_v5(actor) {
            return Err(V3Error::Invalid);
        }
        let target = self
            .settlements
            .get(&destination)
            .ok_or(V3Error::Invalid)?
            .position();
        let from = self.memberships.get(&actor).copied();
        if from == Some(destination) {
            return Err(V3Error::Invalid);
        }
        let mut route = None;
        let reply = if self.migrating_v4(actor)
            || self.expedition_active_v8(actor)
            || self.cargo_active_v10(actor)
        {
            MigrationReply::RefusedExisting
        } else if e.health < 50
            || e.fatigue >= 80
            || e.medical.injury() >= 50
            || e.medical.illness() >= 50
        {
            MigrationReply::RefusedHealth
        } else {
            let p = e.mind.personality();
            let motivation = (u16::from(p.curiosity)
                + u16::from(p.independence)
                + u16::from(p.adaptability)
                + u16::from(p.courage))
                / 4;
            let pressure = u16::from(e.hunger.min(5) + e.thirst.min(5)) * 4;
            let distance_penalty = (e.position.distance(target) / 64).min(30) as u16;
            let threshold =
                (motivation + pressure + self.treaty_migration_bonus_v7(from, destination, day))
                    .saturating_sub(distance_penalty)
                    .clamp(5, 95);
            let roll = mix(self.seed
                ^ actor.rotate_left(21)
                ^ destination.rotate_left(7)
                ^ u64::from(day))
                % 100;
            if roll >= u64::from(threshold) {
                MigrationReply::RefusedPreference
            } else {
                match self.hierarchical_route_v4(e.position, target) {
                    Ok(p) => {
                        route = Some(p);
                        MigrationReply::Accepted
                    }
                    Err(V3Error::NoRoute) => MigrationReply::RefusedNoRoute,
                    Err(x) => return Err(x),
                }
            }
        };
        if let Some(remaining) = route {
            // Leave old membership and worker lease only after valid whole chunk
            // route and actor acceptance. Inventory remains individually owned.
            self.remove_membership(actor);
            let e = self.entities.get_mut(&actor).unwrap();
            e.route.clear();
            e.destination = None;
            e.cognition_v4.as_mut().unwrap().migration = Some(MigrationV4 {
                from,
                destination,
                target,
                start_day: day,
                last_day: day,
                status: MigrationStatus::Travelling,
                stalled_days: 0,
                remaining,
                traversed: 0,
                finished_day: None,
            });
        }
        self.entities
            .get_mut(&actor)
            .unwrap()
            .cognition_v4
            .as_mut()
            .unwrap()
            .migration_offer = Some(MigrationOffer {
            day,
            destination,
            reply,
        });
        Ok(reply)
    }
    /// Actual sight of a settlement records knowledge; remote unknown sites are
    /// never provided as omniscient autonomous migration candidates.
    pub(super) fn discover_settlement_v4(&mut self, actor: u64) {
        if !self.cognition_v4 {
            return;
        }
        let e = &self.entities[&actor];
        let Some(id) = self.spatial_index.settlement_at(e.position) else {
            return;
        };
        let c = self
            .entities
            .get_mut(&actor)
            .unwrap()
            .cognition_v4
            .as_mut()
            .unwrap();
        if !c.known_settlements.contains(&id) {
            if c.known_settlements.len() == 8 {
                c.known_settlements.remove(0);
            }
            c.known_settlements.push(id);
        }
    }
    /// Once a week a dissatisfied, alive member may choose a previously visited
    /// viable settlement with actual stock, using the same voluntary offer path.
    pub(super) fn consider_autonomous_migration_v4(&mut self, actor: u64, day: u32) {
        if !self.cognition_v4
            || !(u64::from(day) + actor).is_multiple_of(7)
            || self.migrating_v4(actor)
            || self.expedition_active_v8(actor)
            || self.cargo_active_v10(actor)
        {
            return;
        }
        let Some(&current) = self.memberships.get(&actor) else {
            return;
        };
        let e = &self.entities[&actor];
        if e.hunger < 2 && e.thirst < 2 {
            return;
        }
        let Some(c) = e.cognition_v4() else {
            return;
        };
        let r = if e.thirst >= e.hunger {
            Resource::Water
        } else {
            Resource::Food
        };
        let target = c
            .known_settlements
            .iter()
            .filter(|id| **id != current)
            .filter_map(|id| self.settlements.get(id))
            .filter(|s| {
                s.stock(r) >= 3
                    && s.position().distance(e.position) <= MAX_LEGS as u32 * CHUNK_SIDE as u32
            })
            .min_by_key(|s| (s.position().distance(e.position), s.id()))
            .map(Settlement::id);
        if let Some(target) = target {
            let _ = self.offer_migration_at_v4(actor, target, day);
        }
    }
    pub(super) fn prepare_migration_v4(&mut self, actor: u64, day: u32) {
        if !self.migrating_v4(actor) {
            return;
        }
        let e = &self.entities[&actor];
        if e.health < 45 || e.fatigue >= 80 || e.hunger > 0 || e.thirst > 0 {
            return;
        }
        let pos = e.position;
        let next = self.migration_v4(actor).unwrap().remaining.front().copied();
        let Some(next) = next else {
            return;
        };
        if e.destination == Some(next) || pos == next {
            return;
        }
        // Each adjacent chunk leg is planned through regular weighted cell A*.
        if let Ok(path) = self.route(pos, next) {
            let e = self.entities.get_mut(&actor).unwrap();
            e.destination = path.back().copied();
            e.route = path;
            e.cognition_v4
                .as_mut()
                .unwrap()
                .migration
                .as_mut()
                .unwrap()
                .last_day = day;
        }
    }
    pub(super) fn advance_migration_v4(
        &mut self,
        actor: u64,
        day: u32,
        old: Position,
    ) -> Result<(), V3Error> {
        if !self.migrating_v4(actor) {
            return Ok(());
        }
        let e = self.entities.get_mut(&actor).unwrap();
        let pos = e.position;
        let m = e.cognition_v4.as_mut().unwrap().migration.as_mut().unwrap();
        let Some(next) = m.remaining.front().copied() else {
            return Err(V3Error::BadSave);
        };
        m.last_day = day;
        if pos == next {
            m.remaining.pop_front();
            m.traversed = m.traversed.saturating_add(1);
            m.stalled_days = 0;
        } else if pos.distance(next) < old.distance(next) {
            m.stalled_days = 0;
        } else {
            m.stalled_days = m.stalled_days.saturating_add(1).min(20);
        }
        if m.remaining.is_empty() {
            if pos != m.target {
                return Err(V3Error::BadSave);
            }
            let destination = m.destination;
            m.status = MigrationStatus::Arrived;
            m.finished_day = Some(day);
            self.admit_migrant_v4(actor, destination)?;
        } else if m.stalled_days == 20 {
            m.status = MigrationStatus::Abandoned;
            m.finished_day = Some(day);
            e.route.clear();
            e.destination = None;
        }
        Ok(())
    }
    pub(super) fn end_migration_v4(&mut self, actor: u64, day: u32) {
        if !self.migrating_v4(actor) {
            return;
        }
        let e = self.entities.get_mut(&actor).unwrap();
        let m = e.cognition_v4.as_mut().unwrap().migration.as_mut().unwrap();
        m.status = MigrationStatus::Abandoned;
        m.last_day = day;
        m.finished_day = Some(day);
    }
    pub(super) fn validate_migration_v4(&self, actor: u64, latest: u32) -> bool {
        let Some(e) = self.entities.get(&actor) else {
            return false;
        };
        let Some(c) = e.cognition_v4() else {
            return !self.cognition_v4;
        };
        if c.known_settlements.len() > 8
            || c.known_settlements.iter().enumerate().any(|(i, id)| {
                !self.settlements.contains_key(id) || c.known_settlements[..i].contains(id)
            })
        {
            return false;
        }
        if c.migration_offer
            .is_some_and(|o| o.day > latest || !self.settlements.contains_key(&o.destination))
        {
            return false;
        }
        c.migration.as_ref().is_none_or(|m| {
            if !self
                .settlements
                .get(&m.destination)
                .is_some_and(|s| s.position() == m.target)
                || m.from
                    .is_some_and(|id| id == m.destination || !self.settlements.contains_key(&id))
                || m.start_day > m.last_day
                || m.last_day > latest
                || m.stalled_days > 20
                || m.traversed as usize + m.remaining.len() > MAX_LEGS + 1
            {
                return false;
            }
            if m.remaining
                .iter()
                .any(|p| !p.valid() || terrain_for(self.seed, p.chunk()).travel_cost().is_none())
                || m.remaining.back().is_some_and(|p| *p != m.target)
                || m.remaining
                    .iter()
                    .zip(m.remaining.iter().skip(1))
                    .any(|(a, b)| chunk_distance(a.chunk(), b.chunk()) > 1)
            {
                return false;
            }
            match m.status {
                MigrationStatus::Travelling => {
                    e.life == Life::Alive
                        && m.finished_day.is_none()
                        && !m.remaining.is_empty()
                        && !self.memberships.contains_key(&actor)
                }
                MigrationStatus::Arrived => {
                    m.remaining.is_empty() && m.finished_day == Some(m.last_day)
                }
                MigrationStatus::Abandoned => m.finished_day == Some(m.last_day),
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn region_indexes_follow_relocation_retirement_and_reload() {
        let mut w = WorldV3::synthetic_region_v4(7, 3).unwrap();
        let original = RegionCoord::from_position(Position::ORIGIN);
        let camp = w.establish_settlement(1, "Camp").unwrap();
        assert_eq!(w.regional_population(original), 3);
        assert_eq!(w.settlements_in_region(original), vec![camp]);
        let mut distant = None;
        for x in [-288, 288, -320, 320] {
            let p = Position { x, y: 0 };
            if terrain_for(w.seed, p.chunk()).travel_cost().is_some() {
                distant = Some(p);
                break;
            }
        }
        let p = distant.expect("passable remote fixture");
        let id = w.spawn_synthetic(SpeciesId::Human, 23, p).unwrap();
        let region = RegionCoord::from_position(p);
        assert_eq!(w.regional_population(region), 1);
        let remote = w.establish_settlement(id, "Remote").unwrap();
        assert_eq!(w.settlements_in_region(region), vec![remote]);
        let copy = WorldV3::from_json(&w.to_json().unwrap()).unwrap();
        assert_eq!(copy.regional_population(region), 1);
        assert_eq!(copy.settlements_in_region(region), vec![remote]);
        w.retire_synthetic(id).unwrap();
        assert_eq!(w.regional_population(region), 0);
    }
    #[test]
    fn cache_is_bounded_derived_and_replay_neutral() {
        let mut w = WorldV3::canonical_v4(7);
        let before = w.hash().unwrap();
        for i in 0..180 {
            let p = Position {
                x: i % 32,
                y: i / 32,
            };
            let a = w.route(Position::ORIGIN, p);
            let b = w.compute_route(Position::ORIGIN, p);
            assert_eq!(a, b);
        }
        assert_eq!(w.route_cache_size(), CACHE_ROUTES);
        assert_eq!(w.hash().unwrap(), before);
        let copy = WorldV3::from_json(&w.to_json().unwrap()).unwrap();
        assert_eq!(copy.route_cache_size(), 0);
        w.clear_route_cache();
        assert_eq!(w.route_cache_size(), 0);
        assert_eq!(w.hash().unwrap(), before);
    }
    fn migration_fixture() -> (WorldV3, u64, Position) {
        for seed in 1..40 {
            let mut w = WorldV3::synthetic_region_v4(seed, 1).unwrap();
            let source = w.establish_settlement(1, "Source").unwrap();
            let target = (-4..=4)
                .flat_map(|x| {
                    (-4..=4).map(move |y| Position {
                        x: 32 * x + 16,
                        y: 32 * y + 16,
                    })
                })
                .filter(|p| (97..=140).contains(&Position::ORIGIN.distance(*p)))
                .filter(|p| w.hierarchical_route_v4(Position::ORIGIN, *p).is_ok())
                .min_by_key(|p| Position::ORIGIN.distance(*p));
            let Some(target) = target else {
                continue;
            };
            let id = w.spawn_synthetic(SpeciesId::Human, 25, target).unwrap();
            let destination = w.establish_settlement(id, "Destination").unwrap();
            w.gather(1, Resource::Wood, 5).unwrap();
            if w.offer_migration_v4(1, destination).unwrap() != MigrationReply::Accepted {
                continue;
            }
            assert_eq!(w.migration_v4(1).unwrap().from, Some(source));
            return (w, destination, target);
        }
        panic!("no deterministic consenting migration fixture");
    }
    #[test]
    fn actual_long_migration_preserves_inventory_membership_and_resume() {
        let (mut w, destination, target) = migration_fixture();
        let before = w.entity(1).unwrap().position();
        assert!(before.distance(target) > ROUTE_LIMIT as u32);
        assert!(!w.memberships.contains_key(&1));
        assert_eq!(
            w.request_destination(1, Position::ORIGIN),
            Err(V3Error::Busy)
        );
        assert_eq!(
            w.offer_migration_v4(1, destination).unwrap(),
            MigrationReply::RefusedExisting
        );
        w.advance(1, u32::MAX).unwrap();
        assert_ne!(w.entity(1).unwrap().position(), target);
        assert_eq!(w.entity(1).unwrap().inventory(Resource::Wood), 5);
        let mut copy = WorldV3::from_json(&w.to_json().unwrap()).unwrap();
        for _ in 0..120 {
            w.advance(1, u32::MAX).unwrap();
            let mut p = copy.advance(1, 1).unwrap();
            while p.pending_days > 0 {
                p = copy.advance(0, 2).unwrap();
            }
            assert_eq!(w.hash().unwrap(), copy.hash().unwrap());
            if w.migration_v4(1).unwrap().status != MigrationStatus::Travelling {
                break;
            }
        }
        let m = w.migration_v4(1).unwrap();
        assert_eq!(m.status, MigrationStatus::Arrived);
        assert!(m.traversed > 1);
        assert_eq!(w.entity(1).unwrap().position(), target);
        assert_eq!(w.memberships.get(&1), Some(&destination));
        assert_eq!(w.entity(1).unwrap().inventory(Resource::Wood), 5);
        assert!(w.valid());
    }
    #[test]
    fn retiring_traveler_abandons_without_enrolling_destination() {
        let (mut w, dest, _) = migration_fixture();
        w.retire_synthetic(1).unwrap();
        assert_eq!(
            w.migration_v4(1).unwrap().status,
            MigrationStatus::Abandoned
        );
        assert!(!w.settlement(dest).unwrap().members().any(|id| id == 1));
        assert_eq!(w.entity(1).unwrap().inventory(Resource::Wood), 5);
        assert!(w.valid());
    }
}
