//! Derived memory-capacity accounting and non-authoritative spare-buffer
//! reclamation. All logical elements, order, identities and hashes retained.
//! Sizes are selected vector/string allocation capacities, not full heap/RSS.
use super::*;
use std::mem::size_of;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct BufferUsage {
    pub used_bytes: u64,
    pub capacity_bytes: u64,
}
impl BufferUsage {
    pub(super) fn of<T>(len: usize, capacity: usize) -> Self {
        // A valid Vec/VecDeque allocation's size is bounded by isize::MAX.
        let bytes = size_of::<T>() as u64;
        Self {
            used_bytes: len as u64 * bytes,
            capacity_bytes: capacity as u64 * bytes,
        }
    }
    pub fn spare_bytes(self) -> u64 {
        self.capacity_bytes.saturating_sub(self.used_bytes)
    }
    fn add(&mut self, other: Self) {
        // Actual disjoint process allocations cannot exceed address space;
        // saturate only for a caller-forged public diagnostic value.
        self.used_bytes = self.used_bytes.saturating_add(other.used_bytes);
        self.capacity_bytes = self.capacity_bytes.saturating_add(other.capacity_bytes);
    }
}
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct HistoricalBufferUsage {
    pub historical_records: u32,
    pub names: BufferUsage,
    pub routes: BufferUsage,
    pub memory_entries: BufferUsage,
    pub knowledge_facts: BufferUsage,
    pub social_edges: BufferUsage,
    pub known_settlements: BufferUsage,
    pub migration_waypoints: BufferUsage,
    pub guardians: BufferUsage,
    pub former_guardians: BufferUsage,
    pub romantic_edges: BufferUsage,
}
impl HistoricalBufferUsage {
    pub fn total(&self) -> BufferUsage {
        let mut t = BufferUsage::default();
        for v in [
            self.names,
            self.routes,
            self.memory_entries,
            self.knowledge_facts,
            self.social_edges,
            self.known_settlements,
            self.migration_waypoints,
            self.guardians,
            self.former_guardians,
            self.romantic_edges,
        ] {
            t.add(v);
        }
        t
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct HistoricalReclaimReport {
    pub before: HistoricalBufferUsage,
    pub after: HistoricalBufferUsage,
}
fn shrink_entity(e: &mut Entity) {
    debug_assert_ne!(e.life, Life::Alive);
    // No clearing, filtering, truncating or reordering: only spare capacity.
    e.name.shrink_to_fit();
    e.route.shrink_to_fit();
    e.mind.shrink_retained_buffers();
    if let Some(c) = &mut e.cognition_v4 {
        c.relationships.shrink_to_fit();
        c.known_settlements.shrink_to_fit();
        if let Some(m) = &mut c.migration {
            m.remaining.shrink_to_fit();
        }
    }
}
impl WorldV3 {
    /// Diagnostic allocation capacity of selected buffers in retained nonliving
    /// records. Excludes all live actors, allocator metadata, inline objects,
    /// BTreeMap nodes, caches and other allocations. O(records), debug only.
    pub fn historical_buffer_usage(&self) -> HistoricalBufferUsage {
        let mut out = HistoricalBufferUsage::default();
        for (&id, e) in &self.entities {
            if e.life == Life::Alive {
                continue;
            }
            out.historical_records += 1;
            out.names
                .add(BufferUsage::of::<u8>(e.name.len(), e.name.capacity()));
            out.routes.add(BufferUsage::of::<Position>(
                e.route.len(),
                e.route.capacity(),
            ));
            let (history, facts) = e.mind.retained_buffer_usage();
            out.memory_entries.add(history);
            out.knowledge_facts.add(facts);
            if let Some(c) = &e.cognition_v4 {
                out.social_edges.add(BufferUsage::of::<SocialEdge>(
                    c.relationships.len(),
                    c.relationships.capacity(),
                ));
                out.known_settlements.add(BufferUsage::of::<u64>(
                    c.known_settlements.len(),
                    c.known_settlements.capacity(),
                ));
                if let Some(m) = &c.migration {
                    out.migration_waypoints.add(BufferUsage::of::<Position>(
                        m.remaining.len(),
                        m.remaining.capacity(),
                    ));
                }
            }
            if let Some(p) = self.human_profile_v5(id) {
                out.guardians.add(BufferUsage::of::<u64>(
                    p.guardians.len(),
                    p.guardians.capacity(),
                ));
                out.former_guardians.add(BufferUsage::of::<u64>(
                    p.former_guardians.len(),
                    p.former_guardians.capacity(),
                ));
                out.romantic_edges.add(BufferUsage::of::<RomanticEdgeV5>(
                    p.romance.len(),
                    p.romance.capacity(),
                ));
            }
        }
        out
    }
    /// Single lifecycle transition, after actual logical cleanup. No scans.
    pub(super) fn shrink_one_historical_record(&mut self, id: u64) {
        if let Some(e) = self.entities.get_mut(&id) {
            if e.life == Life::Alive {
                return;
            }
            shrink_entity(e);
            if let Some(h) = &mut self.humans_v5 {
                h.shrink_retained_profile(id);
            }
        }
    }
    /// Restore-time or explicit diagnostics only. Never call in daily scheduler.
    pub(super) fn shrink_all_historical_records(&mut self) {
        for e in self.entities.values_mut() {
            if e.life != Life::Alive {
                shrink_entity(e);
            }
        }
        if let Some(h) = &mut self.humans_v5 {
            h.shrink_all_retained_profiles(&self.entities);
        }
    }
    /// Explicit non-authoritative memory pressure/debug operation. Works with a
    /// persisted partial cursor too; no actor updates or time are consumed.
    pub fn reclaim_historical_buffers(&mut self) -> HistoricalReclaimReport {
        let before = self.historical_buffer_usage();
        self.shrink_all_historical_records();
        HistoricalReclaimReport {
            before,
            after: self.historical_buffer_usage(),
        }
    }
    /// Equivalent to comparing a constructed set of all live IDs and counting
    /// live humans, but streams the two sorted key sequences without allocations.
    pub(super) fn valid_living_index(&self) -> bool {
        let mut indexed = self.living.iter();
        let mut humans = 0u32;
        for (&id, e) in &self.entities {
            if e.life != Life::Alive {
                continue;
            }
            if indexed.next() != Some(&id) {
                return false;
            }
            if e.species == SpeciesId::Human {
                humans += 1;
            }
        }
        indexed.next().is_none() && humans == self.living_humans
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reclaim_retains_exact_historical_values_canonical_bytes_and_partial_cursor() {
        let mut w = WorldV3::synthetic_region_v11(7, 5).unwrap();
        for (r, n) in [
            (Resource::Food, 8),
            (Resource::Water, 8),
            (Resource::Wood, 8),
        ] {
            w.gather(1, r, n).unwrap();
        }
        w.advance(2, u32::MAX).unwrap();
        w.retire_synthetic(1).unwrap();
        assert_ne!(w.entity(1).unwrap().life(), Life::Alive);
        // Capacity changes below deliberately allocate spare slots, never
        // fabricate memories or change authoritative values.
        let unaffected = w.hash().unwrap();
        {
            let e = w.entities.get_mut(&1).unwrap();
            e.name.reserve(128);
            e.route.reserve(64);
            e.mind.reserve_retained_test_buffers();
            let c = e.cognition_v4.as_mut().unwrap();
            c.relationships.reserve(32);
            c.known_settlements.reserve(32);
        }
        if let Some(h) = &mut w.humans_v5 {
            h.reserve_retained_test_profile(1);
        }
        if let Some(e) = w.entities.get_mut(&2) {
            e.name.reserve(128);
            e.route.reserve(64);
        }
        assert_eq!(w.hash().unwrap(), unaffected);
        w.advance(2, 1).unwrap();
        let before_hash = w.hash().unwrap();
        let before_bytes = w.to_json().unwrap();
        let live_before = (
            w.entities[&2].name.capacity(),
            w.entities[&2].route.capacity(),
        );
        let before_used = w.historical_buffer_usage().total().used_bytes;
        let report = w.reclaim_historical_buffers();
        assert!(report.before.total().spare_bytes() > 0);
        assert_eq!(
            report.before.total().used_bytes,
            report.after.total().used_bytes
        );
        // Actual allocator on supported test targets reduces reserved capacity.
        assert!(report.after.total().capacity_bytes < report.before.total().capacity_bytes);
        assert_eq!(report.after.total().used_bytes, before_used);
        assert_eq!(w.hash().unwrap(), before_hash);
        assert_eq!(w.to_json().unwrap(), before_bytes);
        assert_eq!(
            (
                w.entities[&2].name.capacity(),
                w.entities[&2].route.capacity()
            ),
            live_before
        );
        assert!(w.valid());
        let repeated = w.reclaim_historical_buffers();
        assert_eq!(
            repeated.before.total().used_bytes,
            repeated.after.total().used_bytes
        );
        assert!(repeated.after.total().capacity_bytes <= repeated.before.total().capacity_bytes);
        let mut b = WorldV3::from_json(&before_bytes).unwrap();
        assert_eq!(b.hash().unwrap(), before_hash);
        assert_eq!(
            b.historical_buffer_usage().total().used_bytes,
            w.historical_buffer_usage().total().used_bytes
        );
        b.advance(0, u32::MAX).unwrap();
        w.advance(0, u32::MAX).unwrap();
        assert_eq!(b.hash().unwrap(), w.hash().unwrap());
    }
    #[test]
    fn actual_lifecycle_hook_releases_spare_route_and_mind_capacity_without_erasing_history() {
        let mut w = WorldV3::synthetic_region_v11(7, 5).unwrap();
        w.gather(1, Resource::Wood, 8).unwrap();
        let before = w.entity(1).unwrap().mind().knowledge().to_vec();
        {
            let e = w.entities.get_mut(&1).unwrap();
            e.route.reserve(96);
            e.name.reserve(128);
            e.mind.reserve_retained_test_buffers();
        }
        let capacity = w.entities[&1].route.capacity();
        w.retire_synthetic(1).unwrap();
        assert_eq!(w.entity(1).unwrap().mind().knowledge(), before.as_slice());
        assert_eq!(w.entity(1).unwrap().inventory(Resource::Wood), 8);
        assert_eq!(w.entity(1).unwrap().life(), Life::RetiredSynthetic);
        assert!(w.entities[&1].route.capacity() < capacity);
        let h = w.hash().unwrap();
        let bytes = w.to_compact_v11().unwrap();
        let b = WorldV3::from_compact_v11(&bytes).unwrap();
        assert_eq!(b.hash().unwrap(), h);
        assert_eq!(b.entity(1), w.entity(1));
        assert!(w.valid());
    }
    #[test]
    fn canonical_live_founders_untouched_and_sorted_living_validator_rejects_mismatch() {
        let mut c = WorldV3::canonical_v11(7);
        let h = c.hash().unwrap();
        let r = c.reclaim_historical_buffers();
        assert_eq!(r.before.historical_records, 0);
        assert_eq!(r.before, r.after);
        assert_eq!(c.hash().unwrap(), h);
        assert!(c.valid_living_index());
        c.living.remove(&1);
        assert!(!c.valid_living_index() && !c.valid());
        let mut w = WorldV3::synthetic_region_v11(7, 5).unwrap();
        w.retire_synthetic(1).unwrap();
        assert!(w.valid_living_index());
        w.living.insert(1);
        assert!(!w.valid_living_index());
        w.living.remove(&1);
        w.living_humans += 1;
        assert!(!w.valid_living_index());
    }
}
