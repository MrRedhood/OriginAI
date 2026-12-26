//! Bounded primitive clean-water and camp heat services. These are fictional
//! normalized game balances, not real-world purification or combustion advice.
use super::*;
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UtilityV6 {
    pub last_heat_day: u32,
    pub heat_jobs: u32,
    pub treatment_jobs: u32,
}
impl WorldV3 {
    pub fn utilities_v6(&self, settlement: u64) -> Option<UtilityV6> {
        let e = self.economy_v6.as_ref()?;
        self.settlements
            .contains_key(&settlement)
            .then(|| e.utilities.get(&settlement).cloned().unwrap_or_default())
    }
    pub fn potable_consumed_v6(&self) -> u64 {
        self.economy_v6.as_ref().map_or(0, |e| e.potable_consumed)
    }
    pub(in crate::world_v3) fn drink_potable_v6(&mut self, actor: u64) -> Result<bool, V3Error> {
        let Some(e) = &mut self.economy_v6 else {
            return Ok(false);
        };
        let i = GoodV6::PotableWater.index();
        let Some(g) = e.personal.get_mut(&actor) else {
            return Ok(false);
        };
        if g[i] == 0 {
            return Ok(false);
        }
        let consumed = e.potable_consumed.checked_add(1).ok_or(V3Error::Overflow)?;
        let used = e.used[i].checked_add(1).ok_or(V3Error::Overflow)?;
        g[i] -= 1;
        e.used[i] = used;
        e.potable_consumed = consumed;
        Ok(true)
    }
    pub(in crate::world_v3) fn water_risk_v6(
        &self,
        id: u64,
        day: u32,
        fresh_raw_water: bool,
    ) -> u8 {
        if self.economy_v6.is_none() || !fresh_raw_water {
            return 0;
        }
        let c = self.entities[&id].position.chunk();
        let weather = weather_for(self.seed, c, day);
        let terrain = terrain_for(self.seed, c);
        u8::from(matches!(
            terrain,
            Terrain::Wetlands | Terrain::Rivers | Terrain::Coast
        )) * 2
            + u8::from(weather.rainfall_mm >= 30)
            + u8::from(weather.drought)
    }
    pub(in crate::world_v3) fn heated_member_v6(&self, id: u64, day: u32) -> bool {
        let Some(e) = &self.economy_v6 else {
            return false;
        };
        self.memberships.get(&id).is_some_and(|s| {
            self.member_at_economy(id, *s)
                && e.utilities.get(s).is_some_and(|u| {
                    u.heat_jobs > 0
                        && day > u.last_heat_day
                        && day <= u.last_heat_day.saturating_add(2)
                })
        })
    }
    pub(super) fn utility_job_allowed_v6(&self, id: u64, recipe: RecipeV6, day: u32) -> bool {
        if recipe != RecipeV6::HeatCamp {
            return true;
        }
        self.economy_v6.as_ref().is_some_and(|e| {
            e.utilities
                .get(&id)
                .is_none_or(|u| u.heat_jobs == 0 || day > u.last_heat_day.saturating_add(2))
        })
    }
    pub(super) fn record_utility_job_v6(&mut self, id: u64, r: RecipeV6, day: u32) {
        if !matches!(r, RecipeV6::TreatWater | RecipeV6::HeatCamp) {
            return;
        }
        let e = self.economy_v6.as_mut().unwrap();
        let u = e.utilities.entry(id).or_default();
        match r {
            RecipeV6::TreatWater => u.treatment_jobs += 1,
            RecipeV6::HeatCamp => {
                u.heat_jobs += 1;
                u.last_heat_day = day;
            }
            _ => unreachable!(),
        }
    }
}
impl EconomyV6 {
    pub(super) fn valid_utilities(&self, w: &WorldV3, latest: u32) -> bool {
        if self.utilities.len() > w.settlements.len()
            || self.potable_consumed.checked_add(w.sanitation_spent_v9())
                != Some(self.used[GoodV6::PotableWater.index()])
        {
            return false;
        }
        let mut totals: BTreeMap<u64, (u32, u32)> = BTreeMap::new();
        for j in self
            .jobs
            .values()
            .filter(|j| j.state == ProcessingStateV6::Completed)
        {
            match j.recipe {
                RecipeV6::TreatWater => totals.entry(j.settlement).or_default().0 += 1,
                RecipeV6::HeatCamp => totals.entry(j.settlement).or_default().1 += 1,
                _ => (),
            }
        }
        if totals.len() != self.utilities.len() {
            return false;
        }
        self.utilities.iter().all(|(&id, u)| {
            w.settlements.contains_key(&id)
                && totals.get(&id) == Some(&(u.treatment_jobs, u.heat_jobs))
                && u.last_heat_day <= latest
                && (u.heat_jobs > 0) == (u.last_heat_day > 0)
        })
    }
}
