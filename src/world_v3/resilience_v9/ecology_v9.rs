//! Sparse biome-support proxies. Vegetation and wildlife-support are integer
//! habitat quality, not counts of plants/animals or invented species behavior.
//! Actual extraction causes normalized pressure, wet days allow recovery,
//! carrying capacity limits new regeneration (existing material never vanishes).
use super::*;
const HEALTH_MAX: u16 = 1000;
const VEGETATION_RECOVERY: u16 = 2;
const WILDLIFE_RECOVERY: u16 = 1;
const RATES: [u64; 6] = [2, 4, 1, 0, 2, 1];
const PRESSURE: [[u64; 6]; 2] = [[1, 0, 3, 0, 2, 1], [3, 0, 2, 0, 1, 0]];
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EcologyCellV9 {
    pub coord: ChunkCoord,
    pub last_day: u32,
    pub habitat: [u16; 2],
    pub recovery: [u64; 2],
    pub damage: [u64; 2],
    pub baseline_gathered: [u64; 6],
    pub harvested_since: [u64; 6],
    pressure_fraction: [[u64; 6]; 2],
    regeneration_fraction: [u16; 6],
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EcologySnapshotV9 {
    pub coord: ChunkCoord,
    pub day: u32,
    pub known: bool,
    pub vegetation: u16,
    pub wildlife_support: u16,
    pub effective_capacity: [u64; 6],
    pub available: [u64; 6],
    pub harvested_since: [u64; 6],
    pub damage: [u64; 2],
    pub recovery: [u64; 2],
}
impl EcologyCellV9 {
    fn new(c: &ChunkState, day: u32) -> Self {
        Self {
            coord: c.coord,
            last_day: day,
            habitat: [HEALTH_MAX; 2],
            recovery: [0; 2],
            damage: [0; 2],
            baseline_gathered: c.gathered,
            harvested_since: [0; 6],
            pressure_fraction: [[0; 6]; 2],
            regeneration_fraction: [0; 6],
        }
    }
    fn quality(&self, i: usize) -> u16 {
        match i {
            0 => self.habitat[0].min(self.habitat[1]),
            2 | 4 | 5 => self.habitat[0],
            _ => HEALTH_MAX,
        }
    }
    fn effective(&self, original: [u64; 6], factor: u64) -> [u64; 6] {
        std::array::from_fn(|i| {
            original[i] * factor * (400 + 600 * u64::from(self.quality(i)) / 1000) / 1000
        })
    }
    fn grow(c: &mut ChunkState, i: usize, gain: u64, cap: u64) -> Result<(), V3Error> {
        let amount = gain.min(cap.saturating_sub(c.available[i]));
        let available = c.available[i]
            .checked_add(amount)
            .ok_or(V3Error::Overflow)?;
        let regenerated = c.regenerated[i]
            .checked_add(amount)
            .ok_or(V3Error::Overflow)?;
        c.available[i] = available;
        c.regenerated[i] = regenerated;
        Ok(())
    }
    fn wet_period(&mut self, c: &mut ChunkState, wet: u64, factor: u64) -> Result<(), V3Error> {
        Self::grow(
            c,
            Resource::Water.index(),
            RATES[Resource::Water.index()] * wet,
            c.original[Resource::Water.index()] * factor,
        )?;
        // Quality recovery is at most 1000 wet-day steps. Once both proxies
        // are fully healthy, the rest is exactly the same integer daily gain
        // summed in O(1); no global world/day sweep or query-dependent updates.
        let slow = wet.min(u64::from(
            (HEALTH_MAX - self.habitat[0])
                .div_ceil(VEGETATION_RECOVERY)
                .max((HEALTH_MAX - self.habitat[1]).div_ceil(WILDLIFE_RECOVERY)),
        ));
        for _ in 0..slow {
            for (i, rate) in [VEGETATION_RECOVERY, WILDLIFE_RECOVERY]
                .into_iter()
                .enumerate()
            {
                let restored = rate.min(HEALTH_MAX - self.habitat[i]);
                self.habitat[i] += restored;
                self.recovery[i] = self.recovery[i]
                    .checked_add(u64::from(restored))
                    .ok_or(V3Error::Overflow)?;
            }
            let cap = self.effective(c.original, factor);
            for i in [0, 2, 4, 5] {
                let fixed = RATES[i] * u64::from(self.quality(i))
                    + u64::from(self.regeneration_fraction[i]);
                self.regeneration_fraction[i] = (fixed % 1000) as u16;
                Self::grow(c, i, fixed / 1000, cap[i])?;
            }
        }
        let rest = wet - slow;
        let cap = self.effective(c.original, factor);
        for i in [0, 2, 4, 5] {
            Self::grow(c, i, RATES[i] * rest, cap[i])?;
        }
        Ok(())
    }
    fn refresh(
        &mut self,
        seed: u64,
        terrain: Terrain,
        c: &mut ChunkState,
        day: u32,
        renewal: bool,
    ) -> Result<(), V3Error> {
        if c.last_regen_day != self.last_day {
            return Err(V3Error::BadSave);
        }
        let days = day.checked_sub(self.last_day).ok_or(V3Error::BadSave)?;
        let pre = if renewal {
            day.min(YEAR32 - 1)
                .saturating_sub(self.last_day.min(YEAR32 - 1))
        } else {
            days
        };
        let post = days - pre;
        let dry_pre = drought_days_for_terrain(
            seed,
            c.coord,
            terrain,
            self.last_day + 1,
            self.last_day + 1 + pre,
        );
        let dry_post =
            drought_days_for_terrain(seed, c.coord, terrain, self.last_day + 1 + pre, day + 1);
        self.wet_period(c, u64::from(pre) - dry_pre, 1)?;
        self.wet_period(c, u64::from(post) - dry_post, if renewal { 2 } else { 1 })?;
        self.last_day = day;
        c.last_regen_day = day;
        Ok(())
    }
    pub(in crate::world_v3) fn harvest(
        &mut self,
        original: [u64; 6],
        r: Resource,
        amount: u32,
    ) -> Result<(), V3Error> {
        let i = r.index();
        let amount = u64::from(amount);
        self.harvested_since[i] = self.harvested_since[i]
            .checked_add(amount)
            .ok_or(V3Error::Overflow)?;
        for (h, factors) in PRESSURE.iter().enumerate() {
            let denominator = original[i];
            if denominator == 0 {
                return Err(V3Error::BadSave);
            }
            let fixed = amount
                .checked_mul(1000)
                .and_then(|v| v.checked_mul(factors[i]))
                .and_then(|v| v.checked_add(self.pressure_fraction[h][i]))
                .ok_or(V3Error::Overflow)?;
            self.pressure_fraction[h][i] = fixed % denominator;
            let lost = (fixed / denominator).min(u64::from(self.habitat[h]));
            self.habitat[h] -= lost as u16;
            self.damage[h] = self.damage[h].checked_add(lost).ok_or(V3Error::Overflow)?;
        }
        Ok(())
    }
    fn valid(&self, w: &WorldV3, c: &ChunkState, start: u32, waste: [u64; 2]) -> bool {
        if self.coord != c.coord
            || self.last_day != c.last_regen_day
            || self.last_day < start
            || self.habitat.iter().any(|v| *v > HEALTH_MAX)
            || self.regeneration_fraction.iter().any(|v| *v >= 1000)
            || self.regeneration_fraction[1] != 0
            || self.regeneration_fraction[3] != 0
        {
            return false;
        }
        for i in 0..6 {
            if self.baseline_gathered[i].checked_add(self.harvested_since[i]) != Some(c.gathered[i])
            {
                return false;
            }
        }
        let wet = u64::from(self.last_day - start)
            - drought_days_for_terrain(
                w.seed,
                c.coord,
                w.terrain_at(c.coord),
                start + 1,
                self.last_day + 1,
            );
        for (h, factors) in PRESSURE.iter().enumerate() {
            let recovery_rate = [VEGETATION_RECOVERY, WILDLIFE_RECOVERY][h];
            if u64::from(HEALTH_MAX).checked_add(self.recovery[h])
                != u64::from(self.habitat[h]).checked_add(self.damage[h])
                || self.recovery[h] > wet * u64::from(recovery_rate)
            {
                return false;
            }
            let mut possible_damage = 0u64;
            for (i, factor) in factors.iter().enumerate() {
                let Some(fixed) = self.harvested_since[i]
                    .checked_mul(1000)
                    .and_then(|x| x.checked_mul(*factor))
                else {
                    return false;
                };
                if c.original[i] == 0 || self.pressure_fraction[h][i] != fixed % c.original[i] {
                    return false;
                }
                let Some(sum) = possible_damage.checked_add(fixed / c.original[i]) else {
                    return false;
                };
                possible_damage = sum;
            }
            if self.damage[h]
                .checked_sub(waste[h])
                .is_none_or(|v| v > possible_damage)
            {
                return false;
            }
        }
        true
    }
}
impl WorldV3 {
    pub(in crate::world_v3) fn refresh_chunk_ecology_v9(
        &self,
        c: &mut ChunkState,
        day: u32,
    ) -> Result<Option<EcologyCellV9>, V3Error> {
        let Some(s) = &self.resilience_v9 else {
            c.refresh(self.seed, self.terrain_at(c.coord), day, self.renewal)?;
            return Ok(None);
        };
        let mut e = if let Some(cell) = s.ecology.get(&c.coord.key()) {
            cell.clone()
        } else {
            if c.last_regen_day > s.started_day {
                return Err(V3Error::BadSave);
            }
            c.refresh(
                self.seed,
                self.terrain_at(c.coord),
                s.started_day,
                self.renewal && s.started_day >= YEAR32,
            )?;
            EcologyCellV9::new(c, s.started_day)
        };
        e.refresh(self.seed, self.terrain_at(c.coord), c, day, self.renewal)?;
        Ok(Some(e))
    }
    pub(in crate::world_v3) fn commit_ecology_v9(&mut self, key: u64, cell: Option<EcologyCellV9>) {
        if let Some(cell) = cell {
            self.resilience_v9
                .as_mut()
                .unwrap()
                .ecology
                .insert(key, cell);
        }
    }
    pub fn ecology_snapshot_v9(&self, coord: ChunkCoord) -> Result<EcologySnapshotV9, V3Error> {
        let s = self.resilience_v9.as_ref().ok_or(V3Error::Invalid)?;
        if !coord.valid() || self.terrain_at(coord) == Terrain::Unmapped {
            return Err(V3Error::Invalid);
        }
        let known = s.ecology.contains_key(&coord.key());
        let mut c = self
            .chunks
            .get(&coord.key())
            .cloned()
            .unwrap_or_else(|| ChunkState::new(self.terrain_at(coord), coord));
        let day = self.cursor.as_ref().map_or(self.day, |c| c.day);
        let e = self
            .refresh_chunk_ecology_v9(&mut c, day)?
            .ok_or(V3Error::BadSave)?;
        Ok(EcologySnapshotV9 {
            coord,
            day,
            known,
            vegetation: e.habitat[0],
            wildlife_support: e.habitat[1],
            effective_capacity: e.effective(c.original, if self.renewal { 2 } else { 1 }),
            available: c.available,
            harvested_since: e.harvested_since,
            damage: e.damage,
            recovery: e.recovery,
        })
    }
}
impl ResilienceV9 {
    pub(super) fn valid_ecology(&self, w: &WorldV3) -> bool {
        if self.ecology.len() > w.chunks.len()
            || self.ecology.keys().any(|k| !w.chunks.contains_key(k))
        {
            return false;
        }
        let Some(mut waste) = w.waste_damage_by_chunk() else {
            return false;
        };
        let mut baseline = [0u64; 6];
        for (&k, c) in &w.chunks {
            let initial = if let Some(e) = self.ecology.get(&k) {
                if !e.valid(w, c, self.started_day, waste.remove(&k).unwrap_or_default()) {
                    return false;
                }
                e.baseline_gathered
            } else {
                if c.last_regen_day > self.started_day {
                    return false;
                }
                c.gathered
            };
            for (i, v) in initial.into_iter().enumerate() {
                let Some(n) = baseline[i].checked_add(v) else {
                    return false;
                };
                baseline[i] = n;
            }
        }
        waste.is_empty() && baseline == self.baseline_gathered
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn actual_extraction_reduces_habitat_and_effective_capacity_without_deleting_stock() {
        let mut w = WorldV3::synthetic_region_v9(7, 1).unwrap();
        let coord = Position::ORIGIN.chunk();
        let initial = w.ecology_snapshot_v9(coord).unwrap();
        assert!(!initial.known && initial.vegetation == 1000 && initial.wildlife_support == 1000);
        w.gather(1, Resource::Wood, 80).unwrap();
        let damaged = w.ecology_snapshot_v9(coord).unwrap();
        let i = Resource::Wood.index();
        assert!(damaged.known && damaged.vegetation < 1000 && damaged.wildlife_support < 1000);
        assert!(damaged.effective_capacity[i] < initial.effective_capacity[i]);
        assert_eq!(damaged.available[i], initial.available[i] - 80);
        assert!(damaged.available[i] > damaged.effective_capacity[i]);
        assert_eq!(damaged.harvested_since[i], 80);
        assert_eq!(w.entity(1).unwrap().inventory(Resource::Wood), 80);
        let h = w.hash().unwrap();
        assert_eq!(w.ecology_snapshot_v9(coord).unwrap(), damaged);
        assert_eq!(w.hash().unwrap(), h);
        assert!(w.valid());
        let mut forged = w.clone();
        forged
            .resilience_v9
            .as_mut()
            .unwrap()
            .ecology
            .get_mut(&coord.key())
            .unwrap()
            .damage[0] += 1;
        assert!(WorldV3::from_json(&forged.to_json().unwrap()).is_err());
    }
    #[test]
    fn physical_harvest_batches_and_lazy_wet_recovery_are_partition_invariant() {
        let mut a = WorldV3::synthetic_region_v9(7, 1).unwrap();
        let mut b = a.clone();
        a.gather(1, Resource::Wood, 60).unwrap();
        for _ in 0..6 {
            b.gather(1, Resource::Wood, 10).unwrap();
        }
        let coord = Position::ORIGIN.chunk();
        let key = coord.key();
        assert_eq!(
            a.resilience_v9.as_ref().unwrap().ecology[&key],
            b.resilience_v9.as_ref().unwrap().ecology[&key]
        );
        assert_eq!(a.chunks[&key], b.chunks[&key]);
        let mut cell = a.resilience_v9.as_ref().unwrap().ecology[&key].clone();
        let mut split = cell.clone();
        let mut chunk = a.chunks[&key].clone();
        let mut other = chunk.clone();
        cell.refresh(a.seed, a.terrain_at(chunk.coord), &mut chunk, 80, false)
            .unwrap();
        for d in [17, 41, 80] {
            split
                .refresh(a.seed, a.terrain_at(other.coord), &mut other, d, false)
                .unwrap();
        }
        assert_eq!(cell, split);
        assert_eq!(chunk, other);
        assert!(cell.habitat[0] > a.resilience_v9.as_ref().unwrap().ecology[&key].habitat[0]);
        // Exact renewal boundary: neither split nor unsplit catch-up changes
        // conservation, and the doubled canonical natural capacity remains.
        let mut pre = cell.clone();
        let mut state = chunk.clone();
        pre.refresh(
            a.seed,
            a.terrain_at(state.coord),
            &mut state,
            YEAR32 - 2,
            false,
        )
        .unwrap();
        let mut p2 = pre.clone();
        let mut s2 = state.clone();
        pre.refresh(
            a.seed,
            a.terrain_at(state.coord),
            &mut state,
            YEAR32 + 5,
            true,
        )
        .unwrap();
        p2.refresh(a.seed, a.terrain_at(s2.coord), &mut s2, YEAR32 - 1, true)
            .unwrap();
        p2.refresh(a.seed, a.terrain_at(s2.coord), &mut s2, YEAR32 + 5, true)
            .unwrap();
        assert_eq!(pre, p2);
        assert_eq!(state, s2);
    }
    #[test]
    fn actual_distant_world_progress_recovers_unused_habitat_without_query_mutation() {
        let mut w = WorldV3::synthetic_region_v9(7, 1).unwrap();
        let coord = Position::ORIGIN.chunk();
        w.gather(1, Resource::Wood, 80).unwrap();
        let damaged = w.ecology_snapshot_v9(coord).unwrap();
        let remote = [
            Position { x: 64, y: 0 },
            Position { x: 0, y: 64 },
            Position { x: -64, y: 0 },
            Position { x: 0, y: -64 },
        ]
        .into_iter()
        .find(|p| {
            matches!(
                w.terrain_at(p.chunk()),
                Terrain::Plains | Terrain::Forest | Terrain::Hills | Terrain::Coast
            )
        })
        .unwrap();
        w.spawn_synthetic(SpeciesId::Human, 22, remote).unwrap();
        w.retire_synthetic(1).unwrap();
        w.advance(40, u32::MAX).unwrap();
        let before = w.hash().unwrap();
        let recovered = w.ecology_snapshot_v9(coord).unwrap();
        assert!(recovered.vegetation > damaged.vegetation);
        assert!(
            recovered.effective_capacity[Resource::Wood.index()]
                >= damaged.effective_capacity[Resource::Wood.index()]
        );
        assert_eq!(w.hash().unwrap(), before);
        assert!(w.valid());
    }
    #[test]
    fn migration_preserves_historical_v8_chunk_stock_before_real_v9_pressure() {
        let mut old = WorldV3::synthetic_region_v8(7, 1).unwrap();
        old.gather(1, Resource::Wood, 40).unwrap();
        old.advance(3, u32::MAX).unwrap();
        let coord = Position::ORIGIN.chunk();
        let previous = old.query_chunk(coord).unwrap();
        let bytes = old.to_json().unwrap();
        let mut w = WorldV3::from_json(&bytes).unwrap();
        w.enable_v9().unwrap();
        let new = w.query_chunk(coord).unwrap();
        assert_eq!(previous.available, new.available);
        assert_eq!(previous.capacity, new.capacity);
        assert!(!w.ecology_snapshot_v9(coord).unwrap().known);
        assert_eq!(old.to_json().unwrap(), bytes);
        // Fresh explicit adult at historical chunk, not a teleport of existing actor.
        let a = w
            .spawn_synthetic(SpeciesId::Human, 25, Position::ORIGIN)
            .unwrap();
        w.gather(a, Resource::Wood, 1).unwrap();
        let e = w.ecology_snapshot_v9(coord).unwrap();
        assert!(e.known);
        assert_eq!(e.harvested_since[Resource::Wood.index()], 1);
        assert_eq!(
            e.available[Resource::Wood.index()],
            previous.available[Resource::Wood.index()] - 1
        );
        assert!(w.valid());
    }
}
