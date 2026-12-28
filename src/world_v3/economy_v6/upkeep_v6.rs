//! Actual condition, repair and dismantle transactions for the two existing
//! primitive structures. A degraded building still occupies its site and
//! physical storage; reduced usable capacity blocks deposits, never deletes stock.
use super::*;
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BuildingConditionV6 {
    pub durability: u8,
    pub built_day: u32,
    pub last_inspection: u32,
    pub material: [u32; 6],
    pub repairs: u32,
}
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StructureConditionsV6 {
    pub shelter: Option<BuildingConditionV6>,
    pub storage: Option<BuildingConditionV6>,
}
impl StructureConditionsV6 {
    fn get(&self, kind: StructureKind) -> Option<&BuildingConditionV6> {
        match kind {
            StructureKind::BasicShelter => self.shelter.as_ref(),
            StructureKind::BasicStorage => self.storage.as_ref(),
        }
    }
    fn get_mut(&mut self, kind: StructureKind) -> &mut Option<BuildingConditionV6> {
        match kind {
            StructureKind::BasicShelter => &mut self.shelter,
            StructureKind::BasicStorage => &mut self.storage,
        }
    }
}
impl RecipeV6 {
    pub fn repair_kind(self) -> Option<StructureKind> {
        match self {
            Self::RepairShelter => Some(StructureKind::BasicShelter),
            Self::RepairStorage => Some(StructureKind::BasicStorage),
            _ => None,
        }
    }
    pub fn demolition_kind(self) -> Option<StructureKind> {
        match self {
            Self::DemolishShelter => Some(StructureKind::BasicShelter),
            Self::DemolishStorage => Some(StructureKind::BasicStorage),
            _ => None,
        }
    }
    pub fn structural_job(self) -> bool {
        self.repair_kind().is_some() || self.demolition_kind().is_some()
    }
}
impl WorldV3 {
    pub fn condition_v6(&self, id: u64, kind: StructureKind) -> Option<&BuildingConditionV6> {
        self.economy_v6.as_ref()?.conditions.get(&id)?.get(kind)
    }
    pub fn structural_totals_v6(&self) -> Option<([u64; 6], [u64; 6], [u64; 6])> {
        self.economy_v6
            .as_ref()
            .map(|e| (e.structural_inputs, e.salvaged_raw, e.unsalvaged_raw))
    }
    pub(in crate::world_v3) fn initialize_conditions_v6(
        &self,
        e: &mut EconomyV6,
    ) -> Result<(), V3Error> {
        for s in self.settlements.values() {
            for kind in [StructureKind::BasicShelter, StructureKind::BasicStorage] {
                let built = match kind {
                    StructureKind::BasicShelter => s.has_shelter(),
                    StructureKind::BasicStorage => s.has_storage(),
                };
                if built {
                    let material = kind.recipe();
                    *e.conditions.entry(s.id()).or_default().get_mut(kind) =
                        Some(BuildingConditionV6 {
                            durability: 100,
                            built_day: self.day,
                            last_inspection: self.day,
                            material,
                            repairs: 0,
                        });
                    for (i, v) in material.into_iter().enumerate() {
                        e.structural_inputs[i] = e.structural_inputs[i]
                            .checked_add(u64::from(v))
                            .ok_or(V3Error::Overflow)?;
                    }
                }
            }
        }
        if (0..6).any(|i| e.structural_inputs[i] > self.consumed[i]) {
            return Err(V3Error::BadSave);
        }
        Ok(())
    }
    pub(in crate::world_v3) fn record_built_v6(
        &mut self,
        id: u64,
        kind: StructureKind,
        material: [u32; 6],
        day: u32,
    ) {
        if let Some(e) = &mut self.economy_v6 {
            let slot = e.conditions.entry(id).or_default().get_mut(kind);
            assert!(slot.is_none(), "duplicate completed structure");
            *slot = Some(BuildingConditionV6 {
                durability: 100,
                built_day: day,
                last_inspection: day,
                material,
                repairs: 0,
            });
            for (i, v) in material.into_iter().enumerate() {
                e.structural_inputs[i] += u64::from(v);
            }
        }
    }
    pub(in crate::world_v3) fn usable_shelter_v6(&self, id: u64) -> bool {
        self.settlements
            .get(&id)
            .is_some_and(Settlement::has_shelter)
            && self.economy_v6.as_ref().is_none_or(|_| {
                self.condition_v6(id, StructureKind::BasicShelter)
                    .is_some_and(|c| c.durability >= 20)
            })
    }
    pub(in crate::world_v3) fn usable_storage_v6(&self, id: u64) -> bool {
        self.settlements
            .get(&id)
            .is_some_and(Settlement::has_storage)
            && self.economy_v6.as_ref().is_none_or(|_| {
                self.condition_v6(id, StructureKind::BasicStorage)
                    .is_some_and(|c| c.durability >= 30)
            })
    }
    pub(in crate::world_v3) fn deposit_capacity_v6(&self, id: u64) -> u32 {
        let Some(s) = self.settlements.get(&id) else {
            return 0;
        };
        if let Some(e) = &self.economy_v6 {
            let demolition = e.local.get(&id).is_some_and(|ids| {
                ids.iter()
                    .any(|k| e.jobs[k].recipe == RecipeV6::DemolishStorage)
            });
            if demolition {
                let reserve = self
                    .condition_v6(id, StructureKind::BasicStorage)
                    .map_or(0, |c| Self::salvage_amount(c).iter().sum::<u32>());
                return 100u32.saturating_sub(reserve);
            }
            if s.has_storage() && !self.usable_storage_v6(id) {
                return 100;
            }
        }
        s.capacity()
    }
    pub(in crate::world_v3) fn condition_tick_v6(&mut self, id: u64, day: u32) {
        let Some(e) = &mut self.economy_v6 else {
            return;
        };
        let Some(buildings) = e.conditions.get_mut(&id) else {
            return;
        };
        let chunk = self.settlements[&id].position().chunk();
        let weather = weather_for_terrain(
            self.seed,
            chunk,
            day,
            local_terrain_v1::terrain_from(self.seed, self.local_terrain_v1.as_ref(), chunk),
        );
        for (kind, c) in [
            (StructureKind::BasicShelter, &mut buildings.shelter),
            (StructureKind::BasicStorage, &mut buildings.storage),
        ] {
            let Some(c) = c else {
                continue;
            };
            if c.last_inspection >= day {
                continue;
            }
            c.last_inspection = day;
            let age_period = if kind == StructureKind::BasicShelter {
                7
            } else {
                14
            };
            let wear = u8::from((u64::from(day) + id).is_multiple_of(age_period))
                + if weather.storm {
                    if kind == StructureKind::BasicShelter {
                        3
                    } else {
                        2
                    }
                } else {
                    0
                }
                + u8::from(weather.rainfall_mm > 30 && kind == StructureKind::BasicShelter);
            c.durability = c.durability.saturating_sub(wear);
        }
    }
    fn salvage_amount(c: &BuildingConditionV6) -> [u32; 6] {
        c.material
            .map(|v| ((u64::from(v) * u64::from(c.durability)) / 200) as u32)
    }
    pub(in crate::world_v3) fn special_job_allowed_v6(
        &self,
        settlement: u64,
        recipe: RecipeV6,
    ) -> Result<(), V3Error> {
        if let Some(kind) = recipe.repair_kind() {
            let c = self
                .condition_v6(settlement, kind)
                .ok_or(V3Error::Invalid)?;
            if c.durability == 100 {
                return Err(V3Error::Invalid);
            }
        }
        if let Some(kind) = recipe.demolition_kind() {
            let c = self
                .condition_v6(settlement, kind)
                .ok_or(V3Error::Invalid)?;
            let cap = if kind == StructureKind::BasicStorage {
                100
            } else {
                self.settlements[&settlement].capacity()
            };
            let used = u64::from(self.raw_storage_used_v6(settlement))
                + u64::from(self.economy_storage_mass_v6(settlement));
            let salvage = Self::salvage_amount(c)
                .iter()
                .map(|v| u64::from(*v))
                .sum::<u64>();
            if used + salvage > u64::from(cap) {
                return Err(V3Error::Capacity);
            }
        }
        // A single active repair/demolition may target a structure, never both.
        if let Some(e) = &self.economy_v6 {
            let target = recipe.repair_kind().or_else(|| recipe.demolition_kind());
            if let Some(kind) = target {
                let conflicting = e.local.get(&settlement).is_some_and(|ids| {
                    ids.iter().any(|id| {
                        let r = e.jobs[id].recipe;
                        r != recipe && r.repair_kind().or_else(|| r.demolition_kind()) == Some(kind)
                    })
                });
                if conflicting {
                    return Err(V3Error::Invalid);
                }
            }
        }
        Ok(())
    }
    pub(in crate::world_v3) fn structural_completion_ready_v6(&self, id: u64) -> bool {
        let j = &self.economy_v6.as_ref().unwrap().jobs[&id];
        if j.recipe.repair_kind().is_some() {
            return self
                .condition_v6(j.settlement, j.recipe.repair_kind().unwrap())
                .is_some();
        }
        j.recipe.demolition_kind().is_none()
            || self.special_job_allowed_v6(j.settlement, j.recipe).is_ok()
    }
    pub(in crate::world_v3) fn complete_structural_job_v6(
        &mut self,
        id: u64,
    ) -> Result<(), V3Error> {
        let e = self.economy_v6.as_ref().unwrap();
        let j = e.jobs[&id].clone();
        let kind = j
            .recipe
            .repair_kind()
            .or_else(|| j.recipe.demolition_kind())
            .ok_or(V3Error::Invalid)?;
        let mut building = self
            .condition_v6(j.settlement, kind)
            .ok_or(V3Error::BadSave)?
            .clone();
        let mut inputs = e.structural_inputs;
        let mut salvaged = e.salvaged_raw;
        let mut unsalvaged = e.unsalvaged_raw;
        let mut processed = e.raw_processed;
        let mut created = e.created;
        let mut stock = e.stores.get(&j.settlement).cloned().unwrap_or_default();
        let mut consumed = self.consumed;
        let repaired = j.recipe.repair_kind().is_some();
        if repaired {
            // Replacement parts become actual retained structure material;
            // corresponding worn old material is removed and recorded as waste.
            for (i, v) in j.raw.iter().copied().enumerate() {
                inputs[i] = inputs[i]
                    .checked_add(u64::from(v))
                    .ok_or(V3Error::Overflow)?;
                consumed[i] = consumed[i]
                    .checked_add(u64::from(v))
                    .ok_or(V3Error::Overflow)?;
                let removed = building.material[i].min(v);
                building.material[i] = building.material[i] - removed + v;
                unsalvaged[i] = unsalvaged[i]
                    .checked_add(u64::from(removed))
                    .ok_or(V3Error::Overflow)?;
            }
            building.durability = building.durability.saturating_add(35).min(100);
            building.repairs = building.repairs.saturating_add(1);
        } else {
            self.special_job_allowed_v6(j.settlement, j.recipe)?;
            let amount = Self::salvage_amount(&building);
            for (i, v) in amount.iter().copied().enumerate() {
                let discarded = building.material[i] - v;
                salvaged[i] = salvaged[i]
                    .checked_add(u64::from(v))
                    .ok_or(V3Error::Overflow)?;
                unsalvaged[i] = unsalvaged[i]
                    .checked_add(u64::from(discarded))
                    .ok_or(V3Error::Overflow)?;
                if v == 0 {
                    continue;
                }
                // Historic structural inputs are already in old consumed ledger.
                // Recovered material crosses to goods only once, not a second raw consumption.
                processed[i] = processed[i]
                    .checked_add(u64::from(v))
                    .ok_or(V3Error::Overflow)?;
                let good = match i {
                    2 => GoodV6::WoodOffcut,
                    3 => GoodV6::StoneRubble,
                    4 => GoodV6::FiberResidue,
                    _ => return Err(V3Error::BadSave),
                };
                stock.quantities[good.index()] = stock.quantities[good.index()]
                    .checked_add(v)
                    .ok_or(V3Error::Overflow)?;
                created[good.index()] = created[good.index()]
                    .checked_add(u64::from(v))
                    .ok_or(V3Error::Overflow)?;
            }
            self.remove_structure_v6(j.settlement, kind)?;
        }
        let e = self.economy_v6.as_mut().unwrap();
        *e.conditions.get_mut(&j.settlement).unwrap().get_mut(kind) = repaired.then_some(building);
        e.structural_inputs = inputs;
        e.salvaged_raw = salvaged;
        e.unsalvaged_raw = unsalvaged;
        e.raw_processed = processed;
        e.created = created;
        e.stores.insert(j.settlement, stock);
        self.consumed = consumed;
        e.remove_open(id);
        let j = e.jobs.get_mut(&id).unwrap();
        j.state = ProcessingStateV6::Completed;
        j.progress = j.required;
        j.raw = [0; 6];
        j.goods = [0; GOODS_COUNT];
        Ok(())
    }
}
impl EconomyV6 {
    pub(super) fn valid_conditions(&self, w: &WorldV3, latest: u32) -> bool {
        if self.conditions.len() > w.settlements.len()
            || self
                .conditions
                .keys()
                .any(|id| !w.settlements.contains_key(id))
        {
            return false;
        }
        let mut remaining = [0u64; 6];
        for (&id, s) in &w.settlements {
            let cond = self.conditions.get(&id);
            for kind in [StructureKind::BasicShelter, StructureKind::BasicStorage] {
                let built = match kind {
                    StructureKind::BasicShelter => s.has_shelter(),
                    StructureKind::BasicStorage => s.has_storage(),
                };
                let c = cond.and_then(|x| x.get(kind));
                if built != c.is_some() {
                    return false;
                }
                if let Some(c) = c {
                    if c.durability > 100
                        || c.built_day > c.last_inspection
                        || c.last_inspection > latest
                        || c.material != kind.recipe()
                    {
                        return false;
                    }
                    for (i, v) in c.material.iter().enumerate() {
                        remaining[i] += u64::from(*v);
                    }
                }
            }
        }
        for i in 0..6 {
            if remaining[i]
                .checked_add(self.salvaged_raw[i])
                .and_then(|x| x.checked_add(self.unsalvaged_raw[i]))
                != Some(self.structural_inputs[i])
                || self.salvaged_raw[i] > self.raw_processed[i]
                || self.raw_processed[i]
                    .checked_add(self.raw_spoiled[i])
                    .and_then(|x| x.checked_add(remaining[i]))
                    .and_then(|x| x.checked_add(self.unsalvaged_raw[i]))
                    .is_none_or(|v| v > w.consumed[i])
            {
                return false;
            }
        }
        self.jobs
            .values()
            .filter(|j| j.state == ProcessingStateV6::Open && j.recipe.structural_job())
            .all(|j| {
                w.condition_v6(
                    j.settlement,
                    j.recipe
                        .repair_kind()
                        .or_else(|| j.recipe.demolition_kind())
                        .unwrap(),
                )
                .is_some()
            })
    }
}
