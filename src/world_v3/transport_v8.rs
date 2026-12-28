//! Optional sparse emergent footpaths. Walking on a traversable edge gradually
//! compacts a trail, reducing the terrain component of actual travel cost.
//! This is not a built road, bridge, vehicle or cargo transport simulator.
use super::*;
const MAX_TRAIL_EDGES: usize = 32_768;
const TRAIL_THRESHOLD: u16 = 8;
const MAX_TRAIL_WEAR: u16 = 64;
const RECOVERY_DAYS_PER_POINT: u32 = 5;
const COORD_BITS: u32 = 26;
const COORD_MASK: u64 = (1 << COORD_BITS) - 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TrailEdgeV8 {
    pub from: Position,
    pub to: Position,
    pub wear: u16,
    pub last_day: u32,
    pub traversals: u64,
}
impl TrailEdgeV8 {
    pub fn effective_wear(self, day: u32) -> u16 {
        self.wear.saturating_sub(
            (day.saturating_sub(self.last_day) / RECOVERY_DAYS_PER_POINT)
                .min(u32::from(MAX_TRAIL_WEAR)) as u16,
        )
    }
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TrailNetworkV8 {
    edges: BTreeMap<u64, TrailEdgeV8>,
    total_steps: u64,
    omitted_steps: u64,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TrailSummaryV8 {
    pub recorded_edges: u32,
    pub established_edges: u32,
    pub total_steps: u64,
    pub omitted_steps: u64,
}
fn edge_key(a: Position, b: Position) -> Option<(u64, Position, Position)> {
    if !a.valid() || !b.valid() || a.distance(b) != 1 {
        return None;
    }
    let (from, to) = if a <= b { (a, b) } else { (b, a) };
    let x = u64::try_from(i64::from(from.x) + i64::from(WORLD_LIMIT)).ok()?;
    let y = u64::try_from(i64::from(from.y) + i64::from(WORLD_LIMIT)).ok()?;
    if x > COORD_MASK || y > COORD_MASK {
        return None;
    }
    let axis = u64::from(from.y != to.y);
    Some((((x << COORD_BITS) | y) << 1 | axis, from, to))
}
impl TrailNetworkV8 {
    pub(super) fn travel_cost(
        &self,
        terrain: Terrain,
        from: Position,
        to: Position,
        day: u32,
    ) -> Option<u8> {
        let base = terrain.travel_cost()?;
        let (key, _, _) = edge_key(from, to)?;
        let mature = self
            .edges
            .get(&key)
            .is_some_and(|t| t.effective_wear(day) >= TRAIL_THRESHOLD);
        Some(if mature {
            base.saturating_sub(1).max(1)
        } else {
            base
        })
    }
    /// Returns whether actual route cost changed, so derived cache can be cleared.
    pub(super) fn record(&mut self, from: Position, to: Position, day: u32) -> bool {
        let Some((key, a, b)) = edge_key(from, to) else {
            return false;
        };
        self.total_steps = self.total_steps.saturating_add(1);
        if self.edges.len() >= MAX_TRAIL_EDGES && !self.edges.contains_key(&key) {
            self.omitted_steps = self.omitted_steps.saturating_add(1);
            return false;
        }
        let edge = self.edges.entry(key).or_insert(TrailEdgeV8 {
            from: a,
            to: b,
            wear: 0,
            last_day: day,
            traversals: 0,
        });
        let before = edge.effective_wear(day);
        edge.wear = before.saturating_add(1).min(MAX_TRAIL_WEAR);
        edge.last_day = day;
        edge.traversals = edge.traversals.saturating_add(1);
        before < TRAIL_THRESHOLD && edge.wear >= TRAIL_THRESHOLD
    }
    pub(super) fn valid(&self, world: &WorldV3, latest: u32) -> bool {
        self.edges.len() <= MAX_TRAIL_EDGES
            && self.omitted_steps <= self.total_steps
            && self.edges.iter().all(|(&key, t)| {
                edge_key(t.from, t.to).is_some_and(|(k, a, b)| k == key && a == t.from && b == t.to)
                    && world.terrain_at(t.from.chunk()).travel_cost().is_some()
                    && world.terrain_at(t.to.chunk()).travel_cost().is_some()
                    && (1..=MAX_TRAIL_WEAR).contains(&t.wear)
                    && t.last_day > 0
                    && t.last_day <= latest
                    && t.traversals >= u64::from(t.wear)
            })
            && self
                .edges
                .values()
                .try_fold(self.omitted_steps, |a, e| a.checked_add(e.traversals))
                == Some(self.total_steps)
    }
}
impl WorldV3 {
    pub fn enable_footpaths_v8(&mut self) -> Result<(), V3Error> {
        self.ensure_boundary()?;
        if self.spatial_version() < 8 || self.transport_v8.is_some() {
            return Err(V3Error::Invalid);
        }
        self.transport_v8 = Some(TrailNetworkV8::default());
        self.clear_route_cache();
        Ok(())
    }
    pub fn footpath_observation_day_v8(&self) -> u32 {
        self.day + u32::from(self.cursor.is_some())
    }
    pub fn footpath_v8(&self, a: Position, b: Position) -> Option<TrailEdgeV8> {
        let (k, _, _) = edge_key(a, b)?;
        self.transport_v8.as_ref()?.edges.get(&k).copied()
    }
    pub fn footpath_summary_v8(&self) -> Option<TrailSummaryV8> {
        let t = self.transport_v8.as_ref()?;
        let day = self.day + u32::from(self.cursor.is_some());
        Some(TrailSummaryV8 {
            recorded_edges: t.edges.len() as u32,
            established_edges: t
                .edges
                .values()
                .filter(|e| e.effective_wear(day) >= TRAIL_THRESHOLD)
                .count() as u32,
            total_steps: t.total_steps,
            omitted_steps: t.omitted_steps,
        })
    }
    pub fn footpath_travel_cost_v8(&self, a: Position, b: Position) -> Result<u8, V3Error> {
        let day = self.day + u32::from(self.cursor.is_some());
        if edge_key(a, b).is_none() || self.terrain_at(a.chunk()).travel_cost().is_none() {
            return Err(V3Error::Invalid);
        }
        self.movement_edge_cost_v8(a, b, day)
            .ok_or(V3Error::NoRoute)
    }
    pub(super) fn movement_edge_cost_v8(&self, a: Position, b: Position, day: u32) -> Option<u8> {
        self.transport_v8.as_ref().map_or_else(
            || self.terrain_at(b.chunk()).travel_cost(),
            |t| t.travel_cost(self.terrain_at(b.chunk()), a, b, day),
        )
    }
    pub(super) fn record_footpath_steps_v8(&mut self, edges: &[(Position, Position)], day: u32) {
        if let Some(t) = &mut self.transport_v8 {
            let mut change = false;
            for &(a, b) in edges {
                change |= t.record(a, b, day);
            }
            if change {
                self.clear_route_cache();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn actual_walking_forms_persistent_nonteleporting_trails_and_reduces_cost() {
        let mut fixture = None;
        for seed in 1..128 {
            if terrain_for(seed, Position { x: 33, y: 0 }.chunk())
                .travel_cost()
                .is_some_and(|v| v >= 2)
            {
                fixture = Some(WorldV3::synthetic_region_v8(seed, 1).unwrap());
                break;
            }
        }
        let mut w = fixture.unwrap();
        w.enable_footpaths_v8().unwrap();
        let target = Position { x: 34, y: 0 };
        let start = Position { x: 33, y: 0 };
        let base = w.footpath_travel_cost_v8(start, target).unwrap();
        let mut actors = Vec::new();
        for _ in 0..12 {
            actors.push(w.spawn_synthetic(SpeciesId::Human, 25, start).unwrap());
        }
        for &actor in &actors {
            w.request_destination(actor, target).unwrap();
            assert_eq!(w.entity(actor).unwrap().position(), start);
        }
        assert!(w.footpath_v8(start, target).is_none()); // planning alone cannot create a path
        let mut split = w.clone();
        w.advance(1, u32::MAX).unwrap();
        let first = split.advance(1, 4).unwrap();
        assert!(first.pending_days > 0);
        split = WorldV3::from_compact_v8(&split.to_compact_v8().unwrap()).unwrap();
        while split.advance(0, 3).unwrap().pending_days > 0 {}
        assert_eq!(w.hash().unwrap(), split.hash().unwrap());
        let edge = w.footpath_v8(start, target).unwrap();
        assert!(edge.traversals >= 8);
        assert_eq!(edge, w.footpath_v8(target, start).unwrap());
        assert_eq!(w.footpath_travel_cost_v8(start, target), Ok(base - 1));
        assert!(actors
            .iter()
            .all(|&a| w.entity(a).unwrap().position() == target));
        assert!(w.footpath_summary_v8().unwrap().total_steps >= 12);
        assert_eq!(
            w.footpath_travel_cost_v8(start, Position { x: 37, y: 0 }),
            Err(V3Error::Invalid)
        );
        let mut bad = w.clone();
        bad.transport_v8.as_mut().unwrap().total_steps = 0;
        assert!(WorldV3::from_json(&bad.to_json().unwrap()).is_err());
    }
    #[test]
    fn trail_decay_and_bounded_capacity_are_lazy_and_do_not_delete_stock() {
        let from = Position { x: 33, y: 0 };
        let to = Position { x: 34, y: 0 };
        let seed = (1..128)
            .find(|&s| {
                terrain_for(s, from.chunk())
                    .travel_cost()
                    .is_some_and(|v| v >= 2)
            })
            .unwrap();
        let mut t = TrailNetworkV8::default();
        for _ in 0..8 {
            t.record(from, to, 1);
        }
        assert!(t.valid(&WorldV3::canonical(seed), 1));
        let base = terrain_for(seed, to.chunk()).travel_cost().unwrap();
        assert_eq!(
            t.travel_cost(terrain_for(seed, to.chunk()), from, to, 1),
            Some(base - 1)
        );
        assert_eq!(
            t.travel_cost(terrain_for(seed, to.chunk()), from, to, 6),
            Some(base)
        );
        assert_eq!(t.edges.values().next().unwrap().traversals, 8);
        assert!(t.valid(&WorldV3::canonical(seed), 1000));
        let mut capped = TrailNetworkV8::default();
        for y in 0..256 {
            for x in 0..128 {
                let a = Position { x, y };
                let b = Position { x: x + 1, y };
                capped.record(a, b, 1);
            }
        }
        assert_eq!(capped.edges.len(), MAX_TRAIL_EDGES);
        let overflow_from = Position { x: 500, y: 500 };
        capped.record(overflow_from, Position { x: 501, y: 500 }, 1);
        assert_eq!(capped.edges.len(), MAX_TRAIL_EDGES);
        assert_eq!(capped.omitted_steps, 1);
        assert_eq!(capped.total_steps, MAX_TRAIL_EDGES as u64 + 1);
        // Existing worlds without explicit enable do not acquire trails.
        assert!(WorldV3::canonical_v7(seed).footpath_summary_v8().is_none());
    }
}
