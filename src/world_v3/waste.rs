//! Local fictional habitat pressure, sampled once per settlement work unit.
//! Exposure does not consume inventory. Only the existing economy moves mass.
use super::*;

const DAILY_LIMIT: u32 = 8;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WasteExposure {
    pub last_day: u32,
    pub exposed_days: u32,
    pub load_days: u64,
    pub damage: [u64; 2],
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct WastePolicy {
    enabled: bool,
    started_day: u32,
    sites: BTreeMap<u64, WasteExposure>,
}

impl WorldV3 {
    pub fn set_waste_pressure(&mut self, enabled: bool) -> Result<(), V3Error> {
        self.ensure_boundary()?;
        if self.pending_days != 0 {
            return Err(V3Error::Busy);
        }
        if self.spatial_version() != 20 {
            return Err(V3Error::Invalid);
        }
        if let Some(book) = &mut self.waste_v1 {
            book.enabled = enabled;
        } else if enabled {
            self.waste_v1 = Some(WastePolicy {
                enabled,
                started_day: self.day,
                sites: BTreeMap::new(),
            });
        }
        Ok(())
    }
    pub fn waste_pressure_enabled(&self) -> bool {
        self.waste_v1.as_ref().is_some_and(|b| b.enabled)
    }
    pub fn waste_exposure(&self, site: u64) -> Option<WasteExposure> {
        self.settlements.contains_key(&site).then(|| {
            self.waste_v1
                .as_ref()
                .and_then(|b| b.sites.get(&site))
                .copied()
                .unwrap_or_default()
        })
    }

    pub(super) fn waste_tick(&mut self, site: u64, day: u32) -> Result<(), V3Error> {
        if !self.waste_pressure_enabled() {
            return Ok(());
        }
        let load = self.onsite_organic_waste(site).min(DAILY_LIMIT);
        if load == 0 {
            return Ok(());
        }
        let coord = self.settlements[&site].position().chunk();
        let key = coord.key();
        // The local model only covers monitored (already modified) cells.
        // Imported material alone never forces a remote chunk allocation.
        let Some(mut chunk) = self.chunks.get(&key).cloned() else {
            return Ok(());
        };
        let mut record = self.waste_exposure(site).ok_or(V3Error::BadSave)?;
        if record.last_day >= day {
            return Err(V3Error::BadSave);
        }
        let mut cell = self
            .refresh_chunk_ecology_v9(&mut chunk, day)?
            .ok_or(V3Error::BadSave)?;
        // Bounded by 365,000 days, 10,000 sites and eight load units/site/day.
        record.last_day = day;
        record.exposed_days += 1;
        record.load_days += u64::from(load);
        for (i, amount) in [load, load.div_ceil(2)].into_iter().enumerate() {
            let lost = cell.habitat[i].min(amount as u16);
            cell.habitat[i] -= lost;
            cell.damage[i] = cell.damage[i]
                .checked_add(u64::from(lost))
                .ok_or(V3Error::Overflow)?;
            record.damage[i] += u64::from(lost);
        }
        self.chunks.insert(key, chunk);
        self.commit_ecology_v9(key, Some(cell));
        self.waste_v1.as_mut().unwrap().sites.insert(site, record);
        Ok(())
    }

    // Reconcile site provenance once at validation, never scan all settlements
    // during a simulation step. Damage from extraction is audited separately.
    pub(super) fn waste_damage_by_chunk(&self) -> Option<BTreeMap<u64, [u64; 2]>> {
        let mut totals = BTreeMap::new();
        let Some(book) = &self.waste_v1 else {
            return Some(totals);
        };
        if book.started_day > self.day || book.sites.len() > self.settlements.len() {
            return None;
        }
        for (&site, r) in &book.sites {
            let key = self.settlements.get(&site)?.position().chunk().key();
            let days = u64::from(r.exposed_days);
            if days == 0
                || r.exposed_days > r.last_day.checked_sub(book.started_day)?
                || r.last_day > self.chunks.get(&key)?.last_regen_day
                || !(days..=days * u64::from(DAILY_LIMIT)).contains(&r.load_days)
                || r.damage[0] > r.load_days
                || r.damage[1] > (r.load_days + days) / 2
                || r.damage[1] > days * u64::from(DAILY_LIMIT.div_ceil(2))
            {
                return None;
            }
            let t = totals.entry(key).or_insert([0u64; 2]);
            for (v, delta) in t.iter_mut().zip(r.damage) {
                *v = v.checked_add(delta)?;
            }
        }
        Some(totals)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn camp() -> (WorldV3, u64) {
        let mut w = WorldV3::canonical_v20(1);
        let site = w.establish_settlement(1, "Camp").unwrap();
        w.gather(1, Resource::Food, 50).unwrap();
        w.deposit(1, site, Resource::Food, 50).unwrap();
        (w, site)
    }

    #[test]
    fn actual_spoilage_reduces_only_local_habitat_and_preserves_goods() {
        let (mut w, id) = camp();
        let mut off = w.clone();
        let old = off.hash().unwrap();
        off.set_waste_pressure(false).unwrap();
        assert_eq!(old, off.hash().unwrap());
        w.set_waste_pressure(true).unwrap();
        w.advance(30, u32::MAX).unwrap();
        off.advance(30, u32::MAX).unwrap();
        let r = w.waste_exposure(id).unwrap();
        assert!(r.exposed_days > 0 && r.damage.iter().all(|n| *n > 0));
        assert_eq!(w.processing_totals_v6(), off.processing_totals_v6());
        assert_eq!(w.goods_stock_v6(id), off.goods_stock_v6(id));
        let here = Position::ORIGIN.chunk();
        let a = w.ecology_snapshot_v9(here).unwrap();
        let b = off.ecology_snapshot_v9(here).unwrap();
        assert!(a.vegetation < b.vegetation && a.wildlife_support < b.wildlife_support);
        assert!(a.effective_capacity[0] < b.effective_capacity[0]);
        let far = ChunkCoord { x: -61, y: 12 };
        assert_eq!(w.ecology_snapshot_v9(far), off.ecology_snapshot_v9(far));
        assert!(w.valid());
        w.set_waste_pressure(false).unwrap();
        w.advance(20, u32::MAX).unwrap();
        assert_eq!(w.waste_exposure(id), Some(r));
        assert!(w.ecology_snapshot_v9(here).unwrap().vegetation > a.vegetation);
        w.set_waste_pressure(true).unwrap();
        w.advance(1, u32::MAX).unwrap();
        assert_eq!(
            w.waste_exposure(id).unwrap().exposed_days,
            r.exposed_days + 1
        );
    }

    #[test]
    fn waste_replay_across_partial_days_and_invalid_provenance() {
        let (mut w, id) = camp();
        w.set_waste_pressure(true).unwrap();
        let mut split = w.clone();
        w.advance(30, u32::MAX).unwrap();
        let mut p = split.advance(30, 1).unwrap();
        assert_eq!(split.set_waste_pressure(false), Err(V3Error::Busy));
        while p.pending_days > 0 {
            split = WorldV3::from_compact_v20(&split.to_compact_v20().unwrap()).unwrap();
            p = split.advance(0, 17).unwrap();
        }
        assert_eq!(w.hash().unwrap(), split.hash().unwrap());
        assert_eq!(
            WorldV3::from_json(&w.to_json().unwrap()).unwrap().hash(),
            w.hash()
        );
        for n in 0..4 {
            let mut forged = w.clone();
            let book = forged.waste_v1.as_mut().unwrap();
            let record = book.sites.get_mut(&id).unwrap();
            match n {
                0 => record.load_days = u64::MAX,
                1 => record.damage[0] = u64::MAX,
                2 => record.last_day = u32::MAX,
                _ => {
                    book.sites.clear();
                }
            }
            assert!(matches!(
                WorldV3::from_json(&forged.to_json().unwrap()),
                Err(V3Error::BadSave)
            ));
        }
        let mut older = WorldV3::canonical_v19(1);
        assert_eq!(older.set_waste_pressure(true), Err(V3Error::Invalid));
    }
}
