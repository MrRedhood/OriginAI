//! Version 6 primitive economy kernel. Distinct processed goods are conserved
//! in integer abstract mass units; six legacy raw ledgers are unchanged.
//! Recipes are transparent early-game balancing, not engineering instructions.
use super::*;
mod barter_v6;
mod farm_v6;
pub use barter_v6::{BarterAssetV6, BarterBookV6, BarterLegV6, BarterOfferV6, BarterStatusV6};
mod utilities_v6;
pub use utilities_v6::UtilityV6;
mod upkeep_v6;
pub use farm_v6::FarmPlotV6;
pub use upkeep_v6::{BuildingConditionV6, StructureConditionsV6};
pub const GOODS_COUNT: usize = 15;
const JOB_LIMIT: usize = 20_000;
const LOCAL_JOB_LIMIT: usize = 8;
const LEASE_DAYS: u32 = 4;
const TOOL_USES: u32 = 8;
type Goods = [u32; GOODS_COUNT];
pub type ProcessingTotalsV6 = ([u64; 6], [u64; 6], [u64; GOODS_COUNT], [u64; GOODS_COUNT]);
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum GoodV6 {
    HandTool,
    SplitTimber,
    WoodOffcut,
    DressedStone,
    StoneRubble,
    Cordage,
    FiberResidue,
    ToolScrap,
    Fuel,
    Aggregate,
    OrganicWaste,
    Compost,
    CropSeed,
    PotableWater,
    Ash,
}
pub const GOODS_V6: [GoodV6; GOODS_COUNT] = [
    GoodV6::HandTool,
    GoodV6::SplitTimber,
    GoodV6::WoodOffcut,
    GoodV6::DressedStone,
    GoodV6::StoneRubble,
    GoodV6::Cordage,
    GoodV6::FiberResidue,
    GoodV6::ToolScrap,
    GoodV6::Fuel,
    GoodV6::Aggregate,
    GoodV6::OrganicWaste,
    GoodV6::Compost,
    GoodV6::CropSeed,
    GoodV6::PotableWater,
    GoodV6::Ash,
];
impl GoodV6 {
    pub fn mass(self) -> u32 {
        match self {
            Self::HandTool | Self::ToolScrap => 3,
            _ => 1,
        }
    }
    fn index(self) -> usize {
        self as usize
    }
}
fn mass(g: &Goods) -> u64 {
    g.iter()
        .enumerate()
        .map(|(i, v)| u64::from(*v) * u64::from(GOODS_V6[i].mass()))
        .sum()
}
fn units(g: &[(GoodV6, u32)]) -> Goods {
    let mut a = [0; GOODS_COUNT];
    for (k, v) in g {
        a[k.index()] = *v;
    }
    a
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum RecipeV6 {
    PrimitiveTool,
    SplitTimber,
    DressStone,
    TwistFiber,
    RecoverFuel,
    RecoverAggregate,
    Compost,
    RecoverToolParts,
    RepairShelter,
    RepairStorage,
    DemolishShelter,
    DemolishStorage,
    SelectSeed,
    PlantCrop,
    HarvestCrop,
    TreatWater,
    HeatCamp,
}
impl RecipeV6 {
    pub fn raw(self) -> [u32; 6] {
        match self {
            Self::PrimitiveTool => [0, 0, 1, 1, 1, 0],
            Self::TreatWater => [0, 2, 0, 0, 0, 0],
            Self::SelectSeed => [2, 0, 0, 0, 0, 0],
            Self::SplitTimber => [0, 0, 2, 0, 0, 0],
            Self::DressStone => [0, 0, 0, 2, 0, 0],
            Self::TwistFiber => [0, 0, 0, 0, 2, 0],
            Self::RepairShelter => [0, 0, 2, 1, 1, 0],
            Self::RepairStorage => [0, 0, 2, 2, 1, 0],
            _ => [0; 6],
        }
    }
    pub fn inputs(self) -> Goods {
        use GoodV6::*;
        match self {
            Self::RecoverFuel => units(&[(WoodOffcut, 2)]),
            Self::TreatWater | Self::HeatCamp => units(&[(Fuel, 1)]),
            Self::PlantCrop => units(&[(CropSeed, 1)]),
            Self::RecoverAggregate => units(&[(StoneRubble, 2)]),
            Self::Compost => units(&[(OrganicWaste, 2)]),
            Self::RecoverToolParts => units(&[(ToolScrap, 1)]),
            _ => [0; GOODS_COUNT],
        }
    }
    pub fn outputs(self) -> Goods {
        use GoodV6::*;
        match self {
            Self::PrimitiveTool => units(&[(HandTool, 1)]),
            Self::TreatWater => units(&[(PotableWater, 2), (Ash, 1)]),
            Self::HeatCamp => units(&[(Ash, 1)]),
            Self::SelectSeed => units(&[(CropSeed, 1), (OrganicWaste, 1)]),
            Self::PlantCrop | Self::HarvestCrop => [0; GOODS_COUNT],
            Self::SplitTimber => units(&[(SplitTimber, 1), (WoodOffcut, 1)]),
            Self::DressStone => units(&[(DressedStone, 1), (StoneRubble, 1)]),
            Self::TwistFiber => units(&[(Cordage, 1), (FiberResidue, 1)]),
            Self::RecoverFuel => units(&[(Fuel, 2)]),
            Self::RecoverAggregate => units(&[(Aggregate, 2)]),
            Self::Compost => units(&[(Compost, 2)]),
            Self::RecoverToolParts => {
                units(&[(WoodOffcut, 1), (StoneRubble, 1), (FiberResidue, 1)])
            }
            Self::RepairShelter
            | Self::RepairStorage
            | Self::DemolishShelter
            | Self::DemolishStorage => [0; GOODS_COUNT],
        }
    }
    pub fn labor(self) -> u32 {
        match self {
            Self::DressStone | Self::Compost | Self::RepairStorage | Self::DemolishStorage => 3,
            Self::RecoverFuel | Self::RecoverAggregate => 1,
            _ => 2,
        }
    }
    pub fn skill(self) -> u8 {
        match self {
            Self::PrimitiveTool | Self::RecoverFuel | Self::RecoverAggregate => 0,
            Self::DressStone => 2,
            _ => 1,
        }
    }
    pub fn needs_tool(self) -> bool {
        matches!(self, Self::SplitTimber | Self::DressStone)
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProcessingStateV6 {
    Open,
    Completed,
    Cancelled,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProcessingJobV6 {
    pub id: u64,
    pub settlement: u64,
    pub recipe: RecipeV6,
    pub state: ProcessingStateV6,
    pub priority: u8,
    pub posted_day: u32,
    pub progress: u32,
    pub required: u32,
    pub raw: [u32; 6],
    pub goods: Goods,
    pub worker: Option<u64>,
    pub lease_until: u32,
    pub refusals: u32,
    pub releases: u32,
    pub result_units: u32,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GoodsStockV6 {
    pub quantities: Goods,
    pub tool_uses: u32,
    pub food_exposure: u32,
    pub last_spoil_day: u32,
    pub spoiled_food: u64,
}
impl Default for GoodsStockV6 {
    fn default() -> Self {
        Self {
            quantities: [0; GOODS_COUNT],
            tool_uses: 0,
            food_exposure: 0,
            last_spoil_day: 0,
            spoiled_food: 0,
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EconomyV6 {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    barter: Option<BarterBookV6>,
    stores: BTreeMap<u64, GoodsStockV6>,
    utilities: BTreeMap<u64, UtilityV6>,
    potable_consumed: u64,
    farms: BTreeMap<u64, FarmPlotV6>,
    sown_seeds: u64,
    failed_crops: u64,
    cultivated_food: u64,
    irrigation_water: u64,
    personal: BTreeMap<u64, Goods>,
    next_job: u64,
    jobs: BTreeMap<u64, ProcessingJobV6>,
    local: BTreeMap<u64, BTreeSet<u64>>,
    leases: BTreeMap<u64, u64>,
    raw_processed: [u64; 6],
    raw_spoiled: [u64; 6],
    created: [u64; GOODS_COUNT],
    used: [u64; GOODS_COUNT],
    conditions: BTreeMap<u64, StructureConditionsV6>,
    structural_inputs: [u64; 6],
    salvaged_raw: [u64; 6],
    unsalvaged_raw: [u64; 6],
}
impl Default for EconomyV6 {
    fn default() -> Self {
        Self {
            stores: BTreeMap::new(),
            barter: None,
            utilities: BTreeMap::new(),
            potable_consumed: 0,
            farms: BTreeMap::new(),
            sown_seeds: 0,
            failed_crops: 0,
            cultivated_food: 0,
            irrigation_water: 0,
            personal: BTreeMap::new(),
            next_job: 1,
            jobs: BTreeMap::new(),
            local: BTreeMap::new(),
            leases: BTreeMap::new(),
            raw_processed: [0; 6],
            raw_spoiled: [0; 6],
            created: [0; GOODS_COUNT],
            used: [0; GOODS_COUNT],
            conditions: BTreeMap::new(),
            structural_inputs: [0; 6],
            salvaged_raw: [0; 6],
            unsalvaged_raw: [0; 6],
        }
    }
}
impl EconomyV6 {
    fn stock(&self, id: u64) -> Goods {
        self.stores
            .get(&id)
            .map_or([0; GOODS_COUNT], |s| s.quantities)
    }
    fn person(&self, id: u64) -> Goods {
        self.personal.get(&id).copied().unwrap_or([0; GOODS_COUNT])
    }
    fn local_reserved_mass(&self, id: u64) -> u64 {
        self.local
            .get(&id)
            .into_iter()
            .flatten()
            .map(|id| {
                let j = &self.jobs[id];
                j.raw.iter().map(|v| u64::from(*v)).sum::<u64>() + mass(&j.goods)
            })
            .sum()
    }
    fn tools_reserved(&self, id: u64) -> u32 {
        self.local
            .get(&id)
            .into_iter()
            .flatten()
            .filter(|id| self.jobs[id].worker.is_some() && self.jobs[id].recipe.needs_tool())
            .count() as u32
    }
    fn release(&mut self, actor: u64) {
        if let Some(id) = self.leases.remove(&actor) {
            let j = self.jobs.get_mut(&id).expect("lease");
            j.worker = None;
            j.lease_until = 0;
            j.releases = j.releases.saturating_add(1);
        }
    }
    fn remove_open(&mut self, id: u64) {
        let j = &self.jobs[&id];
        let settlement = j.settlement;
        if let Some(actor) = j.worker {
            self.release(actor);
        }
        if let Some(ids) = self.local.get_mut(&settlement) {
            ids.remove(&id);
            if ids.is_empty() {
                self.local.remove(&settlement);
            }
        }
    }
    fn open_allowed(&self, id: u64, recipe: RecipeV6) -> bool {
        self.jobs.len() < JOB_LIMIT
            && self.local.get(&id).is_none_or(|s| {
                s.len() < LOCAL_JOB_LIMIT && !s.iter().any(|k| self.jobs[k].recipe == recipe)
            })
    }
    fn valid(&self, w: &WorldV3, latest: u32, raw: &mut [u64; 6]) -> bool {
        if self.jobs.len() > JOB_LIMIT
            || self.next_job != self.jobs.len() as u64 + 1
            || self.stores.len() > w.settlements.len()
            || self.personal.len() > w.entities.len()
        {
            return false;
        }
        let mut counted = [0u64; GOODS_COUNT];
        counted[GoodV6::PotableWater.index()] = w.sanitation_reserved_total_v9();
        for (&id, s) in &self.stores {
            let Some(settlement) = w.settlements.get(&id) else {
                return false;
            };
            if s.last_spoil_day > latest
                || s.food_exposure > 20
                || s.spoiled_food > self.raw_spoiled[Resource::Food.index()]
                || s.tool_uses.div_ceil(TOOL_USES) != s.quantities[GoodV6::HandTool.index()]
                || mass(&s.quantities) > u64::from(settlement.capacity())
            {
                return false;
            }
            for (i, v) in s.quantities.iter().enumerate() {
                counted[i] += u64::from(*v);
            }
        }
        for (&id, g) in &self.personal {
            let Some(e) = w.entities.get(&id) else {
                return false;
            };
            if g[GoodV6::HandTool.index()] != 0
                || mass(g) + u64::from(e.total()) + u64::from(w.cargo_mass_v10(id))
                    > u64::from(INVENTORY_CAPACITY)
            {
                return false;
            }
            for (i, v) in g.iter().enumerate() {
                counted[i] += u64::from(*v);
            }
        }
        if !self.validate_barter(w, latest, raw, &mut counted) {
            return false;
        }
        let mut local = BTreeMap::<u64, BTreeSet<u64>>::new();
        let mut leases = BTreeMap::new();
        for (&id, j) in &self.jobs {
            if j.id != id
                || id == 0
                || id >= self.next_job
                || !w.settlements.contains_key(&j.settlement)
                || j.posted_day > latest
                || j.required != j.recipe.labor()
                || j.progress > j.required
                || j.priority > 100
                || (j.state == ProcessingStateV6::Completed) != (j.progress == j.required)
            {
                return false;
            }
            if j.state == ProcessingStateV6::Open {
                if j.raw != j.recipe.raw() || j.goods != j.recipe.inputs() {
                    return false;
                }
                let set = local.entry(j.settlement).or_default();
                if set.len() >= LOCAL_JOB_LIMIT
                    || set.iter().any(|id| self.jobs[id].recipe == j.recipe)
                {
                    return false;
                }
                set.insert(id);
                for (i, v) in j.raw.iter().enumerate() {
                    raw[i] += u64::from(*v);
                }
                for (i, v) in j.goods.iter().enumerate() {
                    counted[i] += u64::from(*v);
                }
                if let Some(actor) = j.worker {
                    if leases.insert(actor, id).is_some()
                        || w.worker_v4(actor).is_some()
                        || w.memberships.get(&actor) != Some(&j.settlement)
                        || w.entities.get(&actor).is_none_or(|e| e.life != Life::Alive)
                        || w.minor_v5(actor)
                        || j.lease_until > latest.saturating_add(LEASE_DAYS)
                        || j.lease_until == 0
                    {
                        return false;
                    }
                } else if j.lease_until != 0 {
                    return false;
                }
            } else if j.raw != [0; 6]
                || j.goods != [0; GOODS_COUNT]
                || j.worker.is_some()
                || j.lease_until != 0
            {
                return false;
            }
        }
        if local != self.local || leases != self.leases {
            return false;
        }
        for (&id, s) in &w.settlements {
            if u64::from(w.raw_storage_used_v6(id))
                + mass(&self.stock(id))
                + self.local_reserved_mass(id)
                + u64::from(w.science_reserved_mass_v8(id))
                + u64::from(w.sanitation_reserved_mass_v9(id))
                > u64::from(s.capacity())
                || self.tools_reserved(id) > self.stock(id)[GoodV6::HandTool.index()]
            {
                return false;
            }
        }
        if (0..6).any(|i| {
            self.raw_processed[i]
                .checked_add(self.raw_spoiled[i])
                .is_none_or(|v| v > w.consumed[i])
        }) {
            return false;
        }
        if (0..GOODS_COUNT).any(|i| {
            self.created[i] > 1_000_000_000_000
                || self.used[i] > 1_000_000_000_000
                || self.used[i].checked_add(counted[i]) != Some(self.created[i])
        }) {
            return false;
        }
        let raw_mass = self
            .raw_processed
            .iter()
            .chain(&self.raw_spoiled)
            .try_fold(0u64, |a, &v| a.checked_add(v));
        let goods_mass = counted.iter().enumerate().try_fold(0u64, |a, (i, v)| {
            a.checked_add(v.checked_mul(u64::from(GOODS_V6[i].mass()))?)
        });
        raw_mass.is_some()
            && raw_mass
                == goods_mass.and_then(|x| {
                    x.checked_add(self.sown_seeds)
                        .and_then(|v| v.checked_add(self.potable_consumed))
                        .and_then(|v| v.checked_add(w.sanitation_spent_v9()))
                        .and_then(|v| v.checked_add(w.soil_compost_spent_v20()))
                })
            && self.valid_farms(w, latest)
            && self.valid_utilities(w, latest)
            && self.valid_conditions(w, latest)
    }
}
impl WorldV3 {
    pub fn enable_v6(&mut self) -> Result<(), V3Error> {
        self.ensure_boundary()?;
        if self.economy_v6.is_some() {
            return Ok(());
        }
        if self.spatial_version() != 5 {
            return Err(V3Error::Invalid);
        }
        let mut economy = EconomyV6::default();
        self.initialize_conditions_v6(&mut economy)?;
        self.economy_v6 = Some(economy);
        Ok(())
    }
    pub fn canonical_v6(seed: u64) -> Self {
        let mut w = Self::canonical_v5(seed);
        w.enable_v6().expect("arrival");
        w
    }
    pub fn synthetic_region_v6(seed: u64, count: usize) -> Result<Self, V3Error> {
        let mut w = Self::synthetic_region_v5(seed, count)?;
        w.enable_v6()?;
        Ok(w)
    }
    // Reserving material for a job leaves it physically onsite until completion.
    // The local job index holds at most LOCAL_JOB_LIMIT entries.
    pub fn onsite_organic_waste(&self, id: u64) -> u32 {
        let Some(e) = &self.economy_v6 else { return 0 };
        let k = GoodV6::OrganicWaste.index();
        e.stock(id)[k]
            + e.local
                .get(&id)
                .into_iter()
                .flatten()
                .map(|job| e.jobs[job].goods[k])
                .sum::<u32>()
    }
    pub fn goods_stock_v6(&self, settlement: u64) -> Option<Goods> {
        let s = self.economy_v6.as_ref()?;
        self.settlements.get(&settlement)?;
        Some(s.stock(settlement))
    }
    pub fn personal_goods_v6(&self, actor: u64) -> Option<Goods> {
        let s = self.economy_v6.as_ref()?;
        self.entities.get(&actor)?;
        Some(s.person(actor))
    }
    pub fn processing_job_v6(&self, id: u64) -> Option<&ProcessingJobV6> {
        self.economy_v6.as_ref()?.jobs.get(&id)
    }
    pub fn processing_jobs_v6(&self) -> impl Iterator<Item = &ProcessingJobV6> {
        self.economy_v6.iter().flat_map(|e| e.jobs.values())
    }
    pub fn processing_totals_v6(&self) -> Option<ProcessingTotalsV6> {
        self.economy_v6
            .as_ref()
            .map(|e| (e.raw_processed, e.raw_spoiled, e.created, e.used))
    }
    pub fn storage_metrics_v6(&self, id: u64) -> Option<(u32, u32, u64)> {
        let e = self.economy_v6.as_ref()?;
        self.settlements.get(&id)?;
        Some(e.stores.get(&id).map_or((0, 0, 0), |s| {
            (s.tool_uses, s.food_exposure, s.spoiled_food)
        }))
    }
    pub(super) fn validate_economy_v6(&self, latest: u32, raw: &mut [u64; 6]) -> bool {
        self.economy_v6
            .as_ref()
            .is_none_or(|e| self.humans_v5.is_some() && e.valid(self, latest, raw))
    }
    pub(super) fn economy_storage_mass_v6(&self, id: u64) -> u32 {
        self.economy_v6
            .as_ref()
            .map_or(0, |e| {
                (mass(&e.stock(id)) + e.local_reserved_mass(id)) as u32
            })
            .saturating_add(self.science_reserved_mass_v8(id))
            .saturating_add(self.sanitation_reserved_mass_v9(id))
    }
    pub(super) fn inventory_space_v6(&self, actor: u64) -> u32 {
        let extra = self.economy_v6.as_ref().map_or(0, |e| {
            mass(&e.person(actor)) as u32 + e.barter.as_ref().map_or(0, |b| b.reserved_mass(actor))
        });
        self.entities.get(&actor).map_or(0, |e| {
            INVENTORY_CAPACITY
                .saturating_sub(e.total())
                .saturating_sub(extra)
                .saturating_sub(self.cargo_mass_v10(actor))
        })
    }
    fn member_at_economy(&self, actor: u64, id: u64) -> bool {
        self.memberships.get(&actor) == Some(&id)
            && self.entities.get(&actor).is_some_and(|e| {
                e.life == Life::Alive
                    && self
                        .settlements
                        .get(&id)
                        .is_some_and(|s| s.position() == e.position)
            })
    }
    pub fn offer_processing_v6(
        &mut self,
        actor: u64,
        settlement: u64,
        recipe: RecipeV6,
        priority: u8,
    ) -> Result<u64, V3Error> {
        self.ensure_boundary()?;
        if priority > 100 || self.minor_v5(actor) || !self.member_at_economy(actor, settlement) {
            return Err(V3Error::Invalid);
        }
        self.special_job_allowed_v6(settlement, recipe)?;
        self.farm_job_allowed_v6(settlement, recipe)?;
        if !self.utility_job_allowed_v6(settlement, recipe, self.day) {
            return Err(V3Error::Invalid);
        }
        let e = self.economy_v6.as_ref().ok_or(V3Error::Invalid)?;
        if e.local
            .get(&settlement)
            .is_some_and(|ids| ids.iter().any(|id| e.jobs[id].recipe == recipe))
        {
            return Err(V3Error::Invalid);
        }
        if !e.open_allowed(settlement, recipe) {
            return Err(V3Error::Capacity);
        }
        let raw = recipe.raw();
        let goods = recipe.inputs();
        let stock = e.stock(settlement);
        if (0..6).any(|i| self.settlements[&settlement].stock(RAW_RES_V6[i]) < raw[i])
            || (0..GOODS_COUNT).any(|i| stock[i] < goods[i])
        {
            return Err(V3Error::Insufficient);
        }
        let id = e.next_job;
        id.checked_add(1).ok_or(V3Error::Overflow)?;
        self.reserve_raw_v6(settlement, raw)?;
        let e = self.economy_v6.as_mut().unwrap();
        let s = e.stores.entry(settlement).or_default();
        for (i, v) in goods.iter().enumerate() {
            s.quantities[i] -= *v;
        }
        e.jobs.insert(
            id,
            ProcessingJobV6 {
                id,
                settlement,
                recipe,
                state: ProcessingStateV6::Open,
                priority,
                posted_day: self.day,
                progress: 0,
                required: recipe.labor(),
                raw,
                goods,
                worker: None,
                lease_until: 0,
                refusals: 0,
                releases: 0,
                result_units: 0,
            },
        );
        e.local.entry(settlement).or_default().insert(id);
        e.next_job += 1;
        Ok(id)
    }
    pub fn cancel_processing_v6(&mut self, actor: u64, id: u64) -> Result<(), V3Error> {
        self.ensure_boundary()?;
        let j = self.processing_job_v6(id).ok_or(V3Error::Invalid)?.clone();
        if j.state != ProcessingStateV6::Open
            || self.minor_v5(actor)
            || !self.member_at_economy(actor, j.settlement)
        {
            return Err(V3Error::Invalid);
        }
        self.return_raw_v6(j.settlement, j.raw)?;
        let e = self.economy_v6.as_mut().unwrap();
        let s = e.stores.entry(j.settlement).or_default();
        for (i, v) in j.goods.iter().enumerate() {
            s.quantities[i] += *v;
        }
        e.remove_open(id);
        let j = e.jobs.get_mut(&id).unwrap();
        j.raw = [0; 6];
        j.goods = [0; GOODS_COUNT];
        j.state = ProcessingStateV6::Cancelled;
        Ok(())
    }
    pub fn withdraw_good_v6(
        &mut self,
        actor: u64,
        settlement: u64,
        g: GoodV6,
        amount: u32,
    ) -> Result<(), V3Error> {
        self.ensure_boundary()?;
        if amount == 0
            || g == GoodV6::HandTool
            || self.minor_v5(actor)
            || !self.member_at_economy(actor, settlement)
        {
            return Err(V3Error::Invalid);
        }
        if amount
            .checked_mul(g.mass())
            .is_none_or(|v| v > self.inventory_space_v6(actor))
        {
            return Err(V3Error::Capacity);
        }
        let e = self.economy_v6.as_mut().ok_or(V3Error::Invalid)?;
        let s = e.stores.get_mut(&settlement).ok_or(V3Error::Insufficient)?;
        if s.quantities[g.index()] < amount {
            return Err(V3Error::Insufficient);
        }
        s.quantities[g.index()] -= amount;
        e.personal.entry(actor).or_insert([0; GOODS_COUNT])[g.index()] += amount;
        Ok(())
    }
    pub fn deposit_good_v6(
        &mut self,
        actor: u64,
        settlement: u64,
        g: GoodV6,
        amount: u32,
    ) -> Result<(), V3Error> {
        self.ensure_boundary()?;
        if amount == 0
            || g == GoodV6::HandTool
            || self.minor_v5(actor)
            || !self.member_at_economy(actor, settlement)
        {
            return Err(V3Error::Invalid);
        }
        let capacity = self
            .deposit_capacity_v6(settlement)
            .saturating_sub(self.raw_storage_used_v6(settlement))
            .saturating_sub(self.economy_storage_mass_v6(settlement));
        if amount.checked_mul(g.mass()).is_none_or(|v| v > capacity) {
            return Err(V3Error::Capacity);
        }
        let e = self.economy_v6.as_mut().ok_or(V3Error::Invalid)?;
        let p = e.personal.get_mut(&actor).ok_or(V3Error::Insufficient)?;
        if p[g.index()] < amount {
            return Err(V3Error::Insufficient);
        }
        p[g.index()] -= amount;
        e.stores.entry(settlement).or_default().quantities[g.index()] += amount;
        Ok(())
    }
    pub fn transfer_good_v6(
        &mut self,
        from: u64,
        to: u64,
        g: GoodV6,
        amount: u32,
    ) -> Result<(), V3Error> {
        self.ensure_boundary()?;
        let (a, b) = (
            self.entities.get(&from).ok_or(V3Error::Invalid)?,
            self.entities.get(&to).ok_or(V3Error::Invalid)?,
        );
        if from == to
            || amount == 0
            || g == GoodV6::HandTool
            || a.life != Life::Alive
            || b.life != Life::Alive
            || a.position != b.position
            || self.minor_v5(from)
        {
            return Err(V3Error::Invalid);
        }
        if amount
            .checked_mul(g.mass())
            .is_none_or(|v| v > self.inventory_space_v6(to))
        {
            return Err(V3Error::Capacity);
        }
        let e = self.economy_v6.as_mut().ok_or(V3Error::Invalid)?;
        let p = e.personal.get_mut(&from).ok_or(V3Error::Insufficient)?;
        if p[g.index()] < amount {
            return Err(V3Error::Insufficient);
        }
        p[g.index()] -= amount;
        e.personal.entry(to).or_insert([0; GOODS_COUNT])[g.index()] += amount;
        Ok(())
    }
    pub(super) fn release_processing_worker_v6(&mut self, actor: u64) {
        if let Some(e) = &mut self.economy_v6 {
            e.release(actor);
        }
    }
    pub(super) fn has_processing_v6(&self, actor: u64) -> bool {
        let Some(e) = &self.economy_v6 else {
            return false;
        };
        let Some(&id) = self.memberships.get(&actor) else {
            return false;
        };
        if !self.member_at_economy(actor, id) || self.minor_v5(actor) {
            return false;
        }
        e.local.get(&id).is_some_and(|jobs| {
            jobs.iter().any(|j| {
                let j = &e.jobs[j];
                self.entities[&actor].mind.skill() >= j.recipe.skill()
                    && self.structural_completion_ready_v6(j.id)
                    && self.farm_ready_v6(j.id)
                    && self.utility_job_allowed_v6(id, j.recipe, self.day.saturating_add(1))
                    && (j.worker == Some(actor)
                        || j.worker.is_none()
                            && (!j.recipe.needs_tool()
                                || e.tools_reserved(id) < e.stock(id)[GoodV6::HandTool.index()]))
            })
        })
    }
    pub(super) fn processing_work_v6(&mut self, actor: u64, day: u32) -> Result<bool, V3Error> {
        if self.economy_v6.is_none() {
            return Ok(false);
        }
        let Some(&settlement) = self.memberships.get(&actor) else {
            self.release_processing_worker_v6(actor);
            return Ok(false);
        };
        let a = &self.entities[&actor];
        let eligible = self.member_at_economy(actor, settlement)
            && !self.minor_v5(actor)
            && a.health >= 60
            && a.hunger == 0
            && a.thirst == 0
            && a.fatigue <= 70
            && a.medical.injury() < 50
            && a.medical.illness() < 50
            && self.worker_v4(actor).is_none()
            && a.cognition_v4().and_then(|c| c.plan).is_some_and(|p| {
                p.goal == SpatialGoal::Contribute && p.status == PlanStatus::Active
            });
        let skill = a.mind.skill();
        let willingness = (u16::from(a.mind.personality().cooperation)
            + u16::from(a.mind.personality().ambition))
            / 2
            + self.culture_bonus_v7(actor, PracticeV7::ReciprocalAid);
        let baseline_priority = self.highest_task_priority_v6(settlement);
        let blocked: BTreeSet<u64> = self
            .economy_v6
            .as_ref()
            .unwrap()
            .local
            .get(&settlement)
            .into_iter()
            .flatten()
            .copied()
            .filter(|id| {
                !self.structural_completion_ready_v6(*id)
                    || !self.farm_ready_v6(*id)
                    || !self.utility_job_allowed_v6(
                        settlement,
                        self.economy_v6.as_ref().unwrap().jobs[id].recipe,
                        day,
                    )
            })
            .collect();
        let e = self.economy_v6.as_mut().unwrap();
        if e.leases.get(&actor).is_some_and(|id| {
            !eligible
                || blocked.contains(id)
                || e.jobs[id].lease_until <= day
                || e.jobs[id].priority < baseline_priority
        }) {
            e.release(actor);
        }
        if !eligible {
            return Ok(false);
        }
        if !e.leases.contains_key(&actor) {
            let candidate = e.local.get(&settlement).and_then(|ids| {
                ids.iter()
                    .map(|id| &e.jobs[id])
                    .filter(|j| {
                        j.worker.is_none()
                            && !blocked.contains(&j.id)
                            && j.priority >= baseline_priority
                            && skill >= j.recipe.skill()
                            && (!j.recipe.needs_tool()
                                || e.tools_reserved(settlement)
                                    < e.stock(settlement)[GoodV6::HandTool.index()])
                    })
                    .max_by_key(|j| (j.priority, std::cmp::Reverse(j.id)))
                    .map(|j| j.id)
            });
            let Some(id) = candidate else {
                return Ok(false);
            };
            let j = e.jobs.get_mut(&id).unwrap();
            if mix(self.seed ^ actor.rotate_left(19) ^ id ^ u64::from(day)) % 100
                >= u64::from(willingness).min(95)
            {
                j.refusals = j.refusals.saturating_add(1);
                return Ok(false);
            }
            j.worker = Some(actor);
            j.lease_until = day + LEASE_DAYS;
            e.leases.insert(actor, id);
        }
        let id = e.leases[&actor];
        let j = e.jobs[&id].clone();
        let (units, profile) = self.prepare_processing_proficiency_v19(actor, &j, day)?;
        if j.progress + units == j.required {
            if j.recipe.structural_job() {
                self.complete_structural_job_v6(id)?;
            } else if j.recipe.farm_job() {
                self.complete_farm_job_v6(id, day)?;
            } else {
                self.complete_processing_v6(id, day)?;
            }
        } else {
            self.economy_v6
                .as_mut()
                .unwrap()
                .jobs
                .get_mut(&id)
                .unwrap()
                .progress += units;
        }
        let a = self.entities.get_mut(&actor).unwrap();
        a.fatigue = a.fatigue.saturating_add(6).min(100);
        a.mind.practice_v4();
        if let Some(profile) = profile {
            self.commit_processing_proficiency_v19(profile);
        }
        Ok(true)
    }
    fn complete_processing_v6(&mut self, id: u64, day: u32) -> Result<(), V3Error> {
        let e = self.economy_v6.as_ref().unwrap();
        let j = e.jobs[&id].clone();
        let mut stock = e.stores.get(&j.settlement).cloned().unwrap_or_default();
        let mut created = e.created;
        let mut used = e.used;
        let mut processed = e.raw_processed;
        let mut consumed = self.consumed;
        for (i, v) in j.raw.iter().enumerate() {
            processed[i] = processed[i]
                .checked_add(u64::from(*v))
                .ok_or(V3Error::Overflow)?;
            consumed[i] = consumed[i]
                .checked_add(u64::from(*v))
                .ok_or(V3Error::Overflow)?;
        }
        for (i, v) in j.goods.iter().enumerate() {
            used[i] = used[i]
                .checked_add(u64::from(*v))
                .ok_or(V3Error::Overflow)?;
        }
        for (i, v) in j.recipe.outputs().iter().enumerate() {
            stock.quantities[i] = stock.quantities[i]
                .checked_add(*v)
                .ok_or(V3Error::Overflow)?;
            created[i] = created[i]
                .checked_add(u64::from(*v))
                .ok_or(V3Error::Overflow)?;
        }
        if j.recipe == RecipeV6::PrimitiveTool {
            stock.tool_uses = stock
                .tool_uses
                .checked_add(TOOL_USES)
                .ok_or(V3Error::Overflow)?;
        }
        if j.recipe.needs_tool() {
            stock.tool_uses = stock.tool_uses.checked_sub(1).ok_or(V3Error::BadSave)?;
            let k = GoodV6::HandTool.index();
            let scrap = GoodV6::ToolScrap.index();
            if stock.tool_uses.div_ceil(TOOL_USES) < stock.quantities[k] {
                stock.quantities[k] -= 1;
                stock.quantities[scrap] += 1;
                used[k] = used[k].checked_add(1).ok_or(V3Error::Overflow)?;
                created[scrap] = created[scrap].checked_add(1).ok_or(V3Error::Overflow)?;
            }
        }
        let e = self.economy_v6.as_mut().unwrap();
        e.stores.insert(j.settlement, stock);
        e.created = created;
        e.used = used;
        e.raw_processed = processed;
        self.consumed = consumed;
        e.remove_open(id);
        let j = e.jobs.get_mut(&id).unwrap();
        j.state = ProcessingStateV6::Completed;
        j.progress = j.required;
        j.raw = [0; 6];
        j.goods = [0; GOODS_COUNT];
        let settlement = j.settlement;
        let recipe = j.recipe;
        self.record_utility_job_v6(settlement, recipe, day);
        Ok(())
    }
    /// Daily coarse storage exposure. Food units physically change into waste;
    /// no unbounded lot scan, no claims about real-world food safety.
    /// Actual manufactured good is not raw consumption a second time.
    pub(super) fn consume_soil_compost_v20(&mut self, id: u64) -> Result<bool, V3Error> {
        let e = self.economy_v6.as_mut().ok_or(V3Error::BadSave)?;
        let k = GoodV6::Compost.index();
        let Some(s) = e.stores.get_mut(&id) else {
            return Ok(false);
        };
        if s.quantities[k] == 0 {
            return Ok(false);
        }
        let used = e.used[k].checked_add(1).ok_or(V3Error::Overflow)?;
        s.quantities[k] -= 1;
        e.used[k] = used;
        Ok(true)
    }
    pub(super) fn economy_settlement_tick_v6(&mut self, id: u64, day: u32) -> Result<(), V3Error> {
        self.condition_tick_v6(id, day);
        self.soil_fallow_tick_v20(id, day)?;
        self.inundation_economy_tick_v12(id, day)?;
        self.farm_tick_v6(id, day)?;
        let storage_usable = self.usable_storage_v6(id);
        let Some(e) = &mut self.economy_v6 else {
            return Ok(());
        };
        let settlement = &self.settlements[&id];
        let food = settlement.stock(Resource::Food);
        let chunk = settlement.position().chunk();
        let weather = weather_for_terrain(
            self.seed,
            chunk,
            day,
            local_terrain_v1::terrain_from(self.seed, self.local_terrain_v1.as_ref(), chunk),
        );
        if food == 0 && !e.stores.contains_key(&id) {
            return Ok(());
        }
        let s = e.stores.entry(id).or_default();
        if s.last_spoil_day >= day {
            return Err(V3Error::BadSave);
        }
        s.last_spoil_day = day;
        if food == 0 {
            s.food_exposure = 0;
            return Ok(());
        }
        let rate = if weather.temperature_deci_c >= 250 {
            2
        } else if weather.temperature_deci_c >= 100 {
            1
        } else {
            0
        };
        let rate = if storage_usable { rate / 2 } else { rate };
        s.food_exposure = (s.food_exposure + rate).min(20);
        if s.food_exposure < 7 {
            return Ok(());
        }
        let amount = (food / 10).max(1).min(food);
        // Check all irreversible ledger additions before moving material.
        let new_spoiled = s
            .spoiled_food
            .checked_add(u64::from(amount))
            .ok_or(V3Error::Overflow)?;
        let new_waste = e.raw_spoiled[Resource::Food.index()]
            .checked_add(u64::from(amount))
            .ok_or(V3Error::Overflow)?;
        let new_created = e.created[GoodV6::OrganicWaste.index()]
            .checked_add(u64::from(amount))
            .ok_or(V3Error::Overflow)?;
        let new_stock = s.quantities[GoodV6::OrganicWaste.index()]
            .checked_add(amount)
            .ok_or(V3Error::Overflow)?;
        // This is a real transfer into processed organic waste, not disappearance.
        self.spoil_raw_v6(id, Resource::Food, amount)?;
        let e = self.economy_v6.as_mut().unwrap();
        let s = e.stores.get_mut(&id).unwrap();
        s.food_exposure -= 7;
        s.quantities[GoodV6::OrganicWaste.index()] = new_stock;
        s.spoiled_food = new_spoiled;
        e.raw_spoiled[Resource::Food.index()] = new_waste;
        e.created[GoodV6::OrganicWaste.index()] = new_created;
        let mut delta = [0u64; 6];
        delta[Resource::Food.index()] = u64::from(amount);
        self.record_settlement_consumption_v6(id, day, delta);
        Ok(())
    }
}
const RAW_RES_V6: [Resource; 6] = [
    Resource::Food,
    Resource::Water,
    Resource::Wood,
    Resource::Stone,
    Resource::Fiber,
    Resource::Medicine,
];

impl WorldV3 {
    pub(in crate::world_v3) fn reserve_cleanup_water_v9(
        &mut self,
        settlement: u64,
    ) -> Result<(), V3Error> {
        let e = self.economy_v6.as_mut().ok_or(V3Error::Invalid)?;
        let s = e.stores.get_mut(&settlement).ok_or(V3Error::Insufficient)?;
        let i = GoodV6::PotableWater.index();
        if s.quantities[i] == 0 {
            return Err(V3Error::Insufficient);
        }
        s.quantities[i] -= 1;
        Ok(())
    }
    pub(in crate::world_v3) fn return_cleanup_water_v9(
        &mut self,
        settlement: u64,
    ) -> Result<(), V3Error> {
        let e = self.economy_v6.as_mut().ok_or(V3Error::BadSave)?;
        let s = e.stores.get_mut(&settlement).ok_or(V3Error::BadSave)?;
        let i = GoodV6::PotableWater.index();
        s.quantities[i] = s.quantities[i].checked_add(1).ok_or(V3Error::Overflow)?;
        Ok(())
    }
    pub(in crate::world_v3) fn consume_cleanup_water_v9(&mut self) -> Result<(), V3Error> {
        let e = self.economy_v6.as_mut().ok_or(V3Error::BadSave)?;
        let i = GoodV6::PotableWater.index();
        e.used[i] = e.used[i].checked_add(1).ok_or(V3Error::Overflow)?;
        Ok(())
    }
}

// Append to src/world_v3/economy_v6.rs (before tests if necessary).
impl WorldV3 {
    pub(super) fn inundation_economy_tick_v12(&mut self, id: u64, day: u32) -> Result<(), V3Error> {
        let pos = self
            .settlements
            .get(&id)
            .ok_or(V3Error::BadSave)?
            .position();
        let severity = self.inundation_level_v12(pos, day);
        if severity == 0 {
            return Ok(());
        }
        // Same phase may be retried after another operation's capacity error.
        // A persisted record makes this transaction idempotent for that day.
        if self
            .inundation_record_v12(id)
            .is_some_and(|r| r.last_day == day)
        {
            return Ok(());
        }
        let e = self.economy_v6.as_ref().ok_or(V3Error::BadSave)?;
        let stock = self.settlements[&id].stock(Resource::Food);
        let protected = self.usable_storage_v6(id);
        let food = inundation_v12::food_loss_v12(stock, severity, protected);
        let original_crop = e.farms.get(&id).cloned();
        let crop_loss = original_crop
            .as_ref()
            .map_or(0, |p| p.health.min(8 * severity));
        let crop_failed = original_crop
            .as_ref()
            .is_some_and(|p| p.health == crop_loss);
        let mut structures = e.conditions.get(&id).cloned();
        let mut wear = 0u16;
        if let Some(c) = &mut structures {
            for (building, rate) in [(&mut c.shelter, 5), (&mut c.storage, 4)] {
                if let Some(b) = building {
                    let loss = b.durability.min(rate * severity);
                    b.durability -= loss;
                    wear += u16::from(loss);
                }
            }
        }
        let impact = InundationImpactV12 {
            food_spoiled: food,
            crop_health_lost: crop_loss,
            crop_failed,
            structure_wear: wear,
        };
        let record = self.prepare_inundation_record_v12(id, day, severity, impact)?;
        let food_i = Resource::Food.index();
        let waste_i = GoodV6::OrganicWaste.index();
        let stock_after = if food > 0 {
            let mut store = e.stores.get(&id).cloned().unwrap_or_default();
            store.spoiled_food = store
                .spoiled_food
                .checked_add(u64::from(food))
                .ok_or(V3Error::Overflow)?;
            store.quantities[waste_i] = store.quantities[waste_i]
                .checked_add(food)
                .ok_or(V3Error::Overflow)?;
            let raw_spoiled = e.raw_spoiled[food_i]
                .checked_add(u64::from(food))
                .ok_or(V3Error::Overflow)?;
            let waste_created = e.created[waste_i]
                .checked_add(u64::from(food))
                .ok_or(V3Error::Overflow)?;
            self.consumed[food_i]
                .checked_add(u64::from(food))
                .ok_or(V3Error::Overflow)?;
            Some((store, raw_spoiled, waste_created))
        } else {
            None
        };
        // Check final crop counter before any irreversible mutation.
        if crop_failed {
            e.failed_crops.checked_add(1).ok_or(V3Error::Overflow)?;
        }
        if let Some((store, raw_spoiled, waste_created)) = stock_after {
            self.spoil_raw_v6(id, Resource::Food, food)?;
            let e = self.economy_v6.as_mut().unwrap();
            e.stores.insert(id, store);
            e.raw_spoiled[food_i] = raw_spoiled;
            e.created[waste_i] = waste_created;
            let mut delta = [0u64; 6];
            delta[food_i] = u64::from(food);
            self.record_settlement_consumption_v6(id, day, delta);
        }
        if let Some(c) = structures {
            self.economy_v6.as_mut().unwrap().conditions.insert(id, c);
        }
        if let Some(mut p) = original_crop {
            p.moisture = 100;
            p.health -= crop_loss;
            if crop_failed {
                self.fail_farm_v6(id, day)?;
            } else {
                self.economy_v6.as_mut().unwrap().farms.insert(id, p);
            }
        }
        self.commit_inundation_record_v12(record);
        Ok(())
    }
}

// Append within economy_v6.rs before tests. PotableWater is an existing
// fictional processed good, not a real purification method.
impl WorldV3 {
    pub(super) fn drink_communal_potable_v15(
        &mut self,
        actor: u64,
        day: u32,
    ) -> Result<bool, V3Error> {
        let Some(site) = self.ration_member_v15(actor, day) else {
            return Ok(false);
        };
        // The caller already tried personal potable. Preserve owned raw
        // water priority too; no public stock use merely for convenience.
        if self.entities[&actor].inventory(Resource::Water) > 0 {
            return Ok(false);
        }
        let e = self.economy_v6.as_ref().ok_or(V3Error::BadSave)?;
        let i = GoodV6::PotableWater.index();
        let available = e.stores.get(&site).map_or(0, |s| s.quantities[i]);
        if available == 0 {
            return Ok(false);
        }
        let consumed = e.potable_consumed.checked_add(1).ok_or(V3Error::Overflow)?;
        let used = e.used[i].checked_add(1).ok_or(V3Error::Overflow)?;
        let prepared = self.prepare_ration_v15(
            actor,
            site,
            day,
            RationKindV15::PotableWater,
            available,
            true,
        )?;
        // One actual communal unit is handed to the onsite adult's current
        // drink and consumed immediately, exactly as existing personal
        // potable accounting. No raw Water is counted a second time.
        let e = self.economy_v6.as_mut().expect("prepared communal potable");
        e.stores
            .get_mut(&site)
            .expect("prepared available water")
            .quantities[i] -= 1;
        e.potable_consumed = consumed;
        e.used[i] = used;
        self.commit_ration_v15(prepared);
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const RECIPES: [RecipeV6; 8] = [
        RecipeV6::PrimitiveTool,
        RecipeV6::SplitTimber,
        RecipeV6::DressStone,
        RecipeV6::TwistFiber,
        RecipeV6::RecoverFuel,
        RecipeV6::RecoverAggregate,
        RecipeV6::Compost,
        RecipeV6::RecoverToolParts,
    ];
    fn camp() -> (WorldV3, u64) {
        let mut w = WorldV3::synthetic_region_v6(7, 4).unwrap();
        let c = w.establish_settlement(1, "Camp").unwrap();
        for id in 2..=4 {
            let _ = w.invite_member(c, id).unwrap();
        }
        (w, c)
    }
    fn actor_at(w: &WorldV3, c: u64) -> u64 {
        w.settlement(c)
            .unwrap()
            .members()
            .find(|id| {
                w.entity(*id).is_some_and(|e| {
                    e.life() == Life::Alive && e.position() == w.settlement(c).unwrap().position()
                })
            })
            .expect("actual onsite member")
    }
    fn put_raw(w: &mut WorldV3, c: u64, r: Resource, n: u32) {
        let actor = actor_at(w, c);
        w.gather(actor, r, n).unwrap();
        w.deposit(actor, c, r, n).unwrap();
    }
    fn finish(w: &mut WorldV3, id: u64) {
        for _ in 0..180 {
            w.advance(1, u32::MAX).unwrap();
            if w.processing_job_v6(id).unwrap().state != ProcessingStateV6::Open {
                break;
            }
        }
        let j = w.processing_job_v6(id).unwrap();
        assert_eq!(j.state, ProcessingStateV6::Completed);
        assert_eq!(j.progress, j.required);
        assert!(w.valid());
    }
    #[test]
    fn recipes_conserve_abstract_mass_without_inventing_catalog_resources() {
        for r in RECIPES {
            let raw = r.raw().iter().map(|v| u64::from(*v)).sum::<u64>();
            assert_eq!(raw + mass(&r.inputs()), mass(&r.outputs()));
            assert!(r.labor() > 0);
        }
    }
    #[test]
    fn reservation_cancel_capacity_and_actual_tool_craft() {
        let (mut w, c) = camp();
        put_raw(&mut w, c, Resource::Wood, 90);
        put_raw(&mut w, c, Resource::Stone, 1);
        put_raw(&mut w, c, Resource::Fiber, 1);
        let a = actor_at(&w, c);
        let job = w
            .offer_processing_v6(a, c, RecipeV6::PrimitiveTool, 100)
            .unwrap();
        assert_eq!(w.settlement(c).unwrap().stock(Resource::Wood), 89);
        assert_eq!(w.economy_storage_mass_v6(c), 3);
        assert_eq!(
            w.withdraw(a, c, Resource::Stone, 1),
            Err(V3Error::Insufficient)
        );
        w.gather(a, Resource::Wood, 9).unwrap();
        assert_eq!(w.deposit(a, c, Resource::Wood, 9), Err(V3Error::Capacity));
        assert!(w.valid());
        w.cancel_processing_v6(a, job).unwrap();
        assert_eq!(w.settlement(c).unwrap().stock(Resource::Wood), 90);
        assert_eq!(
            w.processing_job_v6(job).unwrap().state,
            ProcessingStateV6::Cancelled
        );
        let job = w
            .offer_processing_v6(a, c, RecipeV6::PrimitiveTool, 100)
            .unwrap();
        finish(&mut w, job);
        let stock = w.goods_stock_v6(c).unwrap();
        assert_eq!(stock[GoodV6::HandTool.index()], 1);
        assert_eq!(w.storage_metrics_v6(c).unwrap().0, TOOL_USES);
        assert_eq!(
            w.processing_totals_v6().unwrap().0[Resource::Wood.index()],
            1
        );
        assert_eq!(
            w.withdraw_good_v6(actor_at(&w, c), c, GoodV6::HandTool, 1),
            Err(V3Error::Invalid)
        );
    }
    #[test]
    fn actual_work_tool_wear_and_communal_personal_goods_conserve() {
        let (mut w, c) = camp();
        put_raw(&mut w, c, Resource::Wood, 17);
        put_raw(&mut w, c, Resource::Stone, 1);
        put_raw(&mut w, c, Resource::Fiber, 1);
        let job = w
            .offer_processing_v6(actor_at(&w, c), c, RecipeV6::PrimitiveTool, 100)
            .unwrap();
        finish(&mut w, job);
        for n in 1..=TOOL_USES {
            let job = w
                .offer_processing_v6(actor_at(&w, c), c, RecipeV6::SplitTimber, 100)
                .unwrap();
            finish(&mut w, job);
            let stock = w.goods_stock_v6(c).unwrap();
            assert_eq!(stock[GoodV6::SplitTimber.index()], n);
            assert_eq!(stock[GoodV6::WoodOffcut.index()], n);
            assert_eq!(w.storage_metrics_v6(c).unwrap().0, TOOL_USES - n);
        }
        let stock = w.goods_stock_v6(c).unwrap();
        assert_eq!(stock[GoodV6::HandTool.index()], 0);
        assert_eq!(stock[GoodV6::ToolScrap.index()], 1);
        let a = actor_at(&w, c);
        let p = w.entity(a).unwrap().position();
        let b = w.spawn_synthetic(SpeciesId::Human, 22, p).unwrap();
        w.withdraw_good_v6(a, c, GoodV6::SplitTimber, 1).unwrap();
        w.transfer_good_v6(a, b, GoodV6::SplitTimber, 1).unwrap();
        assert_eq!(
            w.personal_goods_v6(b).unwrap()[GoodV6::SplitTimber.index()],
            1
        );
        w.transfer_good_v6(b, a, GoodV6::SplitTimber, 1).unwrap();
        w.deposit_good_v6(a, c, GoodV6::SplitTimber, 1).unwrap();
        assert_eq!(
            w.goods_stock_v6(c).unwrap()[GoodV6::SplitTimber.index()],
            TOOL_USES
        );
        let job = w
            .offer_processing_v6(a, c, RecipeV6::RecoverFuel, 100)
            .unwrap();
        finish(&mut w, job);
        assert_eq!(w.goods_stock_v6(c).unwrap()[GoodV6::Fuel.index()], 2);
        assert_eq!(
            w.goods_stock_v6(c).unwrap()[GoodV6::WoodOffcut.index()],
            TOOL_USES - 2
        );
        let mut forged = w.clone();
        forged.economy_v6.as_mut().unwrap().created[GoodV6::Fuel.index()] += 1;
        assert!(WorldV3::from_json(&forged.to_json().unwrap()).is_err());
        assert!(w.valid());
    }
    #[test]
    fn actual_storage_exposure_turns_food_into_waste_and_reconciles_daily_ledger() {
        let seed = (1..100)
            .find(|seed| {
                (1..=30)
                    .map(|day| {
                        let t =
                            weather_for(*seed, Position::ORIGIN.chunk(), day).temperature_deci_c;
                        if t >= 250 {
                            2
                        } else if t >= 100 {
                            1
                        } else {
                            0
                        }
                    })
                    .sum::<u32>()
                    >= 14
            })
            .unwrap();
        let mut w = WorldV3::canonical_v6(seed);
        let c = w.establish_settlement(1, "Camp").unwrap();
        put_raw(&mut w, c, Resource::Food, 50);
        let mut split = w.clone();
        w.advance(30, u32::MAX).unwrap();
        let mut p = split.advance(30, 11).unwrap();
        while p.pending_days > 0 {
            split = WorldV3::from_json(&split.to_json().unwrap()).unwrap();
            p = split.advance(0, 79).unwrap();
        }
        assert_eq!(w.hash().unwrap(), split.hash().unwrap());
        let stock = w.goods_stock_v6(c).unwrap();
        let spoiled = w.processing_totals_v6().unwrap().1[Resource::Food.index()];
        assert!(spoiled > 0);
        assert_eq!(u64::from(stock[GoodV6::OrganicWaste.index()]), spoiled);
        assert_eq!(
            u64::from(w.settlement(c).unwrap().stock(Resource::Food)) + spoiled,
            50
        );
        assert_eq!(w.storage_metrics_v6(c).unwrap().2, spoiled);
        assert!(w.valid());
    }
    #[test]
    fn old_v5_snapshot_preserved_and_upgrade_empty_goods() {
        let mut old = WorldV3::canonical_v5(7);
        old.advance(2, u32::MAX).unwrap();
        let raw = old.to_json().unwrap();
        let h = old.hash().unwrap();
        let mut new = WorldV3::from_json(&raw).unwrap();
        new.enable_v6().unwrap();
        assert_eq!(new.spatial_version(), 6);
        assert_eq!(old.spatial_version(), 5);
        assert_eq!(old.to_json().unwrap(), raw);
        assert_eq!(old.hash().unwrap(), h);
        assert_eq!(new.gathered, old.gathered);
        assert_eq!(new.consumed, old.consumed);
        assert_eq!(new.processing_jobs_v6().count(), 0);
        assert!(new.valid());
    }

    fn build_fixture(w: &mut WorldV3, c: u64, kind: StructureKind) {
        for (r, n) in [
            (Resource::Wood, kind.recipe()[2]),
            (Resource::Stone, kind.recipe()[3]),
            (Resource::Fiber, kind.recipe()[4]),
        ] {
            put_raw(w, c, r, n);
        }
        w.propose_structure(actor_at(w, c), c, kind).unwrap();
        for _ in 0..150 {
            if w.settlement(c).unwrap().project().is_none() {
                break;
            }
            w.advance(1, u32::MAX).unwrap();
        }
        assert!(w.settlement(c).unwrap().project().is_none());
        assert!(match kind {
            StructureKind::BasicShelter => w.settlement(c).unwrap().has_shelter(),
            StructureKind::BasicStorage => w.settlement(c).unwrap().has_storage(),
        });
        assert!(w.valid());
    }
    #[test]
    fn completed_shelter_wears_repairs_and_dismantles_with_exact_salvage() {
        let (mut w, c) = camp();
        let k = StructureKind::BasicShelter;
        build_fixture(&mut w, c, k);
        assert_eq!(w.condition_v6(c, k).unwrap().material, [0, 0, 10, 4, 2, 0]);
        let initial = w.condition_v6(c, k).unwrap().durability;
        w.advance(21, u32::MAX).unwrap();
        let worn = w.condition_v6(c, k).unwrap().durability;
        assert!(worn < initial);
        put_raw(&mut w, c, Resource::Wood, 2);
        put_raw(&mut w, c, Resource::Stone, 1);
        put_raw(&mut w, c, Resource::Fiber, 1);
        let a = actor_at(&w, c);
        let repair = w
            .offer_processing_v6(a, c, RecipeV6::RepairShelter, 100)
            .unwrap();
        assert_eq!(
            w.offer_processing_v6(a, c, RecipeV6::DemolishShelter, 100),
            Err(V3Error::Invalid)
        );
        finish(&mut w, repair);
        assert_eq!(w.condition_v6(c, k).unwrap().repairs, 1);
        assert!(w.condition_v6(c, k).unwrap().durability > worn);
        assert_eq!(w.condition_v6(c, k).unwrap().material, k.recipe());
        let (inputs, salvage, discard) = w.structural_totals_v6().unwrap();
        assert_eq!(inputs, [0, 0, 12, 5, 3, 0]);
        assert_eq!(salvage, [0; 6]);
        assert_eq!(discard, [0, 0, 2, 1, 1, 0]);
        let before = w.consumed;
        let id = w
            .offer_processing_v6(actor_at(&w, c), c, RecipeV6::DemolishShelter, 100)
            .unwrap();
        let mut split = w.clone();
        finish(&mut w, id);
        let days = w.day - split.day;
        let mut progress = split.advance(days, 1).unwrap();
        while progress.pending_days > 0 {
            split = WorldV3::from_json(&split.to_json().unwrap()).unwrap();
            progress = split.advance(0, 43).unwrap();
        }
        assert_eq!(w.hash().unwrap(), split.hash().unwrap());
        assert!(!w.settlement(c).unwrap().has_shelter());
        assert!(w.condition_v6(c, k).is_none());
        let (inputs, salvage, discard) = w.structural_totals_v6().unwrap();
        assert!(salvage[2] > 0);
        for i in [2, 3, 4] {
            assert_eq!(inputs[i], salvage[i] + discard[i]);
            assert_eq!(w.consumed[i], before[i]);
            assert_eq!(w.processing_totals_v6().unwrap().0[i], salvage[i]);
        }
        let goods = w.goods_stock_v6(c).unwrap();
        assert_eq!(u64::from(goods[GoodV6::WoodOffcut.index()]), salvage[2]);
        let mut forged = w.clone();
        forged.economy_v6.as_mut().unwrap().salvaged_raw[2] += 1;
        assert!(WorldV3::from_json(&forged.to_json().unwrap()).is_err());
    }
    #[test]
    fn storage_damage_never_discards_stock_and_demolition_requires_capacity() {
        let (mut w, c) = camp();
        let k = StructureKind::BasicStorage;
        build_fixture(&mut w, c, k);
        for _ in 0..2 {
            put_raw(&mut w, c, Resource::Wood, 55);
        }
        let a = actor_at(&w, c);
        assert_eq!(
            w.offer_processing_v6(a, c, RecipeV6::DemolishStorage, 100),
            Err(V3Error::Capacity)
        );
        w.economy_v6
            .as_mut()
            .unwrap()
            .conditions
            .get_mut(&c)
            .unwrap()
            .storage
            .as_mut()
            .unwrap()
            .durability = 0;
        assert!(!w.usable_storage_v6(c));
        assert_eq!(w.settlement(c).unwrap().stock(Resource::Wood), 110);
        assert!(w.valid());
        w.gather(a, Resource::Wood, 1).unwrap();
        assert_eq!(w.deposit(a, c, Resource::Wood, 1), Err(V3Error::Capacity));
        w.withdraw(a, c, Resource::Wood, 11).unwrap();
        assert_eq!(w.settlement(c).unwrap().stock(Resource::Wood), 99);
        let id = w
            .offer_processing_v6(a, c, RecipeV6::DemolishStorage, 100)
            .unwrap();
        finish(&mut w, id);
        assert!(!w.settlement(c).unwrap().has_storage());
        assert_eq!(w.settlement(c).unwrap().stock(Resource::Wood), 99);
        assert!(w.valid());
    }
    #[test]
    fn existing_buildings_upgrade_without_second_consumption() {
        let mut w = WorldV3::canonical_v5(7);
        let c = w.establish_settlement(1, "Camp").unwrap();
        let k = StructureKind::BasicShelter;
        build_fixture(&mut w, c, k);
        let before = w.consumed;
        let old = w.to_json().unwrap();
        w.enable_v6().unwrap();
        assert_eq!(w.consumed, before);
        assert_eq!(w.condition_v6(c, k).unwrap().material, k.recipe());
        assert_eq!(w.structural_totals_v6().unwrap().0, [0, 0, 10, 4, 2, 0]);
        assert_eq!(WorldV3::from_json(&old).unwrap().to_json().unwrap(), old);
        assert!(w.valid());
    }

    #[test]
    fn actual_seed_plant_growth_harvest_and_provenance() {
        // Choose a moderate initial growing season, not an invented guaranteed harvest.
        let seed = (1..200)
            .find(|seed| {
                (1..=65)
                    .filter(|day| {
                        let wx = weather_for(*seed, Position::ORIGIN.chunk(), *day);
                        (50..=350).contains(&wx.temperature_deci_c)
                    })
                    .count()
                    > 50
            })
            .unwrap();
        let mut w = WorldV3::synthetic_region_v6(seed, 4).unwrap();
        let c = w.establish_settlement(1, "Camp").unwrap();
        for id in 2..=4 {
            let _ = w.invite_member(c, id).unwrap();
        }
        put_raw(&mut w, c, Resource::Food, 2);
        put_raw(&mut w, c, Resource::Water, 40);
        assert_eq!(
            w.offer_processing_v6(actor_at(&w, c), c, RecipeV6::HarvestCrop, 100),
            Err(V3Error::Invalid)
        );
        let select = w
            .offer_processing_v6(actor_at(&w, c), c, RecipeV6::SelectSeed, 100)
            .unwrap();
        finish(&mut w, select);
        assert_eq!(w.goods_stock_v6(c).unwrap()[GoodV6::CropSeed.index()], 1);
        let plant = w
            .offer_processing_v6(actor_at(&w, c), c, RecipeV6::PlantCrop, 100)
            .unwrap();
        finish(&mut w, plant);
        assert_eq!(w.goods_stock_v6(c).unwrap()[GoodV6::CropSeed.index()], 0);
        assert_eq!(w.agriculture_totals_v6().unwrap().0, 1);
        let mut split = w.clone();
        let mut days = 0;
        while !w.farm_plot_v6(c).is_some_and(FarmPlotV6::ripe) && days < 85 {
            w.advance(1, u32::MAX).unwrap();
            days += 1;
        }
        assert!(w.farm_plot_v6(c).is_some_and(FarmPlotV6::ripe));
        let mut progress = split.advance(days, 1).unwrap();
        while progress.pending_days > 0 {
            split = WorldV3::from_json(&split.to_json().unwrap()).unwrap();
            progress = split.advance(0, 79).unwrap();
        }
        assert_eq!(split.hash().unwrap(), w.hash().unwrap());
        let harvest = w
            .offer_processing_v6(actor_at(&w, c), c, RecipeV6::HarvestCrop, 100)
            .unwrap();
        finish(&mut w, harvest);
        let result = w.processing_job_v6(harvest).unwrap().result_units;
        assert!((1..=18).contains(&result));
        assert_eq!(w.agriculture_totals_v6().unwrap().2, u64::from(result));
        assert!(w.farm_plot_v6(c).is_none());
        let wild_food = w
            .chunks
            .values()
            .map(|chunk| chunk.gathered[Resource::Food.index()])
            .sum::<u64>();
        assert_eq!(
            w.gathered[Resource::Food.index()],
            wild_food + u64::from(result)
        );
        assert!(w.settlement(c).unwrap().stock(Resource::Food) > 0);
        assert!(w.valid());
        let mut forged = w.clone();
        // A corrupt counter must be rejected even with a recomputed state hash.
        forged.economy_v6.as_mut().unwrap().failed_crops = u64::MAX;
        assert!(matches!(
            WorldV3::from_json(&forged.to_json().unwrap()),
            Err(V3Error::BadSave)
        ));
        let mut forged = w.clone();
        forged.economy_v6.as_mut().unwrap().cultivated_food += 1;
        assert!(WorldV3::from_json(&forged.to_json().unwrap()).is_err());
    }
    #[test]
    fn crop_failure_preserves_inventory_and_cancels_invalid_harvest() {
        let (mut w, c) = camp();
        put_raw(&mut w, c, Resource::Food, 2);
        let select = w
            .offer_processing_v6(actor_at(&w, c), c, RecipeV6::SelectSeed, 100)
            .unwrap();
        finish(&mut w, select);
        let plant = w
            .offer_processing_v6(actor_at(&w, c), c, RecipeV6::PlantCrop, 100)
            .unwrap();
        finish(&mut w, plant);
        // Exercise the actual failure tick with a damaged mature plot fixture.
        // No stock or resource provenance is forged.
        let day = w.day;
        let p = w.economy_v6.as_mut().unwrap().farms.get_mut(&c).unwrap();
        p.planted_day = day.saturating_sub(91);
        p.growth = 20;
        p.health = 1;
        let planted = p.planted_day;
        let job = w
            .offer_processing_v6(actor_at(&w, c), c, RecipeV6::HarvestCrop, 100)
            .unwrap();
        let fail_day = (day.div_ceil(3) + 1) * 3;
        // Direct tick is intentional: test the weather/standing-crop phase without
        // allowing a worker to harvest before the scheduled decay.
        if fail_day - planted > 90 {
            w.farm_tick_v6(c, fail_day).unwrap();
            assert!(w.farm_plot_v6(c).is_none());
            assert_eq!(
                w.processing_job_v6(job).unwrap().state,
                ProcessingStateV6::Cancelled
            );
            assert_eq!(w.agriculture_totals_v6().unwrap().1, 1);
            assert_eq!(w.agriculture_totals_v6().unwrap().2, 0);
        } else {
            // Initial world is younger than 91d. Mature crop failure is still
            // exercised at day 93 without advancing unrelated survival systems.
            w.farm_tick_v6(c, 93).unwrap();
            assert!(w.farm_plot_v6(c).is_none());
            assert_eq!(
                w.processing_job_v6(job).unwrap().state,
                ProcessingStateV6::Cancelled
            );
        }
        assert_eq!(w.agriculture_totals_v6().unwrap().2, 0);
    }

    #[test]
    fn actual_treatment_distribution_drinking_and_two_day_heat_service() {
        let (mut w, c) = camp();
        put_raw(&mut w, c, Resource::Wood, 5);
        put_raw(&mut w, c, Resource::Stone, 1);
        put_raw(&mut w, c, Resource::Fiber, 1);
        put_raw(&mut w, c, Resource::Water, 2);
        for recipe in [
            RecipeV6::PrimitiveTool,
            RecipeV6::SplitTimber,
            RecipeV6::SplitTimber,
            RecipeV6::RecoverFuel,
            RecipeV6::TreatWater,
        ] {
            let job = w
                .offer_processing_v6(actor_at(&w, c), c, recipe, 100)
                .unwrap();
            finish(&mut w, job);
        }
        let goods = w.goods_stock_v6(c).unwrap();
        assert_eq!(goods[GoodV6::PotableWater.index()], 2);
        assert_eq!(goods[GoodV6::Ash.index()], 1);
        assert_eq!(goods[GoodV6::Fuel.index()], 1);
        assert_eq!(w.utilities_v6(c).unwrap().treatment_jobs, 1);
        let a = actor_at(&w, c);
        w.withdraw_good_v6(a, c, GoodV6::PotableWater, 1).unwrap();
        let raw = w.entity(a).unwrap().inventory(Resource::Water);
        w.advance(1, u32::MAX).unwrap();
        assert_eq!(w.potable_consumed_v6(), 1);
        assert_eq!(
            w.personal_goods_v6(a).unwrap()[GoodV6::PotableWater.index()],
            0
        );
        assert_eq!(w.entity(a).unwrap().inventory(Resource::Water), raw);
        assert_eq!(w.entity(a).unwrap().thirst, 0);
        assert!(w.valid());
        let job = w
            .offer_processing_v6(actor_at(&w, c), c, RecipeV6::HeatCamp, 100)
            .unwrap();
        finish(&mut w, job);
        let u = w.utilities_v6(c).unwrap();
        assert_eq!(u.heat_jobs, 1);
        assert_eq!(w.goods_stock_v6(c).unwrap()[GoodV6::Ash.index()], 2);
        assert_eq!(w.goods_stock_v6(c).unwrap()[GoodV6::Fuel.index()], 0);
        let a = actor_at(&w, c);
        assert!(!w.heated_member_v6(a, u.last_heat_day));
        assert!(w.heated_member_v6(a, u.last_heat_day + 1));
        assert!(w.heated_member_v6(a, u.last_heat_day + 2));
        assert!(!w.heated_member_v6(a, u.last_heat_day + 3));
        let clone = WorldV3::from_json(&w.to_json().unwrap()).unwrap();
        assert_eq!(w.hash().unwrap(), clone.hash().unwrap());
        let mut forged = w.clone();
        forged.economy_v6.as_mut().unwrap().potable_consumed += 1;
        assert!(WorldV3::from_json(&forged.to_json().unwrap()).is_err());
    }

    #[test]
    fn processed_goods_and_raw_barter_conserve_both_ledgers() {
        let (mut w, c) = camp();
        put_raw(&mut w, c, Resource::Wood, 3);
        put_raw(&mut w, c, Resource::Stone, 1);
        put_raw(&mut w, c, Resource::Fiber, 1);
        for recipe in [RecipeV6::PrimitiveTool, RecipeV6::SplitTimber] {
            let job = w
                .offer_processing_v6(actor_at(&w, c), c, recipe, 100)
                .unwrap();
            finish(&mut w, job);
        }
        let a = actor_at(&w, c);
        let b = w
            .spawn_synthetic(SpeciesId::Human, 22, w.entity(a).unwrap().position())
            .unwrap();
        w.gather(b, Resource::Stone, 3).unwrap();
        w.withdraw_good_v6(a, c, GoodV6::SplitTimber, 1).unwrap();
        let offer = BarterLegV6 {
            asset: BarterAssetV6::Good(GoodV6::SplitTimber),
            amount: 1,
        };
        let request = BarterLegV6 {
            asset: BarterAssetV6::Raw(Resource::Stone),
            amount: 1,
        };
        let id = w.offer_barter_v6(a, b, offer, request).unwrap();
        assert_eq!(
            w.barter_offer_v6(id).unwrap().status,
            BarterStatusV6::Pending
        );
        assert_eq!(
            w.personal_goods_v6(a).unwrap()[GoodV6::SplitTimber.index()],
            0
        );
        assert_eq!(
            w.transfer_good_v6(a, b, GoodV6::SplitTimber, 1),
            Err(V3Error::Insufficient)
        );
        let raw_total = w.entity(a).unwrap().inventory(Resource::Stone);
        w.barter_tick_v6(b, w.day + 1);
        assert_eq!(
            w.barter_offer_v6(id).unwrap().status,
            BarterStatusV6::Accepted
        );
        assert_eq!(
            w.entity(a).unwrap().inventory(Resource::Stone),
            raw_total + 1
        );
        assert_eq!(w.entity(b).unwrap().inventory(Resource::Stone), 2);
        assert_eq!(
            w.personal_goods_v6(b).unwrap()[GoodV6::SplitTimber.index()],
            1
        );
        w.advance(1, u32::MAX).unwrap();
        assert!(w.valid());
    }
    fn cleanup_fixture_v9() -> (WorldV3, u64) {
        let (mut w, c) = camp();
        w.enable_v7().unwrap();
        w.enable_v8().unwrap();
        w.enable_v9().unwrap();
        put_raw(&mut w, c, Resource::Wood, 5);
        put_raw(&mut w, c, Resource::Stone, 1);
        put_raw(&mut w, c, Resource::Fiber, 1);
        put_raw(&mut w, c, Resource::Water, 2);
        for recipe in [
            RecipeV6::PrimitiveTool,
            RecipeV6::SplitTimber,
            RecipeV6::SplitTimber,
            RecipeV6::RecoverFuel,
            RecipeV6::TreatWater,
        ] {
            let id = w
                .offer_processing_v6(actor_at(&w, c), c, recipe, 100)
                .unwrap();
            finish(&mut w, id);
        }
        assert_eq!(
            w.goods_stock_v6(c).unwrap()[GoodV6::PotableWater.index()],
            2
        );
        (w, c)
    }
    fn cleanup_offer_v9(w: &mut WorldV3, c: u64) -> (u64, u64) {
        for _ in 0..8 {
            let members: Vec<_> = w.settlement(c).unwrap().members().collect();
            for a in members {
                if let Ok(id) = w.offer_sanitation_v9(a, c) {
                    return (a, id);
                }
            }
            w.advance(1, u32::MAX).unwrap();
        }
        panic!("no actual eligible cleanup organizer")
    }
    #[test]
    fn actual_cleanup_uses_owned_potable_stock_and_expires_in_place() {
        let (mut w, c) = cleanup_fixture_v9();
        let (a, id) = cleanup_offer_v9(&mut w, c);
        assert_eq!(
            w.goods_stock_v6(c).unwrap()[GoodV6::PotableWater.index()],
            1
        );
        assert_eq!(w.sanitation_reserved_mass_v9(c), 1);
        assert_eq!(
            w.withdraw_good_v6(a, c, GoodV6::PotableWater, 2),
            Err(V3Error::Insufficient)
        );
        w.cancel_sanitation_v9(a, id).unwrap();
        assert_eq!(
            w.goods_stock_v6(c).unwrap()[GoodV6::PotableWater.index()],
            2
        );
        let (_, id) = cleanup_offer_v9(&mut w, c);
        let original = w.clone();
        let day = w.day;
        for _ in 0..8 {
            if w.sanitation_job_v9(id).unwrap().status != SanitationStatusV9::Open {
                break;
            }
            w.advance(1, u32::MAX).unwrap();
        }
        let j = w.sanitation_job_v9(id).unwrap();
        assert_eq!(j.status, SanitationStatusV9::Completed);
        assert!(j.worker.is_some());
        assert_eq!(w.sanitation_spent_v9(), 1);
        assert_eq!(w.sanitation_reserved_mass_v9(c), 0);
        assert_eq!(
            w.goods_stock_v6(c).unwrap()[GoodV6::PotableWater.index()],
            1
        );
        let t = j.ended_day.unwrap();
        assert!(!w.sanitation_service_v9(c, t));
        assert!(w.sanitation_service_v9(c, t + 1) && w.sanitation_service_v9(c, t + 2));
        assert!(!w.sanitation_service_v9(c, t + 3));
        assert_eq!(
            w.processing_totals_v6().unwrap().3[GoodV6::PotableWater.index()],
            w.potable_consumed_v6() + w.sanitation_spent_v9()
        );
        let mut split = original;
        let mut p = split.advance(w.day - day, 1).unwrap();
        while p.pending_days > 0 {
            split = WorldV3::from_json(&split.to_json().unwrap()).unwrap();
            p = split.advance(0, 23).unwrap();
        }
        assert_eq!(split.hash().unwrap(), w.hash().unwrap());
        assert!(w.valid());
        // Exact game-risk hook comparison using the real completed service.
        // New explicit synthetic residents have no previous disease history.
        let mut protected = w.clone();
        let mut selected = None;
        for _ in 0..64 {
            let actor = protected
                .spawn_synthetic(SpeciesId::Human, 22, Position::ORIGIN)
                .unwrap();
            if !protected.invite_member(c, actor).unwrap() {
                continue;
            }
            for day in [t + 1, t + 2] {
                let roll = mix(protected.seed
                    ^ actor.rotate_left(31)
                    ^ u64::from(day)
                    ^ 0x712f_8bf5_34de_837a)
                    % 100;
                if (8..12).contains(&roll) {
                    selected = Some((actor, day));
                    break;
                }
            }
            if selected.is_some() {
                break;
            }
        }
        let (actor, day) = selected.expect("same deterministic environmental roll");
        assert!(protected.sanitation_active_v9(actor, day));
        let mut unprotected = protected.clone();
        unprotected.leave_settlement(actor).unwrap();
        assert!(!unprotected.sanitation_active_v9(actor, day));
        protected.disease_step_v9(actor, day, true, 2, false);
        unprotected.disease_step_v9(actor, day, true, 2, false);
        assert_eq!(
            protected.disease_stage_v9(actor),
            Some(DiseaseStageV9::Susceptible)
        );
        assert_eq!(
            unprotected.disease_stage_v9(actor),
            Some(DiseaseStageV9::Exposed)
        );
        // Direct future-day hook comparison intentionally does not advance
        // unrelated world state; actual service and material ledger above are committed.
    }
    #[test]
    fn cleanup_unstaffed_expiry_returns_reserved_water_not_a_fake_service() {
        let (mut w, c) = cleanup_fixture_v9();
        let (_, id) = cleanup_offer_v9(&mut w, c);
        let members: Vec<_> = w.settlement(c).unwrap().members().collect();
        w.spawn_synthetic(SpeciesId::Human, 22, Position { x: 5, y: 0 })
            .unwrap();
        for a in members {
            w.retire_synthetic(a).unwrap();
        }
        w.advance(8, u32::MAX).unwrap();
        assert_eq!(
            w.sanitation_job_v9(id).unwrap().status,
            SanitationStatusV9::Expired
        );
        assert_eq!(
            w.goods_stock_v6(c).unwrap()[GoodV6::PotableWater.index()],
            2
        );
        assert_eq!(w.sanitation_spent_v9(), 0);
        assert!(!w.sanitation_service_v9(c, w.day));
        assert!(w.valid());
    }
    // Append inside existing economy_v6.rs test module to reuse proven actual fixtures.
    fn coastal_site_v12(actors: u32) -> (WorldV3, u64) {
        let seed = 7;
        let chunk = (-12..13)
            .flat_map(|x| (-12..13).map(move |y| ChunkCoord { x, y }))
            .find(|c| {
                terrain_for(seed, *c) == Terrain::Coast
                    && (1..=20).any(|d| {
                        inundation_severity_v12(Terrain::Coast, weather_for(seed, *c, d)) > 0
                    })
            })
            .unwrap();
        let pos = Position {
            x: chunk.x * CHUNK_SIDE,
            y: chunk.y * CHUNK_SIDE,
        };
        let mut w = WorldV3::synthetic_region_v11(seed, 1).unwrap();
        let founder = w.spawn_synthetic(SpeciesId::Human, 24, pos).unwrap();
        let id = w
            .establish_settlement(founder, "Coastal test settlement")
            .unwrap();
        for _ in 1..actors {
            let actor = w.spawn_synthetic(SpeciesId::Human, 25, pos).unwrap();
            let _ = w.invite_member(id, actor).unwrap();
        }
        (w, id)
    }
    #[test]
    fn inundation_scheduler_conserves_owned_food_and_replays_without_interest() {
        let (mut w, c) = coastal_site_v12(1);
        put_raw(&mut w, c, Resource::Food, 70);
        // This site is empty, not deleted or moved; the unrelated original
        // synthetic actor stays alive and keeps the shared world progressing.
        let founder = w.settlement(c).unwrap().members().next().unwrap();
        w.leave_settlement(founder).unwrap();
        w.retire_synthetic(founder).unwrap();
        w.gather(1, Resource::Food, 25).unwrap();
        w.gather(1, Resource::Water, 25).unwrap();
        w.enable_v12().unwrap();
        let pos = w.settlement(c).unwrap().position();
        let event_day = (1..=250)
            .find(|d| w.inundation_at_v12(pos, *d).unwrap() > 0)
            .unwrap();
        let mut split = w.clone();
        w.advance(event_day, u32::MAX).unwrap();
        let mut p = split.advance(event_day, 1).unwrap();
        while p.pending_days > 0 {
            split = WorldV3::from_json(&split.to_json().unwrap()).unwrap();
            p = split.advance(0, 137).unwrap();
        }
        assert_eq!(w.hash().unwrap(), split.hash().unwrap());
        let record = w.inundation_record_v12(c).unwrap();
        assert_eq!(record.last_day, event_day);
        assert_eq!(record.affected_days, 1);
        // Ordinary food aging might already have consumed stock before the
        // first inundation; total spoilage is always real and conserved.
        let spoiled = w.storage_metrics_v6(c).unwrap().2;
        assert!(record.food_spoiled_total > 0);
        assert!(record.food_spoiled_total <= spoiled);
        assert_eq!(
            w.goods_stock_v6(c).unwrap()[GoodV6::OrganicWaste.index()] as u64,
            spoiled
        );
        assert_eq!(
            w.settlement(c).unwrap().stock(Resource::Food) as u64 + spoiled,
            70
        );
        assert!(w.valid());
        let mut forged = w.clone();
        forged
            .inundation_v12
            .as_mut()
            .unwrap()
            .records
            .get_mut(&c)
            .unwrap()
            .food_spoiled_total = spoiled + 1;
        assert!(WorldV3::from_json(&forged.to_json().unwrap()).is_err());
    }
    #[test]
    fn inundation_damages_actual_structure_crop_and_releases_harvest_reservation() {
        let (mut w, c) = coastal_site_v12(10);
        let k = StructureKind::BasicShelter;
        build_fixture(&mut w, c, k);
        put_raw(&mut w, c, Resource::Food, 2);
        put_raw(&mut w, c, Resource::Water, 20);
        let select = w
            .offer_processing_v6(actor_at(&w, c), c, RecipeV6::SelectSeed, 100)
            .unwrap();
        finish(&mut w, select);
        let plant = w
            .offer_processing_v6(actor_at(&w, c), c, RecipeV6::PlantCrop, 100)
            .unwrap();
        finish(&mut w, plant);
        // Controlled damaged mature standing plot, with actual sown seed.
        // No manufactured inventory/recipe/resource is forged.
        let p = w.economy_v6.as_mut().unwrap().farms.get_mut(&c).unwrap();
        p.growth = 20;
        p.health = 1;
        let job = w
            .offer_processing_v6(actor_at(&w, c), c, RecipeV6::HarvestCrop, 100)
            .unwrap();
        put_raw(&mut w, c, Resource::Food, 20);
        w.enable_v12().unwrap();
        let pos = w.settlement(c).unwrap().position();
        let day = (w.day + 1..=w.day + 250)
            .find(|d| w.inundation_at_v12(pos, *d).unwrap() > 0)
            .unwrap();
        let before = w.condition_v6(c, k).unwrap().clone();
        let food = w.settlement(c).unwrap().stock(Resource::Food);
        let waste = w.goods_stock_v6(c).unwrap()[GoodV6::OrganicWaste.index()];
        let structure_totals = w.structural_totals_v6().unwrap();
        let fail_count = w.agriculture_totals_v6().unwrap().1;
        let gathered = w.gathered;
        // Isolated transaction test: actual forecast day, directly execute its
        // economy hook without advancing competing worker/ordinary weather.
        w.inundation_economy_tick_v12(c, day).unwrap();
        let event = w.inundation_record_v12(c).unwrap().clone();
        assert!(event.last_impact.crop_failed);
        assert_eq!(event.last_impact.crop_health_lost, 1);
        assert!(event.last_impact.structure_wear > 0);
        assert_eq!(
            w.condition_v6(c, k).unwrap().durability,
            before.durability - event.last_impact.structure_wear as u8
        );
        assert_eq!(w.condition_v6(c, k).unwrap().material, before.material);
        assert_eq!(w.structural_totals_v6().unwrap(), structure_totals);
        assert_eq!(w.agriculture_totals_v6().unwrap().1, fail_count + 1);
        assert_eq!(
            w.processing_job_v6(job).unwrap().state,
            ProcessingStateV6::Cancelled
        );
        assert!(w.farm_plot_v6(c).is_none());
        assert_eq!(w.gathered, gathered);
        assert_eq!(
            w.settlement(c).unwrap().stock(Resource::Food),
            food - event.last_impact.food_spoiled
        );
        assert_eq!(
            w.goods_stock_v6(c).unwrap()[GoodV6::OrganicWaste.index()],
            waste + event.last_impact.food_spoiled
        );
        let hash = w.hash().unwrap();
        w.inundation_economy_tick_v12(c, day).unwrap();
        assert_eq!(w.hash().unwrap(), hash);
    }
    #[test]
    fn flood_terrain_weather_and_legacy_version_remain_explicit() {
        let (mut w, c) = coastal_site_v12(1);
        let seed = w.seed;
        let pos = w.settlement(c).unwrap().position();
        let day = (1..=365)
            .find(|d| {
                inundation_severity_v12(Terrain::Coast, weather_for(seed, pos.chunk(), *d)) > 0
            })
            .unwrap();
        let wx = weather_for(seed, pos.chunk(), day);
        assert_eq!(inundation_severity_v12(Terrain::Plains, wx), 0);
        assert_eq!(w.inundation_level_v12(pos, day), 0);
        assert_eq!(w.inundation_at_v12(pos, day), Err(V3Error::Invalid));
        let original = w.to_json().unwrap();
        let original_hash = w.hash().unwrap();
        let mut old = WorldV3::from_json(&original).unwrap();
        old.inundation_economy_tick_v12(c, day).unwrap();
        assert_eq!(old.hash().unwrap(), original_hash);
        w.enable_v12().unwrap();
        assert!(w.inundation_at_v12(pos, day).unwrap() > 0);
        assert_eq!(
            WorldV3::from_json(&original).unwrap().hash().unwrap(),
            original_hash
        );
        assert_eq!(w.spatial_version(), 12);
    }
    // Insert inside economy_v6.rs tests (existing put_raw, cleanup fixture helpers).
    fn ration_camp_v15(food: u32, water: u32, enabled: bool) -> (WorldV3, u64) {
        let mut w = WorldV3::synthetic_region_v15(7, 1).unwrap();
        assert!(!w.ration_summary_v15().unwrap().enabled);
        let c = w.establish_settlement(1, "Ration camp").unwrap();
        if food > 0 {
            put_raw(&mut w, c, Resource::Food, food);
        }
        if water > 0 {
            put_raw(&mut w, c, Resource::Water, water);
        }
        w.set_rationing_v15(enabled).unwrap();
        (w, c)
    }
    #[test]
    fn actual_communal_rations_v15_prevent_unnecessary_wild_harvest_and_replay() {
        let (mut w, c) = ration_camp_v15(5, 5, true);
        let before = w.clone();
        let gathered = w.gathered;
        let consumed = w.consumed;
        w.advance(1, u32::MAX).unwrap();
        let s = w.ration_summary_v15().unwrap();
        assert_eq!(s.issued, [1, 1, 0]);
        assert_eq!(s.consumed, [1, 1, 0]);
        assert_eq!(w.ration_settlement_v15(c).unwrap().issued_today, [1, 1, 0]);
        assert_eq!(w.settlement(c).unwrap().stock(Resource::Food), 4);
        assert_eq!(w.settlement(c).unwrap().stock(Resource::Water), 4);
        assert_eq!(
            w.gathered[Resource::Food.index()],
            gathered[Resource::Food.index()]
        );
        assert_eq!(
            w.gathered[Resource::Water.index()],
            gathered[Resource::Water.index()]
        );
        assert_eq!(
            w.consumed[Resource::Food.index()],
            consumed[Resource::Food.index()] + 1
        );
        assert_eq!(
            w.consumed[Resource::Water.index()],
            consumed[Resource::Water.index()] + 1
        );
        assert_eq!(w.entity(1).unwrap().inventory(Resource::Food), 0);
        assert_eq!(w.entity(1).unwrap().inventory(Resource::Water), 0);
        for id in 1..=2 {
            let e = w.ration_event_v15(id).unwrap();
            assert_eq!((e.actor, e.settlement, e.day, e.stock_before), (1, c, 1, 5));
            assert!(e.consumed);
        }
        let mut split = before;
        let mut p = split.advance(1, 1).unwrap();
        while p.pending_days > 0 {
            split = WorldV3::from_json(&split.to_json().unwrap()).unwrap();
            p = split.advance(0, 3).unwrap();
        }
        assert_eq!(w.hash().unwrap(), split.hash().unwrap());
        let compact = w.to_compact_v15().unwrap();
        let restored = WorldV3::from_compact_v15(&compact).unwrap();
        assert_eq!(w.hash().unwrap(), restored.hash().unwrap());
        assert_eq!(w.ration_summary_v15(), restored.ration_summary_v15());
        assert!(w.valid());
        let mut forged = w.clone();
        forged
            .rations_v15
            .as_mut()
            .unwrap()
            .settlements
            .get_mut(&c)
            .unwrap()
            .issued[0] += 1;
        assert!(WorldV3::from_json(&forged.to_json().unwrap()).is_err());
        let mut forged = w.clone();
        forged
            .rations_v15
            .as_mut()
            .unwrap()
            .recent
            .front_mut()
            .unwrap()
            .stock_before = 0;
        assert!(WorldV3::from_json(&forged.to_json().unwrap()).is_err());
    }
    #[test]
    fn ration_own_supplies_and_insufficient_stock_fallback_remain_actual() {
        let (mut own, c) = ration_camp_v15(5, 5, true);
        own.gather(1, Resource::Food, 3).unwrap();
        own.gather(1, Resource::Water, 3).unwrap();
        own.advance(1, u32::MAX).unwrap();
        assert_eq!(own.ration_summary_v15().unwrap().issued, [0; 3]);
        assert_eq!(own.settlement(c).unwrap().stock(Resource::Food), 5);
        assert_eq!(own.settlement(c).unwrap().stock(Resource::Water), 5);
        let (mut w, c) = ration_camp_v15(1, 0, true);
        let before = w.gathered;
        w.advance(1, u32::MAX).unwrap();
        assert_eq!(w.ration_summary_v15().unwrap().consumed, [1, 0, 0]);
        assert_eq!(w.settlement(c).unwrap().stock(Resource::Food), 0);
        assert_eq!(
            w.gathered[Resource::Food.index()],
            before[Resource::Food.index()]
        );
        assert_eq!(
            w.gathered[Resource::Water.index()],
            before[Resource::Water.index()] + 1
        );
        w.advance(1, u32::MAX).unwrap();
        assert_eq!(w.ration_summary_v15().unwrap().issued, [1, 0, 0]);
        assert_eq!(
            w.gathered[Resource::Food.index()],
            before[Resource::Food.index()] + 1
        );
        assert!(w.valid());
    }
    #[test]
    fn ration_access_and_capacity_cannot_touch_nonmember_or_reserved_stock() {
        let (mut w, c) = ration_camp_v15(2, 0, true);
        let job = w
            .offer_processing_v6(1, c, RecipeV6::SelectSeed, 100)
            .unwrap();
        assert_eq!(
            w.processing_job_v6(job).unwrap().raw[Resource::Food.index()],
            2
        );
        assert_eq!(w.settlement(c).unwrap().stock(Resource::Food), 0);
        let before = w.gathered;
        w.advance(1, u32::MAX).unwrap();
        assert_eq!(w.ration_summary_v15().unwrap().issued, [0; 3]);
        assert_eq!(
            w.gathered[Resource::Food.index()],
            before[Resource::Food.index()] + 1
        );
        assert!(w.valid());
        let (mut w, c) = ration_camp_v15(5, 5, true);
        let local = w
            .spawn_synthetic(SpeciesId::Human, 25, Position::ORIGIN)
            .unwrap();
        let remote = w
            .spawn_synthetic(SpeciesId::Human, 25, Position { x: 4, y: 0 })
            .unwrap();
        let minor = w
            .spawn_synthetic(SpeciesId::Human, 17, Position::ORIGIN)
            .unwrap();
        assert!(w
            .issue_raw_ration_v15(local, 1, RationKindV15::Food)
            .unwrap()
            .is_none());
        assert!(w
            .issue_raw_ration_v15(remote, 1, RationKindV15::Food)
            .unwrap()
            .is_none());
        assert!(w
            .issue_raw_ration_v15(minor, 1, RationKindV15::Food)
            .unwrap()
            .is_none());
        w.gather(1, Resource::Wood, 100).unwrap();
        assert!(w
            .issue_raw_ration_v15(1, 1, RationKindV15::Food)
            .unwrap()
            .is_none());
        assert_eq!(w.settlement(c).unwrap().stock(Resource::Food), 5);
        assert_eq!(w.ration_summary_v15().unwrap().issued, [0; 3]);
        assert!(w.valid());
        // An existing member who actually travels away is still a member,
        // but cannot take communal stock from another location.
        let mut found = false;
        for seed in 1..=128 {
            let mut x = WorldV3::synthetic_region_v15(seed, 1).unwrap();
            let site = x.establish_settlement(1, "Travel camp").unwrap();
            put_raw(&mut x, site, Resource::Food, 4);
            if x.offer_destination(1, Position { x: 6, y: 0 }).unwrap() != TravelReply::Accepted {
                continue;
            }
            x.advance(1, u32::MAX).unwrap();
            if x.entity(1).unwrap().position() == Position::ORIGIN
                || x.memberships.get(&1) != Some(&site)
            {
                continue;
            }
            x.set_rationing_v15(true).unwrap();
            assert!(x
                .issue_raw_ration_v15(1, x.completed_day() + 1, RationKindV15::Food)
                .unwrap()
                .is_none());
            assert_eq!(x.settlement(site).unwrap().stock(Resource::Food), 4);
            found = true;
            break;
        }
        assert!(found, "actual remote member fixture");
    }
    #[test]
    fn actual_communal_potable_rations_v15_preserve_cleanup_reservation_and_use_ledger() {
        let (old, c) = cleanup_fixture_v9();
        let (mut w, _) = migrate_to_v15(&old.to_compact_v9().unwrap()).unwrap();
        assert_eq!(
            w.goods_stock_v6(c).unwrap()[GoodV6::PotableWater.index()],
            2
        );
        let (_, job) = cleanup_offer_v9(&mut w, c);
        assert_eq!(w.sanitation_reserved_mass_v9(c), 1);
        assert_eq!(
            w.goods_stock_v6(c).unwrap()[GoodV6::PotableWater.index()],
            1
        );
        let raw = w.consumed[Resource::Water.index()];
        let potable = w.potable_consumed_v6();
        let spent = w.sanitation_spent_v9();
        let living = w.get_living_humans() as u64;
        w.set_rationing_v15(true).unwrap();
        w.advance(1, u32::MAX).unwrap();
        let s = w.ration_summary_v15().unwrap();
        assert_eq!(s.issued[2], 1);
        assert_eq!(s.consumed[2], 1);
        assert_eq!(w.potable_consumed_v6(), potable + 1);
        assert_eq!(
            w.goods_stock_v6(c).unwrap()[GoodV6::PotableWater.index()],
            0
        );
        assert!(matches!(
            w.sanitation_job_v9(job).unwrap().status,
            SanitationStatusV9::Open | SanitationStatusV9::Completed
        ));
        assert_eq!(
            u64::from(w.sanitation_reserved_mass_v9(c)) + w.sanitation_spent_v9() - spent,
            1
        );
        assert_eq!(
            w.processing_totals_v6().unwrap().3[GoodV6::PotableWater.index()],
            w.potable_consumed_v6() + w.sanitation_spent_v9()
        );
        // A processed drink does not add a second raw water consumption.
        assert!(w.consumed[Resource::Water.index()] - raw < living);
        assert!(w.valid());
    }
    #[test]
    fn rations_v15_off_by_default_and_legacy_spatial14_keeps_original_behavior() {
        let (mut new, c) = ration_camp_v15(5, 5, false);
        let initial = new.gathered;
        new.advance(1, u32::MAX).unwrap();
        assert_eq!(new.ration_summary_v15().unwrap().issued, [0; 3]);
        assert_eq!(new.settlement(c).unwrap().stock(Resource::Food), 5);
        assert_eq!(
            new.gathered[Resource::Food.index()],
            initial[Resource::Food.index()] + 1
        );
        let mut old = WorldV3::synthetic_region_v14(7, 1).unwrap();
        let c = old.establish_settlement(1, "Legacy camp").unwrap();
        put_raw(&mut old, c, Resource::Food, 5);
        put_raw(&mut old, c, Resource::Water, 5);
        let raw = old.to_compact_v14().unwrap();
        let mut restored = WorldV3::from_compact_v14(&raw).unwrap();
        old.advance(1, u32::MAX).unwrap();
        restored.advance(1, u32::MAX).unwrap();
        assert_eq!(old.hash().unwrap(), restored.hash().unwrap());
        assert_eq!(old.settlement(c).unwrap().stock(Resource::Food), 5);
        assert!(old.ration_summary_v15().is_none());
    }

    #[test]
    fn actual_communal_raw_ration_enters_existing_fictional_untreated_exposure_path() {
        let mut found = false;
        for seed in 1..=128 {
            let mut w = WorldV3::synthetic_region_v15(seed, 1).unwrap();
            let c = (-5..=5)
                .flat_map(|x| (-5..=5).map(move |y| ChunkCoord { x, y }))
                .find(|p| matches!(terrain_for(seed, *p), Terrain::Wetlands | Terrain::Coast));
            let Some(c) = c else {
                continue;
            };
            let pos = Position {
                x: c.x * CHUNK_SIDE,
                y: c.y * CHUNK_SIDE,
            };
            let actor = w.spawn_synthetic(SpeciesId::Human, 25, pos).unwrap();
            let site = w.establish_settlement(actor, "Raw draw test").unwrap();
            w.gather(actor, Resource::Water, 2).unwrap();
            w.deposit(actor, site, Resource::Water, 2).unwrap();
            w.set_rationing_v15(true).unwrap();
            w.advance(1, u32::MAX).unwrap();
            if w.disease_case_v9(actor)
                .is_some_and(|d| d.source == ExposureV9::Environment)
            {
                let e = w.ration_event_v15(1).unwrap();
                assert_eq!(e.actor, actor);
                assert_eq!(e.kind, RationKindV15::RawWater);
                assert!(e.consumed);
                assert_eq!(w.settlement(site).unwrap().stock(Resource::Water), 1);
                assert!(w.valid());
                found = true;
                break;
            }
        }
        assert!(
            found,
            "actual fictional environmental exposure after communal raw intake"
        );
    }
    fn shelter_camp_v16() -> (WorldV3, u64, Vec<u64>) {
        let (mut base, c) = camp();
        build_fixture(&mut base, c, StructureKind::BasicShelter);
        let (mut w, _) = migrate_to_v16(&base.to_json().unwrap()).unwrap();
        let pos = w.settlement(c).unwrap().position();
        // Real construction and actual admission; tests seed adult health and
        // fatigue to give each accepted resident a genuine reason to seek rest.
        let mut actors = Vec::new();
        for _ in 0..24 {
            let actor = w.spawn_synthetic(SpeciesId::Human, 25, pos).unwrap();
            if w.invite_member(c, actor).unwrap() {
                w.entities.get_mut(&actor).unwrap().health = 75;
                actors.push(actor);
                if actors.len() == 8 {
                    break;
                }
            }
        }
        assert_eq!(actors.len(), 8);
        assert_eq!(w.shelter_capacity_v16(c), 4);
        w.set_finite_shelter_v16(true).unwrap();
        assert!(w.valid());
        (w, c, actors)
    }
    #[test]
    fn shelter_v16_finite_real_daily_health_use_and_replay() {
        let (mut w, c, actors) = shelter_camp_v16();
        let day = w.day + 1;
        let mut unrestricted = w.clone();
        unrestricted.set_finite_shelter_v16(false).unwrap();
        let mut partial = w.clone();
        w.advance(1, u32::MAX).unwrap();
        unrestricted.advance(1, u32::MAX).unwrap();
        let mut p = partial.advance(1, 1).unwrap();
        while p.pending_days > 0 {
            partial = WorldV3::from_compact_v16(&partial.to_compact_v16().unwrap()).unwrap();
            p = partial.advance(0, 1).unwrap();
        }
        assert_eq!(w.hash().unwrap(), partial.hash().unwrap());
        let r = w.shelter_use_v16(c).unwrap();
        assert_eq!(r.last_day, day);
        assert_eq!(r.claims.len(), 4);
        assert_eq!(r.total_protected_days, 4);
        assert_eq!(w.shelter_summary_v16().unwrap().total_protected_days, 4);
        let claims: BTreeSet<_> = r.claims.iter().map(|x| x.actor).collect();
        let mut actual_effect = false;
        for actor in actors {
            if claims.contains(&actor) {
                continue;
            }
            let a = w.entities[&actor].medical.last_effects();
            let b = unrestricted.entities[&actor].medical.last_effects();
            assert_eq!(a.day, day);
            assert_eq!(b.day, day);
            // Compare actual health transition to unrestricted shelter,
            // rather than counting a decorative occupancy row.
            actual_effect |= a.exposure_damage > b.exposure_damage
                || a.health_recovered < b.health_recovered
                || a.injury_recovered < b.injury_recovered
                || a.illness_recovered < b.illness_recovered;
        }
        assert!(
            actual_effect,
            "unprotected residents must really differ in health"
        );
        assert!(w.valid());
        assert_eq!(w.shelter_availability_v16(c).unwrap().used_today, 0);
        assert_eq!(w.shelter_availability_v16(c).unwrap().day, day + 1);
        // No place is reserved for an actor who has not yet arrived.
        assert_eq!(
            w.shelter_availability_v16(c).unwrap().remaining,
            w.shelter_capacity_v16(c)
        );
        let mut forged = w.clone();
        let r = forged
            .shelter_v16
            .as_mut()
            .unwrap()
            .sites
            .get_mut(&c)
            .unwrap();
        r.claims[1].actor = r.claims[0].actor;
        assert!(WorldV3::from_json(&forged.to_json().unwrap()).is_err());
        let mut forged = w.clone();
        forged
            .shelter_v16
            .as_mut()
            .unwrap()
            .sites
            .get_mut(&c)
            .unwrap()
            .claims[3]
            .capacity_at_claim = 1;
        assert!(WorldV3::from_json(&forged.to_json().unwrap()).is_err());
        assert!(unrestricted.shelter_use_v16(c).is_none());
    }
    #[test]
    fn shelter_v16_damage_reduces_capacity_and_departed_claim_is_historical() {
        let (mut w, c, _) = shelter_camp_v16();
        // Controlled actual building-condition fixture, not an invented building.
        w.economy_v6
            .as_mut()
            .unwrap()
            .conditions
            .get_mut(&c)
            .unwrap()
            .shelter
            .as_mut()
            .unwrap()
            .durability = 49;
        assert_eq!(w.shelter_capacity_v16(c), 2);
        w.advance(1, u32::MAX).unwrap();
        let r = w.shelter_use_v16(c).unwrap().clone();
        assert_eq!(r.claims.len(), 2);
        let actor = r.claims[0].actor;
        if w.entities[&actor].life == Life::Alive {
            w.retire_synthetic(actor).unwrap();
        }
        assert!(!w.memberships.contains_key(&actor));
        assert_eq!(w.shelter_use_v16(c).unwrap(), &r);
        assert!(w.valid());
        // Lowering durability below the existing usability threshold disables
        // future protection. Previous health-use rows remain historical truth.
        w.economy_v6
            .as_mut()
            .unwrap()
            .conditions
            .get_mut(&c)
            .unwrap()
            .shelter
            .as_mut()
            .unwrap()
            .durability = 19;
        assert_eq!(w.shelter_capacity_v16(c), 0);
        assert!(!w.shelter_destination_v16(c, w.day + 1));
        w.advance(1, u32::MAX).unwrap();
        assert_eq!(w.shelter_use_v16(c).unwrap(), &r);
        assert_eq!(w.shelter_availability_v16(c).unwrap().remaining, 0);
        assert!(w.valid());
        let restored = WorldV3::from_compact_v16(&w.to_compact_v16().unwrap()).unwrap();
        assert_eq!(w.hash().unwrap(), restored.hash().unwrap());
    }
    #[test]
    fn shelter_v16_policy_and_old_domain_preserved() {
        let (mut old, c) = camp();
        build_fixture(&mut old, c, StructureKind::BasicShelter);
        let (old, _) = migrate_to_v15(&old.to_json().unwrap()).unwrap();
        let raw = old.to_compact_v15().unwrap();
        let hash = old.hash().unwrap();
        let (mut upgraded, receipt) = migrate_to_v16(&raw).unwrap();
        assert_eq!(receipt.source_hash, hash);
        assert_eq!(receipt.source_version, 15);
        assert_eq!(
            upgraded.shelter_summary_v16().unwrap().total_protected_days,
            0
        );
        assert!(!upgraded.shelter_summary_v16().unwrap().enabled);
        assert_eq!(old.to_compact_v15().unwrap(), raw);
        assert_eq!(
            WorldV3::from_compact_v15(&raw).unwrap().hash().unwrap(),
            hash
        );
        assert!(WorldV3::from_compact_v15(&upgraded.to_compact_v16().unwrap()).is_err());
        assert_eq!(upgraded.shelter_capacity_v16(c), 4);
        let day = upgraded.day + 1;
        upgraded.advance(2, 1).unwrap();
        assert_eq!(upgraded.set_finite_shelter_v16(true), Err(V3Error::Busy));
        assert_eq!(
            upgraded.shelter_summary_v16().unwrap().total_protected_days,
            0
        );
        assert!(upgraded.day < day + 1);
    }
    fn feed_worker_v19(w: &mut WorldV3, actor: u64) {
        for r in [Resource::Food, Resource::Water] {
            if w.entity(actor)
                .is_some_and(|e| e.life() == Life::Alive && e.inventory(r) < 8)
            {
                let _ = w.gather(actor, r, 8);
            }
        }
    }
    fn finish_worker_v19(w: &mut WorldV3, site: u64, job: u64, budget: u32) -> bool {
        for _ in 0..40 {
            if w.processing_job_v6(job).unwrap().state == ProcessingStateV6::Completed {
                return true;
            }
            if w.processing_job_v6(job).unwrap().state != ProcessingStateV6::Open
                || w.entity(1).unwrap().life() != Life::Alive
            {
                return false;
            }
            // Controlled accepted route back to the worksite. Actual processing
            // eligibility, general skill, willingness and lease remain unchanged.
            let at = w.settlement(site).unwrap().position();
            if w.entity(1).unwrap().position() != at {
                let _ = w.request_destination(1, at);
            }
            feed_worker_v19(w, 1);
            let Ok(mut p) = w.advance(1, budget) else {
                return false;
            };
            while p.pending_days > 0 {
                if budget != u32::MAX {
                    *w = WorldV3::from_compact_v19(&w.to_compact_v19().unwrap()).unwrap();
                }
                p = w.advance(0, budget).unwrap();
            }
        }
        w.processing_job_v6(job).unwrap().state == ProcessingStateV6::Completed
    }
    fn post_worker_recipe_v19(w: &mut WorldV3, site: u64, recipe: RecipeV6) -> Option<u64> {
        if w.entity(1)?.position() != w.settlement(site)?.position() {
            return None;
        }
        for (r, n) in [
            Resource::Food,
            Resource::Water,
            Resource::Wood,
            Resource::Stone,
            Resource::Fiber,
            Resource::Medicine,
        ]
        .into_iter()
        .zip(recipe.raw())
        {
            if n > 0 {
                w.gather(1, r, n).ok()?;
                w.deposit(1, site, r, n).ok()?;
            }
        }
        w.offer_processing_v6(1, site, recipe, 100).ok()
    }
    fn trained_worker_v19() -> (WorldV3, u64) {
        for seed in 1..=96 {
            if !matches!(
                terrain_for(seed, Position::ORIGIN.chunk()),
                Terrain::Plains | Terrain::Forest | Terrain::Hills | Terrain::Coast
            ) {
                continue;
            }
            let mut w = WorldV3::synthetic_region_v19(seed, 1).unwrap();
            let site = w.establish_settlement(1, "Workshop").unwrap();
            w.set_work_proficiency_v19(true).unwrap();
            feed_worker_v19(&mut w, 1);
            let mut made = 0;
            for _ in 0..3 {
                let Some(job) = post_worker_recipe_v19(&mut w, site, RecipeV6::PrimitiveTool)
                else {
                    break;
                };
                if !finish_worker_v19(&mut w, site, job, u32::MAX) {
                    break;
                }
                made += 1;
            }
            if made != 3 {
                continue;
            }
            let p = w.work_profile_v19(1).unwrap();
            assert_eq!(p.days, [6, 0, 0, 0, 0]);
            assert_eq!(p.work, [6, 0, 0, 0, 0]);
            if w.entity(1).unwrap().position() != w.settlement(site).unwrap().position() {
                continue;
            }
            // Pick an actual subsequent recipe where practiced efficiency
            // genuinely accelerates completion, not just a synthetic score.
            for delay in 0..4 {
                let mut base = w.clone();
                let mut waiting = true;
                for _ in 0..delay {
                    feed_worker_v19(&mut base, 1);
                    if base.advance(1, u32::MAX).is_err() {
                        waiting = false;
                        break;
                    }
                }
                if !waiting {
                    continue;
                }
                let Some(job) = post_worker_recipe_v19(&mut base, site, RecipeV6::SplitTimber)
                else {
                    continue;
                };
                let mut experienced = base.clone();
                let mut generic = base.clone();
                generic.set_work_proficiency_v19(false).unwrap();
                if !finish_worker_v19(&mut experienced, site, job, u32::MAX)
                    || !finish_worker_v19(&mut generic, site, job, u32::MAX)
                {
                    continue;
                }
                if experienced.day < generic.day
                    && experienced.work_profile_v19(1).unwrap().work[0]
                        - experienced.work_profile_v19(1).unwrap().days[0]
                        > 0
                {
                    return (base, site);
                }
            }
        }
        panic!("no real experienced worker acceleration fixture");
    }
    #[test]
    fn work_proficiency_v19_actual_craft_accelerates_same_recipe_and_tool_cost() {
        let (mut w, site) = trained_worker_v19();
        let job = w
            .processing_jobs_v6()
            .find(|j| j.state == ProcessingStateV6::Open && j.recipe == RecipeV6::SplitTimber)
            .unwrap()
            .id;
        let initial = w.clone();
        let start = w.day;
        struct Temp(std::path::PathBuf);
        impl Drop for Temp {
            fn drop(&mut self) {
                let _ = std::fs::remove_dir_all(&self.0);
            }
        }
        let dir = Temp(std::env::temp_dir().join(format!(
            "originai-proficiency-checkpoint-{}",
            std::process::id()
        )));
        std::fs::create_dir(&dir.0).unwrap();
        initial.save_checkpoint_v19(&dir.0).unwrap();
        let prior = w.processing_totals_v6().unwrap();
        let tools = w.storage_metrics_v6(site).unwrap().0;
        let stock = w.goods_stock_v6(site).unwrap();
        let mut generic = w.clone();
        generic.set_work_proficiency_v19(false).unwrap();
        assert!(finish_worker_v19(&mut w, site, job, u32::MAX));
        assert!(finish_worker_v19(&mut generic, site, job, u32::MAX));
        assert!(w.day < generic.day);
        let p = w.work_profile_v19(1).unwrap();
        assert_eq!(p.days, [7, 0, 0, 0, 0]);
        assert_eq!(p.work, [8, 0, 0, 0, 0]);
        assert_eq!(p.last_job, job);
        assert_eq!(p.last_units, 2);
        assert_eq!(p.last_domain, WorkDomainV19::MaterialCraft);
        assert_eq!(generic.work_profile_v19(1).unwrap().days, [6, 0, 0, 0, 0]);
        assert_eq!(w.proficiency_summary_v19().unwrap().bonus, [1, 0, 0, 0, 0]);
        assert_eq!(w.processing_job_v6(job).unwrap().progress, 2);
        assert_eq!(generic.processing_job_v6(job).unwrap().progress, 2);
        assert_eq!(
            w.processing_totals_v6().unwrap(),
            generic.processing_totals_v6().unwrap()
        );
        assert_eq!(
            w.processing_totals_v6().unwrap().0[Resource::Wood.index()],
            prior.0[Resource::Wood.index()] + 2
        );
        assert_eq!(
            w.goods_stock_v6(site).unwrap(),
            generic.goods_stock_v6(site).unwrap()
        );
        assert_eq!(
            w.goods_stock_v6(site).unwrap()[GoodV6::SplitTimber.index()],
            stock[GoodV6::SplitTimber.index()] + 1
        );
        assert_eq!(w.storage_metrics_v6(site).unwrap().0, tools - 1);
        assert_eq!(generic.storage_metrics_v6(site).unwrap().0, tools - 1);
        assert!(w.completed_day() - start < generic.completed_day() - start);
        let save = w.save_checkpoint_v19(&dir.0).unwrap();
        assert_eq!(
            WorldV3::load_checkpoint_v19(&dir.0)
                .unwrap()
                .0
                .hash()
                .unwrap(),
            w.hash().unwrap()
        );
        let slots = ["checkpoint-a.oai20d", "checkpoint-b.oai20d"];
        std::fs::write(dir.0.join(slots[save.slot as usize]), b"damaged").unwrap();
        let (prior, report) = WorldV3::load_checkpoint_v19(&dir.0).unwrap();
        assert!(report.invalid_peer);
        assert_eq!(prior.hash().unwrap(), initial.hash().unwrap());
        assert_eq!(
            prior.processing_job_v6(job).unwrap().state,
            ProcessingStateV6::Open
        );
        assert_eq!(prior.work_profile_v19(1).unwrap().days, [6, 0, 0, 0, 0]);
        let mut split = WorldV3::from_compact_v19(&initial.to_compact_v19().unwrap()).unwrap();
        assert!(finish_worker_v19(&mut split, site, job, 1));
        assert_eq!(w.hash().unwrap(), split.hash().unwrap());
        let mut forged = w.clone();
        forged
            .proficiency_v19
            .as_mut()
            .unwrap()
            .profiles
            .get_mut(&1)
            .unwrap()
            .work[0] += 2;
        assert!(WorldV3::from_json(&forged.to_json().unwrap()).is_err());
        let mut forged = w.clone();
        forged
            .proficiency_v19
            .as_mut()
            .unwrap()
            .profiles
            .get_mut(&1)
            .unwrap()
            .last_job = 999999;
        assert!(WorldV3::from_json(&forged.to_json().unwrap()).is_err());
        assert!(w.valid());
    }
    #[test]
    fn work_proficiency_v19_unrelated_domain_does_not_inherit_bonus() {
        let (mut w, site) = trained_worker_v19();
        let job = w
            .processing_jobs_v6()
            .find(|j| j.state == ProcessingStateV6::Open)
            .unwrap()
            .id;
        w.cancel_processing_v6(1, job).unwrap();
        let job = post_worker_recipe_v19(&mut w, site, RecipeV6::SelectSeed)
            .expect("actual farm seed job");
        let mut generic = w.clone();
        generic.set_work_proficiency_v19(false).unwrap();
        assert!(finish_worker_v19(&mut w, site, job, u32::MAX));
        assert!(finish_worker_v19(&mut generic, site, job, u32::MAX));
        assert_eq!(w.day, generic.day);
        let p = w.work_profile_v19(1).unwrap();
        assert_eq!(p.days, [6, 0, 2, 0, 0]);
        assert_eq!(p.work, [6, 0, 2, 0, 0]);
        assert_eq!(w.proficiency_summary_v19().unwrap().bonus, [0; 5]);
        assert_eq!(
            w.processing_totals_v6().unwrap(),
            generic.processing_totals_v6().unwrap()
        );
        assert_eq!(
            w.goods_stock_v6(site).unwrap(),
            generic.goods_stock_v6(site).unwrap()
        );
        assert!(w.valid());
    }
    #[test]
    fn work_proficiency_v19_no_retroactive_training_and_older_hash() {
        let (mut old, site) = camp();
        for r in [Resource::Wood, Resource::Stone, Resource::Fiber] {
            put_raw(&mut old, site, r, 1);
        }
        let job = old
            .offer_processing_v6(actor_at(&old, site), site, RecipeV6::PrimitiveTool, 100)
            .unwrap();
        finish(&mut old, job);
        let (old, _) = migrate_to_v18(&old.to_json().unwrap()).unwrap();
        let raw = old.to_compact_v18().unwrap();
        let hash = old.hash().unwrap();
        let (mut w, r) = migrate_to_v19(&raw).unwrap();
        assert_eq!(r.source_hash, hash);
        assert_eq!(r.source_version, 18);
        assert_eq!(old.to_compact_v18().unwrap(), raw);
        assert_eq!(
            WorldV3::from_compact_v18(&raw).unwrap().hash().unwrap(),
            hash
        );
        assert!(WorldV3::from_compact_v18(&w.to_compact_v19().unwrap()).is_err());
        assert!(!w.proficiency_summary_v19().unwrap().enabled);
        assert_eq!(w.proficiency_summary_v19().unwrap().profiles, 0);
        assert_eq!(w.processing_job_v6(job).unwrap().progress, 2);
        assert!(w.valid());
        w.advance(2, 1).unwrap();
        assert_eq!(w.set_work_proficiency_v19(true), Err(V3Error::Busy));
    }
    fn local_farmer_v20(w: &WorldV3, site: u64) -> Option<u64> {
        let pos = w.settlement(site)?.position();
        w.settlement(site)?.members().find(|&id| {
            w.entity(id)
                .is_some_and(|a| a.life() == Life::Alive && a.position() == pos)
                && !w.minor_v5(id)
        })
    }
    fn soil_job_v20(w: &mut WorldV3, site: u64, recipe: RecipeV6) -> Option<u64> {
        let a = local_farmer_v20(w, site)?;
        let j = w.offer_processing_v6(a, site, recipe, 100).ok()?;
        for _ in 0..60 {
            let job = w.processing_job_v6(j)?;
            if job.state == ProcessingStateV6::Completed {
                return Some(j);
            }
            if job.state != ProcessingStateV6::Open {
                return None;
            }
            w.advance(1, u32::MAX).ok()?;
        }
        None
    }
    fn soil_cycle_v20(w: &mut WorldV3, site: u64) -> Option<(u32, u8, u8, u32)> {
        let a = local_farmer_v20(w, site)?;
        w.gather(a, Resource::Food, 2).ok()?;
        w.deposit(a, site, Resource::Food, 2).ok()?;
        let available = w.settlement(site)?.stock(Resource::Water);
        if available < 40 {
            let amount = 40 - available;
            // Actual free space/owned water. A naturally wetter seed can still
            // succeed if additional water cannot all be gathered.
            if w.gather(a, Resource::Water, amount).is_ok() {
                let _ = w.deposit(a, site, Resource::Water, amount);
            }
        }
        soil_job_v20(w, site, RecipeV6::SelectSeed)?;
        soil_job_v20(w, site, RecipeV6::PlantCrop)?;
        let planted = w.farm_plot_v6(site)?.planted_day;
        let fertility = w.farm_plot_v6(site)?.fertility;
        for _ in 0..85 {
            if w.farm_plot_v6(site)?.ripe() {
                break;
            }
            w.advance(1, u32::MAX).ok()?;
        }
        let p = w.farm_plot_v6(site)?;
        if !p.ripe() {
            return None;
        }
        let health = p.health;
        let j = soil_job_v20(w, site, RecipeV6::HarvestCrop)?;
        Some((
            w.processing_job_v6(j)?.result_units,
            fertility,
            health,
            planted,
        ))
    }
    type SoilFixtureV20 = (
        WorldV3,
        WorldV3,
        u64,
        (u32, u8, u8, u32),
        (u32, u8, u8, u32),
        (u32, u8, u8, u32),
    );
    fn repeated_soil_fixture_v20() -> SoilFixtureV20 {
        for seed in 1..=200 {
            if !matches!(
                terrain_for(seed, Position::ORIGIN.chunk()),
                Terrain::Plains | Terrain::Forest | Terrain::Hills | Terrain::Coast
            ) {
                continue;
            }
            if (1..=130)
                .filter(|day| {
                    (50..=350).contains(
                        &weather_for(seed, Position::ORIGIN.chunk(), *day).temperature_deci_c,
                    )
                })
                .count()
                < 90
            {
                continue;
            }
            let mut old = WorldV3::synthetic_region_v20(seed, 4).unwrap();
            let c = old.establish_settlement(1, "Farm").unwrap();
            for id in 2..=4 {
                let _ = old.invite_member(c, id).unwrap();
            }
            let mut w = old.clone();
            w.set_soil_care_v20(true).unwrap();
            let Some(first) = soil_cycle_v20(&mut w, c) else {
                continue;
            };
            let Some(old_first) = soil_cycle_v20(&mut old, c) else {
                continue;
            };
            if first != old_first || w.day != old.day {
                continue;
            }
            let Some(second) = soil_cycle_v20(&mut w, c) else {
                continue;
            };
            let Some(old_second) = soil_cycle_v20(&mut old, c) else {
                continue;
            };
            if second.0 < old_second.0
                && second.1 < old_second.1
                && second.2 == old_second.2
                && second.3 == old_second.3
                && w.day == old.day
                && local_farmer_v20(&w, c).is_some()
            {
                return (w, old, c, first, second, old_second);
            }
        }
        panic!("no actual paired repeated-harvest fertility difference");
    }
    #[test]
    fn waste_pressure_counts_reservations_until_real_processing() {
        let (mut w, _, site, _, _, _) = repeated_soil_fixture_v20();
        w.set_soil_care_v20(false).unwrap();
        w.set_waste_pressure(true).unwrap();
        let actor = actor_at(&w, site);
        let initial = w.onsite_organic_waste(site);
        assert!(initial >= 2);
        let job = w
            .offer_processing_v6(actor, site, RecipeV6::Compost, 100)
            .unwrap();
        assert_eq!(
            w.goods_stock_v6(site).unwrap()[GoodV6::OrganicWaste.index()],
            initial - 2
        );
        assert_eq!(w.onsite_organic_waste(site), initial);
        w.cancel_processing_v6(actor, job).unwrap();
        assert_eq!(w.onsite_organic_waste(site), initial);
        let before = w.processing_totals_v6().unwrap();
        soil_job_v20(&mut w, site, RecipeV6::Compost).unwrap();
        let after = w.processing_totals_v6().unwrap();
        let k = GoodV6::OrganicWaste.index();
        assert_eq!(after.3[k] - before.3[k], 2);
        assert_eq!(
            u64::from(w.onsite_organic_waste(site)),
            u64::from(initial - 2) + (after.2[k] - before.2[k])
        );
        let actor = actor_at(&w, site);
        let n = w.onsite_organic_waste(site);
        if n > 0 {
            w.withdraw_good_v6(actor, site, GoodV6::OrganicWaste, 1)
                .unwrap();
            assert_eq!(w.onsite_organic_waste(site), n - 1);
        }
        assert!(w.valid());
    }
    #[test]
    fn soil_v20_real_repeated_harvest_depletes_and_changes_actual_yield() {
        let (w, old, c, first, second, old_second) = repeated_soil_fixture_v20();
        assert_eq!(first.1, old_second.1);
        assert!(second.1 < old_second.1 && second.0 < old_second.0);
        assert_eq!(second.2, old_second.2);
        assert_eq!(second.3, old_second.3);
        let s = w.soil_site_v20(c).unwrap();
        assert_eq!(s.harvests, 2);
        assert!(s.depleted > 0 && s.current < s.base);
        assert_eq!(s.last_harvest_day, Some(w.day));
        assert!(s.active_plant.is_none());
        assert_eq!(s.fallow_anchor, Some(w.day));
        assert_eq!(
            u64::from(s.base) + s.natural_recovered + s.compost_recovered,
            u64::from(s.current) + s.depleted
        );
        assert_eq!(
            w.agriculture_totals_v6().unwrap().2,
            u64::from(first.0 + second.0)
        );
        assert_eq!(
            old.agriculture_totals_v6().unwrap().2,
            u64::from(first.0 + old_second.0)
        );
        assert!(old.soil_site_v20(c).is_none());
        assert!(!old.soil_summary_v20().unwrap().enabled);
        assert!(w.valid());
        assert!(old.valid());
        let mut forged = w.clone();
        forged
            .soil_v20
            .as_mut()
            .unwrap()
            .sites
            .get_mut(&c)
            .unwrap()
            .current += 1;
        assert!(WorldV3::from_json(&forged.to_json().unwrap()).is_err());
        let mut forged = w.clone();
        forged
            .soil_v20
            .as_mut()
            .unwrap()
            .sites
            .get_mut(&c)
            .unwrap()
            .amendments += 1;
        assert!(WorldV3::from_json(&forged.to_json().unwrap()).is_err());
    }
    #[test]
    fn soil_v20_real_compost_from_waste_and_actual_owned_free_stock() {
        let (mut w, _, c, _, _, _) = repeated_soil_fixture_v20();
        w.set_soil_care_v20(false).unwrap();
        assert!(w.goods_stock_v6(c).unwrap()[GoodV6::OrganicWaste.index()] >= 2);
        let organics = w.goods_stock_v6(c).unwrap()[GoodV6::OrganicWaste.index()];
        let before = w.processing_totals_v6().unwrap();
        soil_job_v20(&mut w, c, RecipeV6::Compost).expect("actual voluntary waste compost work");
        let after = w.processing_totals_v6().unwrap();
        assert_eq!(
            after.3[GoodV6::OrganicWaste.index()],
            before.3[GoodV6::OrganicWaste.index()] + 2
        );
        assert_eq!(
            after.2[GoodV6::Compost.index()],
            before.2[GoodV6::Compost.index()] + 2
        );
        assert_eq!(w.goods_stock_v6(c).unwrap()[GoodV6::Compost.index()], 2);
        assert!(w.goods_stock_v6(c).unwrap()[GoodV6::OrganicWaste.index()] >= organics - 2);
        // An actual standing crop retains its planted fertility; the available
        // compost is not consumed by the fallow-only amendment policy.
        let mut standing = w.clone();
        let a = local_farmer_v20(&standing, c).unwrap();
        standing.gather(a, Resource::Food, 2).unwrap();
        standing.deposit(a, c, Resource::Food, 2).unwrap();
        soil_job_v20(&mut standing, c, RecipeV6::SelectSeed).unwrap();
        soil_job_v20(&mut standing, c, RecipeV6::PlantCrop).unwrap();
        let planted = standing.farm_plot_v6(c).unwrap().fertility;
        standing.set_soil_care_v20(true).unwrap();
        standing.advance(3, u32::MAX).unwrap();
        assert_eq!(
            standing.goods_stock_v6(c).unwrap()[GoodV6::Compost.index()],
            2
        );
        assert_eq!(standing.farm_plot_v6(c).unwrap().fertility, planted);
        assert_eq!(standing.soil_site_v20(c).unwrap().amendments, 0);
        assert!(standing.valid());
        let owner = local_farmer_v20(&w, c).unwrap();
        w.withdraw_good_v6(owner, c, GoodV6::Compost, 2).unwrap();
        w.set_soil_care_v20(true).unwrap();
        let old = w.soil_site_v20(c).copied().unwrap();
        w.advance(3, u32::MAX).unwrap();
        assert_eq!(w.soil_site_v20(c).unwrap().amendments, old.amendments);
        assert_eq!(
            w.personal_goods_v6(owner).unwrap()[GoodV6::Compost.index()],
            2
        );
        assert_eq!(
            w.processing_totals_v6().unwrap().3[GoodV6::Compost.index()],
            after.3[GoodV6::Compost.index()]
        );
        // Bring the actual owned material back to communal storage through the
        // original authorized deposit. No direct compost or soil injection.
        if w.entity(owner).unwrap().position() != w.settlement(c).unwrap().position() {
            let _ = w.request_destination(owner, w.settlement(c).unwrap().position());
            for _ in 0..8 {
                if w.entity(owner).unwrap().position() == w.settlement(c).unwrap().position() {
                    break;
                }
                w.advance(1, u32::MAX).unwrap();
            }
        }
        w.deposit_good_v6(owner, c, GoodV6::Compost, 1).unwrap();
        let initial = w.clone();
        let start = w.day;
        let before = w.soil_site_v20(c).copied().unwrap();
        struct Temp(std::path::PathBuf);
        impl Drop for Temp {
            fn drop(&mut self) {
                let _ = std::fs::remove_dir_all(&self.0);
            }
        }
        let dir = Temp(
            std::env::temp_dir().join(format!("originai-soil-checkpoint-{}", std::process::id())),
        );
        std::fs::create_dir(&dir.0).unwrap();
        initial.save_checkpoint_v20(&dir.0).unwrap();
        for _ in 0..20 {
            w.advance(1, u32::MAX).unwrap();
            if w.soil_site_v20(c).unwrap().amendments > before.amendments {
                break;
            }
        }
        let s = w.soil_site_v20(c).unwrap();
        assert_eq!(s.amendments, before.amendments + 1);
        assert!((1..=6).contains(&s.last_amend_gain));
        assert!(s.last_amender.is_some());
        assert_eq!(
            s.compost_recovered,
            before.compost_recovered + u64::from(s.last_amend_gain)
        );
        assert_eq!(
            u64::from(s.current),
            u64::from(before.current) + s.compost_recovered - before.compost_recovered
                + s.natural_recovered
                - before.natural_recovered
        );
        assert_eq!(w.goods_stock_v6(c).unwrap()[GoodV6::Compost.index()], 0);
        assert_eq!(
            w.personal_goods_v6(owner).unwrap()[GoodV6::Compost.index()],
            1
        );
        assert_eq!(
            w.processing_totals_v6().unwrap().3[GoodV6::Compost.index()],
            after.3[GoodV6::Compost.index()] + 1
        );
        let save = w.save_checkpoint_v20(&dir.0).unwrap();
        assert_eq!(
            WorldV3::load_checkpoint_v20(&dir.0)
                .unwrap()
                .0
                .hash()
                .unwrap(),
            w.hash().unwrap()
        );
        let slots = ["checkpoint-a.oai21d", "checkpoint-b.oai21d"];
        std::fs::write(dir.0.join(slots[save.slot as usize]), b"damaged").unwrap();
        let (prior, report) = WorldV3::load_checkpoint_v20(&dir.0).unwrap();
        assert!(report.invalid_peer);
        assert_eq!(prior.hash().unwrap(), initial.hash().unwrap());
        assert_eq!(prior.goods_stock_v6(c).unwrap()[GoodV6::Compost.index()], 1);
        assert_eq!(
            prior.soil_site_v20(c).unwrap().amendments,
            before.amendments
        );
        let mut split = WorldV3::from_compact_v20(&initial.to_compact_v20().unwrap()).unwrap();
        let mut p = split.advance(w.day - start, 1).unwrap();
        while p.pending_days > 0 {
            split = WorldV3::from_compact_v20(&split.to_compact_v20().unwrap()).unwrap();
            p = split.advance(0, 7).unwrap();
        }
        assert_eq!(w.hash().unwrap(), split.hash().unwrap());
        let amendments = s.amendments;
        w.advance(3, u32::MAX).unwrap();
        assert_eq!(w.soil_site_v20(c).unwrap().amendments, amendments);
        assert_eq!(
            w.processing_totals_v6().unwrap().3[GoodV6::Compost.index()],
            after.3[GoodV6::Compost.index()] + 1
        );
        assert!(w.valid());
    }
    fn advance_fallow_fixture_v20(w: &mut WorldV3, c: u64, days: u32) {
        for _ in 0..days {
            // Explicit synthetic replenishment only if this long weather
            // fixture is losing its people; actual elapsed days still advance.
            if w.get_living_humans() < 2 {
                let pos = w.settlement(c).unwrap().position();
                for _ in 0..2 {
                    let a = w.spawn_synthetic(SpeciesId::Human, 25, pos).unwrap();
                    let _ = w.invite_member(c, a).unwrap();
                }
            }
            w.advance(1, u32::MAX).unwrap();
        }
    }
    #[test]
    fn soil_v20_actual_fallow_clock_pause_and_older_hash() {
        let (mut w, _, c, _, _, _) = repeated_soil_fixture_v20();
        // Explicit synthetic fixture only; ensure an actual living local adult
        // remains during a genuine 60-day idle period, no material injection.
        let pos = w.settlement(c).unwrap().position();
        for _ in 0..4 {
            let a = w.spawn_synthetic(SpeciesId::Human, 25, pos).unwrap();
            let _ = w.invite_member(c, a).unwrap();
        }
        let s = w.soil_site_v20(c).copied().unwrap();
        w.set_soil_care_v20(false).unwrap();
        let day = w.day;
        advance_fallow_fixture_v20(&mut w, c, 30);
        assert_eq!(w.day, day + 30);
        assert_eq!(w.soil_site_v20(c).unwrap().current, s.current);
        assert_eq!(
            w.soil_site_v20(c).unwrap().natural_recovered,
            s.natural_recovered
        );
        w.set_soil_care_v20(true).unwrap();
        let day = w.day;
        advance_fallow_fixture_v20(&mut w, c, 29);
        assert_eq!(w.day, day + 29);
        assert_eq!(w.soil_site_v20(c).unwrap().current, s.current);
        advance_fallow_fixture_v20(&mut w, c, 1);
        assert_eq!(w.day, day + 30);
        assert_eq!(w.soil_site_v20(c).unwrap().current, s.current + 1);
        assert_eq!(
            w.soil_site_v20(c).unwrap().natural_recovered,
            s.natural_recovered + 1
        );
        assert!(w.valid());
        let mut old = WorldV3::synthetic_region_v19(7, 1).unwrap();
        old.advance(2, u32::MAX).unwrap();
        let raw = old.to_compact_v19().unwrap();
        let hash = old.hash().unwrap();
        let (mut x, r) = migrate_to_v20(&raw).unwrap();
        assert_eq!(r.source_hash, hash);
        assert_eq!(r.source_version, 19);
        assert_eq!(old.to_compact_v19().unwrap(), raw);
        assert_eq!(
            WorldV3::from_compact_v19(&raw).unwrap().hash().unwrap(),
            hash
        );
        assert!(WorldV3::from_compact_v19(&x.to_compact_v20().unwrap()).is_err());
        assert!(!x.soil_summary_v20().unwrap().enabled);
        assert_eq!(x.soil_summary_v20().unwrap().sites, 0);
        x.advance(2, 1).unwrap();
        assert_eq!(x.set_soil_care_v20(true), Err(V3Error::Busy));
    }
}
