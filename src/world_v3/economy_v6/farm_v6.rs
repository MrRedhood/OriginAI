//! One bounded primitive seed-bearing crop plot per established settlement.
//! Generic forage/seed and game yield constants are a provisional simulation
//! abstraction, not a species-specific OriginFall resource catalog.
use super::*;
const GROWTH_TARGET: u16 = 20;
const MAX_CROP_YIELD: u32 = 18;
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FarmPlotV6 {
    pub planted_day: u32,
    pub last_growth_day: u32,
    pub growth: u16,
    pub moisture: u8,
    pub health: u8,
    pub fertility: u8,
    pub irrigated: u32,
    pub dry_days: u16,
}
impl FarmPlotV6 {
    pub fn ripe(&self) -> bool {
        self.growth >= GROWTH_TARGET && self.health > 0
    }
    pub fn yield_units(&self) -> u32 {
        if self.ripe() {
            (MAX_CROP_YIELD * u32::from(self.health) * u32::from(self.fertility) / 10_000).max(1)
        } else {
            0
        }
    }
}
impl RecipeV6 {
    pub fn farm_job(self) -> bool {
        matches!(self, Self::PlantCrop | Self::HarvestCrop)
    }
}
impl WorldV3 {
    pub fn farm_plot_v6(&self, id: u64) -> Option<&FarmPlotV6> {
        self.economy_v6.as_ref()?.farms.get(&id)
    }
    pub fn agriculture_totals_v6(&self) -> Option<(u64, u64, u64, u64)> {
        self.economy_v6.as_ref().map(|e| {
            (
                e.sown_seeds,
                e.failed_crops,
                e.cultivated_food,
                e.irrigation_water,
            )
        })
    }
    pub(in crate::world_v3) fn cultivated_food_v6(&self) -> u64 {
        self.economy_v6.as_ref().map_or(0, |e| e.cultivated_food)
    }
    pub(in crate::world_v3) fn field_fertility_v6(&self, id: u64) -> Option<u8> {
        match terrain_for(self.seed, self.settlements.get(&id)?.position().chunk()) {
            Terrain::Plains => Some(85),
            Terrain::Forest => Some(70),
            Terrain::Hills => Some(60),
            Terrain::Coast => Some(55),
            _ => None,
        }
    }
    fn field_storage_room_v6(&self, id: u64) -> u32 {
        self.deposit_capacity_v6(id)
            .saturating_sub(self.raw_storage_used_v6(id))
            .saturating_sub(self.economy_storage_mass_v6(id))
    }
    pub(super) fn farm_job_allowed_v6(&self, id: u64, r: RecipeV6) -> Result<(), V3Error> {
        match r {
            RecipeV6::SelectSeed | RecipeV6::PlantCrop if self.field_fertility_v6(id).is_none() => {
                Err(V3Error::Invalid)
            }
            RecipeV6::PlantCrop if self.farm_plot_v6(id).is_some() => Err(V3Error::Invalid),
            RecipeV6::HarvestCrop => {
                let plot = self
                    .farm_plot_v6(id)
                    .filter(|p| p.ripe())
                    .ok_or(V3Error::Invalid)?;
                if self.field_storage_room_v6(id) < plot.yield_units() {
                    Err(V3Error::Capacity)
                } else {
                    Ok(())
                }
            }
            _ => Ok(()),
        }
    }
    pub(super) fn farm_ready_v6(&self, id: u64) -> bool {
        let j = &self.economy_v6.as_ref().unwrap().jobs[&id];
        self.farm_job_allowed_v6(j.settlement, j.recipe).is_ok()
    }
    pub(super) fn complete_farm_job_v6(&mut self, id: u64, day: u32) -> Result<(), V3Error> {
        let e = self.economy_v6.as_ref().unwrap();
        let j = e.jobs[&id].clone();
        self.farm_job_allowed_v6(j.settlement, j.recipe)?;
        let food = Resource::Food.index();
        let seed = GoodV6::CropSeed.index();
        let mut result = 0;
        match j.recipe {
            RecipeV6::PlantCrop => {
                let used = e.used[seed].checked_add(1).ok_or(V3Error::Overflow)?;
                let sown = e.sown_seeds.checked_add(1).ok_or(V3Error::Overflow)?;
                let (fertility, soil) = self.prepare_soil_plant_v20(j.settlement, day)?;
                let e = self.economy_v6.as_mut().unwrap();
                e.used[seed] = used;
                e.sown_seeds = sown;
                e.farms.insert(
                    j.settlement,
                    FarmPlotV6 {
                        planted_day: day,
                        last_growth_day: day,
                        growth: 0,
                        moisture: 60,
                        health: 100,
                        fertility,
                        irrigated: 0,
                        dry_days: 0,
                    },
                );
                if let Some(r) = soil {
                    self.commit_soil_v20(r);
                }
            }
            RecipeV6::HarvestCrop => {
                result = self.farm_plot_v6(j.settlement).unwrap().yield_units();
                let soil = self.prepare_soil_harvest_v20(j.settlement, day, result)?;
                let total = e
                    .cultivated_food
                    .checked_add(u64::from(result))
                    .ok_or(V3Error::Overflow)?;
                let gathered = self.gathered[food]
                    .checked_add(u64::from(result))
                    .ok_or(V3Error::Overflow)?;
                self.return_raw_v6(j.settlement, [result, 0, 0, 0, 0, 0])?;
                self.gathered[food] = gathered;
                let e = self.economy_v6.as_mut().unwrap();
                e.cultivated_food = total;
                e.farms.remove(&j.settlement);
                if let Some(r) = soil {
                    self.commit_soil_v20(r);
                }
            }
            _ => return Err(V3Error::Invalid),
        }
        let e = self.economy_v6.as_mut().unwrap();
        e.remove_open(id);
        let j = e.jobs.get_mut(&id).unwrap();
        j.state = ProcessingStateV6::Completed;
        j.progress = j.required;
        j.raw = [0; 6];
        j.goods = [0; GOODS_COUNT];
        j.result_units = result;
        Ok(())
    }
    pub(super) fn fail_farm_v6(&mut self, id: u64, day: u32) -> Result<(), V3Error> {
        let soil = self.prepare_soil_failed_crop_v20(id, day)?;
        // Losing a standing crop does not delete any inventory. A previously
        // reserved harvest has no materials to return; cancel it and release its worker.
        let pending = self
            .economy_v6
            .as_ref()
            .unwrap()
            .local
            .get(&id)
            .and_then(|ids| {
                ids.iter().find(|k| {
                    self.economy_v6.as_ref().unwrap().jobs[k].recipe == RecipeV6::HarvestCrop
                })
            })
            .copied();
        let e = self.economy_v6.as_mut().unwrap();
        let failed_crops = e.failed_crops.checked_add(1).ok_or(V3Error::Overflow)?;
        e.farms.remove(&id);
        e.failed_crops = failed_crops;
        if let Some(job) = pending {
            e.remove_open(job);
            let j = e.jobs.get_mut(&job).unwrap();
            j.state = ProcessingStateV6::Cancelled;
            j.raw = [0; 6];
            j.goods = [0; GOODS_COUNT];
        }
        if let Some(r) = soil {
            self.commit_soil_v20(r);
        }
        Ok(())
    }
    pub(super) fn farm_tick_v6(&mut self, id: u64, day: u32) -> Result<(), V3Error> {
        let Some(mut p) = self.farm_plot_v6(id).cloned() else {
            return Ok(());
        };
        if p.last_growth_day >= day {
            return Ok(());
        }
        p.last_growth_day = day;
        if p.ripe() {
            // Mature produce remains on the plot while workers/storage are unavailable.
            // Decay has no direct dependency on whether the camera is watching.
            if day.saturating_sub(p.planted_day) > 90 && day.is_multiple_of(3) {
                p.health = p.health.saturating_sub(2);
            }
        } else {
            let wx = weather_for(self.seed, self.settlements[&id].position().chunk(), day);
            let loss = if wx.drought { 12 } else { 6 };
            p.moisture = p
                .moisture
                .saturating_add((wx.rainfall_mm / 2).min(40) as u8)
                .min(100)
                .saturating_sub(loss);
            // Retain four water units as a minimal emergency communal reserve;
            // irrigation is actual consumption from existing owned stock.
            if p.moisture < 35 && self.settlements[&id].stock(Resource::Water) > 4 {
                let new_total = self
                    .economy_v6
                    .as_ref()
                    .unwrap()
                    .irrigation_water
                    .checked_add(1)
                    .ok_or(V3Error::Overflow)?;
                self.spoil_raw_v6(id, Resource::Water, 1)?;
                self.economy_v6.as_mut().unwrap().irrigation_water = new_total;
                p.irrigated += 1;
                p.moisture = p.moisture.saturating_add(30).min(100);
                let mut delta = [0; 6];
                delta[Resource::Water.index()] = 1;
                self.record_settlement_consumption_v6(id, day, delta);
            }
            if p.moisture < 25 {
                p.dry_days = p.dry_days.saturating_add(1);
                p.health = p.health.saturating_sub(4);
            }
            if wx.temperature_deci_c < 0 || wx.temperature_deci_c > 400 {
                p.health = p.health.saturating_sub(2);
            }
            if wx.storm {
                p.health = p.health.saturating_sub(3);
            }
            if p.moisture >= 25 && (50..=350).contains(&wx.temperature_deci_c) && p.health > 0 {
                p.growth = (p.growth + 1).min(GROWTH_TARGET);
            }
            if day - p.planted_day > 120 {
                p.health = 0;
            }
        }
        if p.health == 0 {
            self.fail_farm_v6(id, day)?;
        } else {
            self.economy_v6.as_mut().unwrap().farms.insert(id, p);
        }
        Ok(())
    }
}
impl EconomyV6 {
    pub(super) fn valid_farms(&self, w: &WorldV3, latest: u32) -> bool {
        if self.farms.len() > w.settlements.len()
            || self.sown_seeds != self.used[GoodV6::CropSeed.index()]
            || self.irrigation_water > w.consumed[Resource::Water.index()]
        {
            return false;
        }
        let mut sown = 0;
        let mut harvested = 0;
        let mut food = 0u64;
        for j in self.jobs.values() {
            if j.state == ProcessingStateV6::Completed {
                if j.recipe == RecipeV6::PlantCrop {
                    sown += 1;
                }
                if j.recipe == RecipeV6::HarvestCrop {
                    if !(1..=MAX_CROP_YIELD).contains(&j.result_units) {
                        return false;
                    }
                    harvested += 1;
                    food += u64::from(j.result_units);
                } else if j.result_units != 0 {
                    return false;
                }
            } else if j.result_units != 0 {
                return false;
            }
            if j.state == ProcessingStateV6::Open
                && j.recipe == RecipeV6::HarvestCrop
                && self.farms.get(&j.settlement).is_none_or(|p| !p.ripe())
            {
                return false;
            }
        }
        let live = self.farms.len() as u64;
        if sown != self.sown_seeds
            || self.failed_crops.checked_add(harvested + live) != Some(sown)
            || food != self.cultivated_food
        {
            return false;
        }
        self.farms.iter().all(|(&id, p)| {
            w.valid_plot_fertility_v20(id, p)
                && p.planted_day <= p.last_growth_day
                && p.last_growth_day <= latest
                && p.growth <= GROWTH_TARGET
                && p.moisture <= 100
                && (1..=100).contains(&p.health)
                && p.irrigated <= p.last_growth_day - p.planted_day
                && u32::from(p.dry_days) <= p.last_growth_day - p.planted_day
        })
    }
}
