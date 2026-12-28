//! Version 3 spatial-foundation candidate. Independent from legacy World/ABI.
//! Rust owns all mutable state; caches are derived, not part of snapshots.
#[cfg(test)]
use crate::environment_v3::weather_for;
use crate::environment_v3::{drought_days_for_terrain, weather_for_terrain, Weather};
mod local_terrain_v1;
mod movement_observe_v1;
pub use local_terrain_v1::{LocalTerrainChunkV1, LocalTerrainContractV1, MAX_LOCAL_TERRAIN_BYTES};
pub(crate) use movement_observe_v1::COMMITTED_MOVEMENT_V1_CELLS;
mod aggregation_v4;
mod cognition_v4;
mod family_v5;
mod genetics_v5;
pub mod landscape;
pub mod living;
pub mod population;
pub use family_v5::CommitmentChoice;
pub use genetics_v5::HumanGenomeV5;
mod cargo_v10;
mod settlement_autonomy_v11;
pub use settlement_autonomy_v11::{
    SettlementAutonomyV11, SettlementLifecycleInfoV11, SettlementLifecycleRecordV11,
    SettlementLifecycleV11,
};
mod economy_v6;
mod governance_v7;
mod resilience_v9;
pub use cargo_v10::{CargoBookV10, CargoContactV10, CargoStatusV10, CargoV10};
mod record_budget_v10;
pub use record_budget_v10::{RecordBudgetV10, RecordCapacityV10, MAX_SYNTHETIC_RECORDS_V10};
pub use resilience_v9::{
    DiseaseCaseV9, DiseaseEventKindV9, DiseaseEventV9, DiseaseStageV9, ExposureV9,
};
pub use resilience_v9::{SanitationJobV9, SanitationStatusV9};
mod science_v8;
pub use resilience_v9::{EcologyCellV9, EcologySnapshotV9, ResilienceV9};
mod transport_v8;
pub use economy_v6::FarmPlotV6;
pub use economy_v6::UtilityV6;
pub use economy_v6::{BarterAssetV6, BarterLegV6, BarterOfferV6, BarterStatusV6};
pub use economy_v6::{BuildingConditionV6, StructureConditionsV6};
pub use governance_v7::{CommunityCultureV7, PersonCultureV7, PracticeRecordV7, PracticeV7};
pub use governance_v7::{
    CouncilEventKindV7, CouncilEventV7, CouncilPolicyV7, CouncilV7, ElectionResultV7, ElectionV7,
    GovernanceV7, PolicyBallotV7, PolicyResultV7,
};
pub use governance_v7::{TreatyStatusV7, TreatyV7};
pub use science_v8::ScienceAgendaV8;
pub use science_v8::{
    ExpeditionStatusV8, ExpeditionV8, ResearchStatusV8, ResearchV8, ScienceV8, SurveyObservationV8,
    SurveyTechnologyV8,
};
pub use transport_v8::{TrailEdgeV8, TrailNetworkV8, TrailSummaryV8};
mod pregnancy_v5;
pub use economy_v6::{
    EconomyV6, GoodV6, GoodsStockV6, ProcessingJobV6, ProcessingStateV6, RecipeV6, GOODS_COUNT,
    GOODS_V6,
};
pub use family_v5::{
    life_stage_v5, FamilyEventKind, FamilyEventV5, GuardianReplyV5, HumanProfileV5, HumanRole,
    HumanWorldV5, LifeStageV5, ParenthoodChoice, ParenthoodGateV5, RomanceChoice, RomanticEdgeV5,
};
pub use pregnancy_v5::{PregnancyStatusV5, PregnancyV5, PregnancyWorldV5, MAX_DAY_V5};
mod checkpoint_v9;
mod footprint_v9;
mod retained_buffers;
pub use footprint_v9::{CompactPreflightV10, CompactPreflightV9, FootprintV10, FootprintV9};
pub use retained_buffers::{BufferUsage, HistoricalBufferUsage, HistoricalReclaimReport};
mod migration_v10;
mod migration_v11;
mod migration_v12;
mod migration_v13;
mod migration_v14;
mod migration_v15;
mod migration_v16;
mod migration_v17;
mod migration_v18;
mod migration_v19;
mod migration_v20;
pub use migration_v11::{migrate_to_v11, MigrationReceiptV11, MigrationV11Error};
pub use migration_v12::{migrate_to_v12, MigrationReceiptV12, MigrationV12Error};
pub use migration_v13::{migrate_to_v13, MigrationReceiptV13, MigrationV13Error};
pub use migration_v14::{migrate_to_v14, MigrationReceiptV14, MigrationV14Error};
pub use migration_v15::{migrate_to_v15, MigrationReceiptV15, MigrationV15Error};
pub use migration_v16::{migrate_to_v16, MigrationReceiptV16, MigrationV16Error};
pub use migration_v17::{migrate_to_v17, MigrationReceiptV17, MigrationV17Error};
pub use migration_v18::{migrate_to_v18, MigrationReceiptV18, MigrationV18Error};
pub use migration_v19::{migrate_to_v19, MigrationReceiptV19, MigrationV19Error};
pub use migration_v20::{migrate_to_v20, MigrationReceiptV20, MigrationV20Error};
mod migration_v5;
mod migration_v6;
mod migration_v7;
mod migration_v8;
mod migration_v9;
pub use checkpoint_v9::{
    CheckpointErrorV9, CheckpointInspectionV9, CheckpointInvalidV9, CheckpointLoadV9,
    CheckpointMetaV9, CheckpointSaveV9, CheckpointSlotV9,
};
pub use migration_v10::{migrate_to_v10, MigrationReceiptV10, MigrationV10Error};
pub use migration_v5::{migrate_to_v5, MigrationReceiptV5, MigrationV5Error};
pub use migration_v6::{migrate_to_v6, MigrationReceiptV6, MigrationV6Error};
pub use migration_v7::{migrate_to_v7, MigrationReceiptV7, MigrationV7Error};
pub use migration_v8::{migrate_to_v8, MigrationReceiptV8, MigrationV8Error};
pub use migration_v9::{migrate_to_v9, MigrationReceiptV9, MigrationV9Error};
mod migration_v4;
pub use migration_v4::{migrate_to_v4, MigrationReceiptV4, MigrationV4Error};
mod compact_v4;
pub use aggregation_v4::{
    AggregationV4, DailyPeopleV4, InterestV4, PlanetDailyV4, RegionDailyV4, RegionEventKind,
    RegionEventV4, SettlementDailyV4, SimulationTier,
};
mod wire_dictionary_v11;
pub use compact_v4::COMPACT_MAGIC_V5;
pub use compact_v4::COMPACT_MAGIC_V6;
pub use compact_v4::COMPACT_MAGIC_V7;
pub use compact_v4::COMPACT_MAGIC_V8;
pub use compact_v4::COMPACT_MAGIC_V9;
pub use compact_v4::{
    CompactMetricsV4, COMPACT_MAGIC_V4, MAX_COMPACT_BYTES_V4, MAX_RAW_COMPACT_BYTES_V4,
};
pub use compact_v4::{
    COMPACT_DICTIONARY_MAGIC_V11, COMPACT_MAGIC_V10, COMPACT_MAGIC_V11, COMPACT_MAGIC_V12,
    COMPACT_MAGIC_V13, COMPACT_MAGIC_V14, COMPACT_MAGIC_V15, COMPACT_MAGIC_V16, COMPACT_MAGIC_V17,
    COMPACT_MAGIC_V18, COMPACT_MAGIC_V19, COMPACT_MAGIC_V20,
};
mod spatial_v4;
pub use spatial_v4::{
    MigrationOffer, MigrationReply, MigrationStatus, MigrationV4, RegionCoord, REGION_CELLS,
};
mod taskboard_v4;
pub use taskboard_v4::{TaskBoardV4, TaskKindV4, TaskStateV4, TaskV4, WorkerLease, WorkerPhase};
mod directives;
pub use cognition_v4::{
    CognitionV4, DecisionCause, LongPurpose, PlanStatus, SocialEdge, SocialEvent, SocialOutcome,
    SpatialGoal, SpatialPlan,
};
mod auto_barter_v14;
mod demand_cargo_v18;
mod proficiency_v19;
mod soil_v20;
mod waste;
pub use proficiency_v19::{
    ProficiencySummaryV19, ProficiencyV19, WorkDomainV19, WorkProfileV19, PRACTICE_THRESHOLD_V19,
    PROFICIENCY_DOMAINS_V19,
};
pub use soil_v20::{SoilPlantV20, SoilSiteV20, SoilSummaryV20, SoilV20};
pub use waste::WasteExposure;
mod diffusion_v17;
pub use demand_cargo_v18::{
    DemandCargoLinkV18, DemandCargoSummaryV18, DemandCargoV18, TaskDemandV18,
};
mod rations_v15;
mod shelter_v16;
pub use diffusion_v17::{
    DiffusionSiteV17, DiffusionSummaryV17, DiffusionV17, SurveyAdoptionV17, SurveyDemonstrationV17,
};
pub use rations_v15::{
    RationEventV15, RationKindV15, RationSettlementV15, RationSummaryV15, RationsV15,
};
pub use shelter_v16::{
    ShelterAvailabilityV16, ShelterClaimV16, ShelterSummaryV16, ShelterUseV16, ShelterV16,
};
mod health;
mod medical_aid_v13;
pub use auto_barter_v14::{AutoBarterSummaryV14, AutoBarterV14, AUTO_BARTER_HISTORY_LIMIT_V14};
pub use medical_aid_v13::{
    MedicalAidEventV13, MedicalAidSummaryV13, MedicalAidV13, MedicalDonorV13,
};
mod inundation_v12;
pub use directives::{TravelDecision, TravelReply};
pub use inundation_v12::{
    inundation_severity_v12, InundationImpactV12, InundationRecordV12, InundationV12,
};
mod migration;
pub use migration::{migrate_pristine_arrival, MigrationError, MigrationReceipt};
mod persistence;
pub use persistence::{load_compatible_file, load_compatible_json, CompatibleWorld};
mod knowledge_lod;
use health::HealthInputs;
pub use health::{HealthEffects, HealthState};
mod settlements;
use knowledge_lod::SpatialIndex;
pub use knowledge_lod::{FactKind, KnowledgeFact, LodConfig, LodTier, SpatialMind};
use serde::{Deserialize, Serialize};
pub use settlements::{Construction, Settlement, StructureKind};
mod snapshot_io;
use std::{
    collections::{BTreeMap, BTreeSet, VecDeque},
    ops::Bound::{Excluded, Unbounded},
};

pub const CELL_METRES: i32 = 100;
pub const CHUNK_SIDE: i32 = 32;
pub const WORLD_LIMIT: i32 = 20_000_000;
pub const MAX_POPULATION: usize = 100_000;
pub const MAX_CACHED_CHUNKS: usize = 128;
pub const MAX_MODIFIED_CHUNKS: usize = 100_000;
pub const MAX_SAVE_BYTES: usize = 96 * 1024 * 1024;
pub(crate) const ROUTE_LIMIT: usize = 96;
const PATH_NODES: usize = 4096;
const INVENTORY_CAPACITY: u32 = 100;
const YEAR32: u32 = crate::ASCENSION_DAY;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum V3Error {
    Invalid,
    Busy,
    Capacity,
    NoRoute,
    Insufficient,
    Overflow,
    UnresolvedCanon,
    BadSave,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}
impl Position {
    pub const ORIGIN: Self = Self { x: 0, y: 0 };
    pub fn valid(self) -> bool {
        (-WORLD_LIMIT..WORLD_LIMIT).contains(&self.x)
            && (-WORLD_LIMIT..WORLD_LIMIT).contains(&self.y)
    }
    pub fn chunk(self) -> ChunkCoord {
        ChunkCoord {
            x: self.x.div_euclid(CHUNK_SIDE),
            y: self.y.div_euclid(CHUNK_SIDE),
        }
    }
    fn distance(self, b: Self) -> u32 {
        self.x.abs_diff(b.x) + self.y.abs_diff(b.y)
    }
    fn neighbors(self) -> [Self; 4] {
        [
            Self {
                x: self.x + 1,
                y: self.y,
            },
            Self {
                x: self.x,
                y: self.y + 1,
            },
            Self {
                x: self.x - 1,
                y: self.y,
            },
            Self {
                x: self.x,
                y: self.y - 1,
            },
        ]
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChunkCoord {
    pub x: i32,
    pub y: i32,
}
impl ChunkCoord {
    pub fn key(self) -> u64 {
        (u64::from(self.x as u32) << 32) | u64::from(self.y as u32)
    }
    fn valid(self) -> bool {
        let bound = WORLD_LIMIT / CHUNK_SIDE;
        (-bound..bound).contains(&self.x) && (-bound..bound).contains(&self.y)
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Terrain {
    Plains,
    Forest,
    Hills,
    Mountains,
    Rivers,
    Lakes,
    Wetlands,
    Desert,
    Coast,
    /// In opt-in local mode only: blocked, no terrain or stock assertion.
    Unmapped,
}
impl Terrain {
    pub fn travel_cost(self) -> Option<u8> {
        match self {
            Self::Lakes | Self::Rivers | Self::Unmapped => None,
            Self::Plains | Self::Coast => Some(1),
            Self::Forest | Self::Hills | Self::Desert => Some(2),
            Self::Mountains | Self::Wetlands => Some(3),
        }
    }
    fn capacities(self) -> [u64; 6] {
        // Tunable game balancing, not empirical geological values.
        match self {
            Self::Plains => [5000, 4000, 250, 1000, 2500, 800],
            Self::Forest => [5000, 3500, 10000, 600, 4000, 2000],
            Self::Hills => [3000, 1800, 1200, 6000, 2000, 800],
            Self::Mountains => [1200, 2500, 300, 10000, 800, 400],
            Self::Rivers => [1000, 10000, 150, 500, 1000, 500],
            Self::Lakes => [2000, 10000, 100, 100, 500, 400],
            Self::Wetlands => [3000, 7000, 2000, 200, 5000, 2500],
            Self::Desert => [200, 500, 80, 2000, 500, 200],
            Self::Coast => [4500, 2000, 500, 1000, 1200, 600],
            Self::Unmapped => [0; 6],
        }
    }
}

fn mix(mut x: u64) -> u64 {
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d049bb133111eb);
    x ^ (x >> 31)
}
pub fn terrain_for(seed: u64, c: ChunkCoord) -> Terrain {
    if c.x == 0 && c.y == 0 {
        return Terrain::Plains; // safe canonical arrival
    }
    // Coarse spatially correlated regions with a per-chunk local perturbation.
    let broad = ChunkCoord {
        x: c.x.div_euclid(5),
        y: c.y.div_euclid(5),
    };
    let regional = mix(seed ^ broad.key() ^ 0x892b_2593_43d2_fa30) % 100;
    let local = mix(seed ^ c.key() ^ 0x13ed_a831_4f2d_1a8b) % 17;
    match (regional + local).min(99) {
        0..=18 => Terrain::Plains,
        19..=38 => Terrain::Forest,
        39..=49 => Terrain::Hills,
        50..=57 => Terrain::Mountains,
        58..=62 => Terrain::Rivers,
        63..=67 => Terrain::Lakes,
        68..=76 => Terrain::Wetlands,
        77..=89 => Terrain::Desert,
        _ => Terrain::Coast,
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
pub enum Resource {
    Food,
    Water,
    Wood,
    Stone,
    Fiber,
    Medicine,
}
impl Resource {
    fn index(self) -> usize {
        self as usize
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ChunkState {
    coord: ChunkCoord,
    original: [u64; 6],
    available: [u64; 6],
    gathered: [u64; 6],
    regenerated: [u64; 6],
    last_regen_day: u32,
}
impl ChunkState {
    fn new(terrain: Terrain, c: ChunkCoord) -> Self {
        let original = terrain.capacities();
        Self {
            coord: c,
            original,
            available: original,
            gathered: [0; 6],
            regenerated: [0; 6],
            last_regen_day: 0,
        }
    }
    // Explicit renewable rates per completed day; stone never regenerates.
    fn refresh(
        &mut self,
        seed: u64,
        terrain: Terrain,
        day: u32,
        renewal: bool,
    ) -> Result<(), V3Error> {
        let days = day
            .checked_sub(self.last_regen_day)
            .ok_or(V3Error::BadSave)?;
        let pre_days = if renewal {
            day.min(YEAR32 - 1)
                .saturating_sub(self.last_regen_day.min(YEAR32 - 1))
        } else {
            days
        };
        let post_days = days - pre_days;
        let pre_dry = drought_days_for_terrain(
            seed,
            self.coord,
            terrain,
            self.last_regen_day + 1,
            self.last_regen_day + 1 + pre_days,
        );
        let post_dry = drought_days_for_terrain(
            seed,
            self.coord,
            terrain,
            self.last_regen_day + 1 + pre_days,
            day + 1,
        );
        for (i, rate) in [2u64, 4, 1, 0, 2, 1].into_iter().enumerate() {
            let before = self.original[i];
            let drought_sensitive = matches!(i, 0 | 1 | 4 | 5);
            let effective_pre = u64::from(pre_days) - if drought_sensitive { pre_dry } else { 0 };
            let effective_post =
                u64::from(post_days) - if drought_sensitive { post_dry } else { 0 };
            let pre_gain = (effective_pre * rate).min(before.saturating_sub(self.available[i]));
            let cap = before * if renewal { 2 } else { 1 };
            let post_gain =
                (effective_post * rate).min(cap.saturating_sub(self.available[i] + pre_gain));
            let gain = pre_gain + post_gain;
            self.available[i] = self.available[i]
                .checked_add(gain)
                .ok_or(V3Error::Overflow)?;
            self.regenerated[i] = self.regenerated[i]
                .checked_add(gain)
                .ok_or(V3Error::Overflow)?;
        }
        self.last_regen_day = day;
        Ok(())
    }
    fn valid(&self, seed: u64, terrain: Terrain, day: u32, renewal: bool) -> bool {
        if self.last_regen_day > day {
            return false;
        }
        let dry = drought_days_for_terrain(seed, self.coord, terrain, 1, self.last_regen_day + 1);
        let wet = u64::from(self.last_regen_day) - dry;
        if (0..6).any(|i| {
            self.regenerated[i]
                > [2, 4, 1, 0, 2, 1][i]
                    * if matches!(i, 0 | 1 | 4 | 5) {
                        wet
                    } else {
                        u64::from(self.last_regen_day)
                    }
        }) {
            return false;
        }
        self.coord.valid()
            && terrain != Terrain::Unmapped
            && self.original == terrain.capacities()
            && self.last_regen_day <= day
            && (0..6).all(|i| {
                self.available[i] <= self.original[i] * if renewal { 2 } else { 1 }
                    && self.available[i].checked_add(self.gathered[i])
                        == self.original[i].checked_add(self.regenerated[i])
                    && self.original[i].checked_add(self.regenerated[i]).is_some()
                    && self.regenerated[i] <= u64::from(self.last_regen_day) * [2, 4, 1, 0, 2, 1][i]
            })
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChunkInfo {
    pub coord: ChunkCoord,
    pub terrain: Terrain,
    pub original: [u64; 6],
    pub capacity: [u64; 6],
    pub available: [u64; 6],
}
#[derive(Default, Clone, Debug)]
struct Cache {
    terrain: BTreeMap<u64, Terrain>,
    fifo: VecDeque<u64>,
}
impl Cache {
    fn query(&mut self, c: ChunkCoord, v: Terrain) -> Terrain {
        let key = c.key();
        if let Some(v) = self.terrain.get(&key) {
            return *v;
        }
        if self.terrain.len() == MAX_CACHED_CHUNKS {
            if let Some(old) = self.fifo.pop_front() {
                self.terrain.remove(&old);
            }
        }
        self.terrain.insert(key, v);
        self.fifo.push_back(key);
        v
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SpeciesId {
    Human,
    SyntheticOther(u32),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Life {
    Alive,
    Dead,
    Guardian,
    RetiredSynthetic,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ScenarioV3 {
    Canonical,
    Synthetic,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Entity {
    id: u64,
    name: String,
    species: SpeciesId,
    age_years: u32,
    life: Life,
    position: Position,
    destination: Option<Position>,
    route: VecDeque<Position>,
    inventory: [u32; 6],
    fatigue: u8,
    health: u8,
    hunger: u8,
    thirst: u8,
    last_update: u32,
    mind: SpatialMind,
    medical: HealthState,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    last_travel_offer: Option<TravelDecision>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    cognition_v4: Option<CognitionV4>,
}
impl Entity {
    pub fn id(&self) -> u64 {
        self.id
    }
    pub fn name(&self) -> &str {
        &self.name
    }
    pub fn species(&self) -> SpeciesId {
        self.species
    }
    pub fn age_years(&self) -> u32 {
        self.age_years
    }
    pub fn life(&self) -> Life {
        self.life
    }
    pub fn position(&self) -> Position {
        self.position
    }
    pub fn destination(&self) -> Option<Position> {
        self.destination
    }
    /// Existing authoritative queued cells, excluding the current position.
    /// A local planned leg is not an occupied travel history.
    pub(crate) fn planned_route_cells(&self) -> impl ExactSizeIterator<Item = Position> + '_ {
        self.route.iter().copied()
    }
    pub fn inventory(&self, r: Resource) -> u32 {
        self.inventory[r.index()]
    }
    pub fn health(&self) -> u8 {
        self.health
    }
    pub fn fatigue(&self) -> u8 {
        self.fatigue
    }
    pub fn mind(&self) -> &SpatialMind {
        &self.mind
    }
    pub fn health_state(&self) -> &HealthState {
        &self.medical
    }
    fn total(&self) -> u32 {
        self.inventory.iter().sum()
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Cursor {
    day: u32,
    after: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProgressV3 {
    pub completed_day: u32,
    pub actor_steps: u32,
    pub work_used: u32,
    pub pending_days: u32,
    pub in_progress_day: Option<u32>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorldV3 {
    seed: u64,
    scenario: ScenarioV3,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    local_terrain_v1: Option<LocalTerrainContractV1>,
    day: u32,
    next_id: u64,
    entities: BTreeMap<u64, Entity>,
    living: BTreeSet<u64>,
    living_humans: u32,
    chunks: BTreeMap<u64, ChunkState>,
    consumed: [u64; 6],
    gathered: [u64; 6],
    pending_days: u32,
    cursor: Option<Cursor>,
    renewal: bool,
    next_settlement_id: u64,
    settlements: BTreeMap<u64, Settlement>,
    memberships: BTreeMap<u64, u64>,
    lod_config: LodConfig,
    #[serde(default, skip_serializing_if = "cognition_v4::is_false")]
    cognition_v4: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    tasks_v4: Option<TaskBoardV4>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    aggregation_v4: Option<AggregationV4>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    humans_v5: Option<HumanWorldV5>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pregnancy_v5: Option<PregnancyWorldV5>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    economy_v6: Option<EconomyV6>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    governance_v7: Option<GovernanceV7>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    science_v8: Option<ScienceV8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    resilience_v9: Option<ResilienceV9>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    cargo_v10: Option<CargoBookV10>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    record_budget_v10: Option<RecordBudgetV10>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    settlement_autonomy_v11: Option<SettlementAutonomyV11>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    inundation_v12: Option<InundationV12>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    medical_aid_v13: Option<MedicalAidV13>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    auto_barter_v14: Option<AutoBarterV14>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    rations_v15: Option<RationsV15>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    shelter_v16: Option<ShelterV16>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    diffusion_v17: Option<DiffusionV17>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    demand_cargo_v18: Option<DemandCargoV18>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    proficiency_v19: Option<ProficiencyV19>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    soil_v20: Option<SoilV20>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    waste_v1: Option<waste::WastePolicy>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    plots: Vec<landscape::Plot>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    transport_v8: Option<TrailNetworkV8>,
    #[serde(skip, default)]
    spatial_index: SpatialIndex,
    #[serde(skip, default)]
    cache: Cache,
    #[serde(skip, default)]
    route_cache: std::cell::RefCell<spatial_v4::RouteCache>,
    #[serde(skip, default)]
    movement_observer_v1: Option<movement_observe_v1::MovementObserverV1>,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct SnapshotV3 {
    version: u32,
    state: WorldV3,
    hash: String,
}
#[derive(Serialize)]
struct SnapshotV3Ref<'a> {
    version: u32,
    state: &'a WorldV3,
    hash: String,
}
impl WorldV3 {
    /// Explicit connected-region benchmark fixture. Every actor is part of one
    /// WorldV3, with bounded shared chunk densities and co-located neighbors.
    /// Uses only procedurally passable chunks reachable from the origin; no
    /// population, resource or terrain mutation in canonical play.
    pub fn synthetic_region(seed: u64, count: usize) -> Result<Self, V3Error> {
        if count == 0 || count > MAX_POPULATION {
            return Err(V3Error::Invalid);
        }
        let mut world = Self::empty(seed, ScenarioV3::Synthetic);
        let root = Position::ORIGIN.chunk();
        let mut queued = VecDeque::from([root]);
        let mut seen = BTreeSet::from([root]);
        const PER_CHUNK: usize = 32;
        let required = count.div_ceil(PER_CHUNK);
        let visit_limit = required
            .checked_mul(32)
            .and_then(|v| v.checked_add(256))
            .ok_or(V3Error::Overflow)?;
        let mut used_chunks = 0;
        while let Some(c) = queued.pop_front() {
            if terrain_for(seed, c).travel_cost().is_none() {
                continue;
            }
            for k in 0..PER_CHUNK {
                if world.entities.len() == count {
                    return Ok(world);
                }
                let cluster = k / 4; // Four actors share a cell; real local teaching and competition.
                let p = Position {
                    x: c.x * CHUNK_SIDE + (cluster % 4) as i32,
                    y: c.y * CHUNK_SIDE + (cluster / 4) as i32,
                };
                let serial = world.next_id;
                let age = 18 + (mix(seed ^ serial) % 50) as u32;
                world.insert(format!("Synthetic-{serial}"), SpeciesId::Human, age, p)?;
            }
            used_chunks += 1;
            if world.entities.len() == count {
                return Ok(world);
            }
            if used_chunks > required || seen.len() > visit_limit {
                return Err(V3Error::Capacity);
            }
            for n in [
                ChunkCoord { x: c.x + 1, y: c.y },
                ChunkCoord { x: c.x, y: c.y + 1 },
                ChunkCoord { x: c.x - 1, y: c.y },
                ChunkCoord { x: c.x, y: c.y - 1 },
            ] {
                if n.valid() && seen.insert(n) && terrain_for(seed, n).travel_cost().is_some() {
                    queued.push_back(n);
                }
            }
        }
        Err(V3Error::NoRoute)
    }

    pub fn canonical(seed: u64) -> Self {
        let mut w = Self::empty(seed, ScenarioV3::Canonical);
        for (name, age) in [
            ("Om", 18),
            ("Mira", 28),
            ("Ananya", 23),
            ("Kavya", 25),
            ("Ishita", 30),
        ] {
            w.insert(name.to_owned(), SpeciesId::Human, age, Position::ORIGIN)
                .expect("fixed founders");
        }
        w
    }
    pub fn synthetic(seed: u64, count: usize) -> Result<Self, V3Error> {
        if count == 0 || count > MAX_POPULATION {
            return Err(V3Error::Invalid);
        }
        let mut w = Self::empty(seed, ScenarioV3::Synthetic);
        for i in 0..count {
            // Every actor is in one shared origin chunk, never isolated worlds.
            let p = Position {
                x: (i % CHUNK_SIDE as usize) as i32,
                y: ((i / CHUNK_SIDE as usize) % CHUNK_SIDE as usize) as i32,
            };
            let age = 18 + (mix(seed ^ i as u64) % 50) as u32;
            w.insert(format!("Synthetic-{}", i + 1), SpeciesId::Human, age, p)?;
        }
        Ok(w)
    }
    fn empty(seed: u64, scenario: ScenarioV3) -> Self {
        Self {
            seed,
            scenario,
            local_terrain_v1: None,
            day: 0,
            next_id: 1,
            entities: BTreeMap::new(),
            living: BTreeSet::new(),
            living_humans: 0,
            chunks: BTreeMap::new(),
            consumed: [0; 6],
            gathered: [0; 6],
            pending_days: 0,
            cursor: None,
            renewal: false,
            next_settlement_id: 1,
            settlements: BTreeMap::new(),
            memberships: BTreeMap::new(),
            lod_config: LodConfig::default(),
            cognition_v4: false,
            tasks_v4: None,
            aggregation_v4: None,
            humans_v5: None,
            pregnancy_v5: None,
            economy_v6: None,
            governance_v7: None,
            science_v8: None,
            resilience_v9: None,
            cargo_v10: None,
            record_budget_v10: None,
            settlement_autonomy_v11: None,
            inundation_v12: None,
            medical_aid_v13: None,
            auto_barter_v14: None,
            rations_v15: None,
            shelter_v16: None,
            diffusion_v17: None,
            demand_cargo_v18: None,
            proficiency_v19: None,
            soil_v20: None,
            waste_v1: None,
            plots: Vec::new(),
            transport_v8: None,
            spatial_index: SpatialIndex::default(),
            cache: Cache::default(),
            route_cache: Default::default(),
            movement_observer_v1: None,
        }
    }
    fn ensure_boundary(&self) -> Result<(), V3Error> {
        if self.cursor.is_some() {
            Err(V3Error::Busy)
        } else {
            Ok(())
        }
    }
    fn insert(
        &mut self,
        name: String,
        species: SpeciesId,
        age: u32,
        p: Position,
    ) -> Result<u64, V3Error> {
        if self.entities.len() >= self.lifetime_record_limit_v10()
            || self.living.len() >= MAX_POPULATION
        {
            return Err(V3Error::Capacity);
        }
        if name.is_empty()
            || name.len() > 80
            || age > 150
            || !p.valid()
            || matches!(species, SpeciesId::SyntheticOther(0))
            || self.terrain_at(p.chunk()).travel_cost().is_none()
        {
            return Err(V3Error::Invalid);
        }
        let id = self.next_id;
        let next = id.checked_add(1).ok_or(V3Error::Overflow)?;
        let e = Entity {
            id,
            name,
            species,
            age_years: age,
            life: Life::Alive,
            position: p,
            destination: None,
            route: VecDeque::new(),
            inventory: [0; 6],
            fatigue: 0,
            health: 100,
            hunger: 0,
            thirst: 0,
            last_update: self.day,
            mind: SpatialMind::new(
                self.seed,
                id,
                self.scenario == ScenarioV3::Canonical && id <= 5,
            ),
            medical: HealthState::new(self.day),
            last_travel_offer: None,
            cognition_v4: self.cognition_v4.then(CognitionV4::default),
        };
        if self.entities.contains_key(&id) {
            return Err(V3Error::BadSave);
        }
        self.entities.insert(id, e);
        self.register_human_v5(id);
        self.living.insert(id);
        self.spatial_index.add(id, p);
        if species == SpeciesId::Human {
            self.living_humans += 1;
        }
        self.next_id = next;
        Ok(id)
    }
    /// Explicit test scenario population generation. Never creates canonical births.
    pub fn spawn_synthetic(
        &mut self,
        species: SpeciesId,
        age: u32,
        p: Position,
    ) -> Result<u64, V3Error> {
        self.ensure_boundary()?;
        if self.scenario != ScenarioV3::Synthetic {
            return Err(V3Error::Invalid);
        }
        self.insert(format!("Synthetic-{}", self.next_id), species, age, p)
    }
    /// Retain identity/inventory in a tombstone while removing synthetic actors.
    pub fn retire_synthetic(&mut self, id: u64) -> Result<(), V3Error> {
        self.ensure_boundary()?;
        if self.scenario != ScenarioV3::Synthetic {
            return Err(V3Error::Invalid);
        }
        self.finish_life(id, Life::RetiredSynthetic)?;
        if self.game_over() {
            self.pending_days = 0;
        }
        Ok(())
    }
    fn finish_life(&mut self, id: u64, life: Life) -> Result<(), V3Error> {
        let e = self.entities.get_mut(&id).ok_or(V3Error::Invalid)?;
        if e.life != Life::Alive || !self.living.contains(&id) {
            return Err(V3Error::Invalid);
        }
        if e.species == SpeciesId::Human {
            self.living_humans -= 1;
        }
        e.life = life;
        e.destination = None;
        e.route.clear();
        let position = e.position;
        self.living.remove(&id);
        self.spatial_index.remove(id, position);
        self.remove_membership(id);
        let event_day = if life == Life::Guardian {
            self.day + 1
        } else {
            self.entities[&id].last_update
        };
        self.end_migration_v4(id, event_day);
        self.end_barter_v6(id, event_day);
        self.disease_end_life_v9(id, event_day);
        self.pregnancy_lifecycle_v5(id, life, event_day);
        self.shrink_one_historical_record(id);
        self.discard_movement_observation_v1(id);
        Ok(())
    }
    pub fn entity(&self, id: u64) -> Option<&Entity> {
        self.entities.get(&id)
    }
    pub fn entities(&self) -> impl Iterator<Item = &Entity> {
        self.entities.values()
    }
    pub fn next_entity_id(&self) -> u64 {
        self.next_id
    }
    pub fn population_size(&self) -> usize {
        self.entities.len()
    }
    pub fn get_living_humans(&self) -> u32 {
        self.living_humans
    }
    pub fn get_living_entities(&self) -> usize {
        self.living.len()
    }
    pub fn game_over(&self) -> bool {
        self.living_humans == 0
    }
    pub fn completed_day(&self) -> u32 {
        self.day
    }
    pub fn loaded_chunks(&self) -> usize {
        self.cache.terrain.len()
    }
    pub fn modified_chunks(&self) -> usize {
        self.chunks.len()
    }
    pub fn pending_days(&self) -> u32 {
        self.pending_days
    }
    pub fn query_chunk(&mut self, c: ChunkCoord) -> Result<ChunkInfo, V3Error> {
        if !c.valid() {
            return Err(V3Error::Invalid);
        }
        let terrain = self.terrain_at(c);
        if terrain == Terrain::Unmapped {
            return Err(V3Error::Invalid);
        }
        self.cache.query(c, terrain);
        let mut state = self
            .chunks
            .get(&c.key())
            .cloned()
            .unwrap_or_else(|| ChunkState::new(terrain, c));
        let effective_day = self.cursor.as_ref().map_or(self.day, |c| c.day);
        self.refresh_chunk_ecology_v9(&mut state, effective_day)?;
        Ok(ChunkInfo {
            coord: c,
            terrain,
            original: state.original,
            capacity: state.original.map(|v| v * if self.renewal { 2 } else { 1 }),
            available: state.available,
        })
    }
    pub fn weather_at(&self, position: Position, day: u32) -> Result<Weather, V3Error> {
        if !position.valid()
            || day > self.max_day()
            || self.terrain_at(position.chunk()) == Terrain::Unmapped
        {
            return Err(V3Error::Invalid);
        }
        Ok(self.weather_chunk(position.chunk(), day))
    }
    pub fn unload_cached_chunks(&mut self) {
        self.cache = Cache::default();
    }
    fn route(&self, start: Position, end: Position) -> Result<VecDeque<Position>, V3Error> {
        if !self.cognition_v4 {
            return self.compute_route(start, end);
        }
        if let Some(r) = self.route_cache.borrow().get(start, end) {
            return r;
        }
        let r = self.compute_route(start, end);
        self.route_cache.borrow_mut().insert(start, end, r.clone());
        r
    }
    fn compute_route(&self, start: Position, end: Position) -> Result<VecDeque<Position>, V3Error> {
        if !end.valid()
            || start.distance(end) as usize > ROUTE_LIMIT
            || self.terrain_at(end.chunk()).travel_cost().is_none()
        {
            return Err(V3Error::NoRoute);
        }
        if start == end {
            return Ok(VecDeque::new());
        }
        // Bounded deterministic weighted A*, no recursion/global map.
        let mut queue = BTreeSet::new();
        let mut costs = BTreeMap::new();
        let mut prev = BTreeMap::new();
        queue.insert((start.distance(end), 0u32, start));
        costs.insert(start, 0u32);
        let mut visited = 0;
        while let Some(&(f, cost, p)) = queue.iter().next() {
            queue.remove(&(f, cost, p));
            if costs.get(&p).copied() != Some(cost) {
                continue;
            }
            if p == end {
                let mut path = VecDeque::new();
                let mut cur = end;
                while cur != start {
                    if path.len() >= ROUTE_LIMIT {
                        return Err(V3Error::NoRoute);
                    }
                    path.push_front(cur);
                    cur = *prev.get(&cur).ok_or(V3Error::NoRoute)?;
                }
                return Ok(path);
            }
            visited += 1;
            if visited >= PATH_NODES {
                return Err(V3Error::NoRoute);
            }
            for q in p.neighbors() {
                if !q.valid() || start.distance(q) as usize > ROUTE_LIMIT {
                    continue;
                }
                let Some(c) =
                    self.movement_edge_cost_v8(p, q, self.day + u32::from(self.cursor.is_some()))
                else {
                    continue;
                };
                let nc = cost + u32::from(c);
                if costs.get(&q).is_none_or(|&old| nc < old) {
                    costs.insert(q, nc);
                    prev.insert(q, p);
                    queue.insert((nc + q.distance(end), nc, q));
                }
            }
        }
        Err(V3Error::NoRoute)
    }
    /// Plan destination without moving immediately. A failed plan changes nothing.
    pub fn request_destination(&mut self, id: u64, end: Position) -> Result<(), V3Error> {
        self.ensure_boundary()?;
        if self.minor_v5(id) {
            return Err(V3Error::Invalid);
        }
        if self.migrating_v4(id) || self.expedition_active_v8(id) || self.cargo_active_v10(id) {
            return Err(V3Error::Busy);
        }
        let e = self.entities.get(&id).ok_or(V3Error::Invalid)?;
        if e.life != Life::Alive {
            return Err(V3Error::Invalid);
        }
        let route = self.route(e.position, end)?;
        let e = self.entities.get_mut(&id).ok_or(V3Error::Invalid)?;
        e.destination = if route.is_empty() { None } else { Some(end) };
        e.route = route;
        Ok(())
    }
    /// Gather accessible material transactionally into the actor's own inventory.
    pub fn gather(&mut self, id: u64, r: Resource, amount: u32) -> Result<(), V3Error> {
        self.ensure_boundary()?;
        if self.minor_v5(id)
            && (self.entities[&id].age_years < 6 || !matches!(r, Resource::Food | Resource::Water))
        {
            return Err(V3Error::Invalid);
        }
        self.gather_at_day(id, r, amount, self.day)
    }
    fn gather_at_day(
        &mut self,
        id: u64,
        r: Resource,
        amount: u32,
        day: u32,
    ) -> Result<(), V3Error> {
        let e = self.entities.get(&id).ok_or(V3Error::Invalid)?;
        if e.life != Life::Alive || amount == 0 {
            return Err(V3Error::Invalid);
        }
        if amount > self.inventory_space_v6(id) {
            return Err(V3Error::Capacity);
        }
        let c = e.position.chunk();
        let terrain = self.terrain_at(c);
        if terrain.travel_cost().is_none() {
            return Err(V3Error::Invalid);
        }
        self.cache.query(c, terrain);
        let key = c.key();
        if !self.chunks.contains_key(&key) && self.chunks.len() >= MAX_MODIFIED_CHUNKS {
            return Err(V3Error::Capacity);
        }
        let mut chunk = self
            .chunks
            .get(&key)
            .cloned()
            .unwrap_or_else(|| ChunkState::new(terrain, c));
        let mut ecology = self.refresh_chunk_ecology_v9(&mut chunk, day)?;
        let i = r.index();
        if chunk.available[i] < u64::from(amount) {
            return Err(V3Error::Insufficient);
        }
        let actor_amount = e.inventory[i]
            .checked_add(amount)
            .ok_or(V3Error::Overflow)?;
        let global_amount = self.gathered[i]
            .checked_add(u64::from(amount))
            .ok_or(V3Error::Overflow)?;
        chunk.available[i] -= u64::from(amount);
        chunk.gathered[i] = chunk.gathered[i]
            .checked_add(u64::from(amount))
            .ok_or(V3Error::Overflow)?;
        if let Some(e) = &mut ecology {
            e.harvest(chunk.original, r, amount)?;
        }
        self.commit_ecology_v9(key, ecology);
        self.chunks.insert(key, chunk);
        let e = self.entities.get_mut(&id).expect("validated actor");
        e.inventory[i] = actor_amount;
        e.mind.observe_harvest(id, e.position, r, day);
        self.gathered[i] = global_amount;
        Ok(())
    }
    /// Direct owner-authorized transfer, restricted to co-located live actors.
    pub fn transfer(
        &mut self,
        from: u64,
        to: u64,
        r: Resource,
        amount: u32,
    ) -> Result<(), V3Error> {
        self.ensure_boundary()?;
        if from == to || amount == 0 {
            return Err(V3Error::Invalid);
        }
        let a = self.entities.get(&from).ok_or(V3Error::Invalid)?;
        let b = self.entities.get(&to).ok_or(V3Error::Invalid)?;
        if a.life != Life::Alive || b.life != Life::Alive || a.position != b.position {
            return Err(V3Error::Invalid);
        }
        let i = r.index();
        if a.inventory[i] < amount {
            return Err(V3Error::Insufficient);
        }
        if amount > self.inventory_space_v6(to) {
            return Err(V3Error::Capacity);
        }
        self.entities
            .get_mut(&from)
            .expect("validated owner")
            .inventory[i] -= amount;
        self.entities
            .get_mut(&to)
            .expect("validated receiver")
            .inventory[i] += amount;
        Ok(())
    }
    fn actor_step(&mut self, id: u64, day: u32) -> Result<(), V3Error> {
        let before_gathered = self.gathered;
        let before_consumed = self.consumed;
        let initial = self.entities.get(&id).ok_or(V3Error::BadSave)?;
        if initial.last_update >= day || initial.life != Life::Alive {
            return Err(V3Error::BadSave);
        }
        // Every fallible global ledger change is checked before committing its own transfer.
        // Autonomous basic survival: own supplies first, local gathering otherwise.
        let mut missing = None;
        let dependent = self.minor_v5(id) && self.entities[&id].age_years < 6;
        self.barter_tick_v6(id, day);
        self.decay_culture_v7(id, day);
        self.council_actor_tick_v7(id, day);
        self.child_supply_v5(id, day);
        let potable = self.drink_potable_v6(id)? || self.drink_communal_potable_v15(id, day)?;
        let mut expedition_food = false;
        let mut expedition_water = potable;
        let mut fresh_raw_water = false;
        let mut raw_ration_events = [None; 2];
        for r in [Resource::Food, Resource::Water] {
            if r == Resource::Water && potable {
                continue;
            }
            if self.entities[&id].inventory(r) == 0 {
                if dependent {
                    missing.get_or_insert(r);
                    continue;
                }
                let ration_kind = if r == Resource::Food {
                    RationKindV15::Food
                } else {
                    RationKindV15::RawWater
                };
                if let Some(event) = self.issue_raw_ration_v15(id, day, ration_kind)? {
                    raw_ration_events[r.index()] = Some(event);
                    // A communal raw draw is untreated in this fictional
                    // local exposure abstraction, not a real safety claim.
                    if r == Resource::Water {
                        fresh_raw_water = true;
                    }
                    continue;
                }
                match self.gather_at_day(id, r, 1, day) {
                    Ok(()) => {
                        if r == Resource::Water {
                            fresh_raw_water = true;
                        }
                    }
                    Err(V3Error::Capacity | V3Error::Insufficient) => {
                        missing.get_or_insert(r);
                    }
                    Err(e) => return Err(e),
                }
            }
        }
        let mut aid_candidate = None;
        if !dependent
            && self.entities[&id].medical.needs_treatment()
            && self.entities[&id].inventory(Resource::Medicine) == 0
        {
            aid_candidate = self.choose_medical_aid_v13(id, day);
            if aid_candidate.is_none() {
                match self.gather_at_day(id, Resource::Medicine, 1, day) {
                    Ok(()) => (),
                    Err(V3Error::Capacity | V3Error::Insufficient) => {
                        missing.get_or_insert(Resource::Medicine);
                    }
                    Err(e) => return Err(e),
                }
            }
        }
        self.prepare_expedition_v8(id, day, missing)?;
        self.prepare_cargo_v10(id, day, missing)?;
        if self.minor_v5(id) {
            self.discover_settlement_v4(id);
            self.child_cognition_v5(id, day, missing);
        } else {
            self.v4_resource_recovered(id, day);
            self.discover_settlement_v4(id);
            self.consider_settlement_autonomy_v11(id, day);
            self.consider_demand_cargo_v18(id, day)?;
            self.consider_cargo_v10(id, day);
            if !self.cargo_active_v10(id) {
                self.consider_autonomous_migration_v4(id, day);
                self.prepare_migration_v4(id, day);
            }
            self.cognition_step(id, day, missing);
        }
        let old_position = self.entities[&id].position;
        let mut local_weather = self.weather_chunk(old_position.chunk(), day);
        if self.heated_member_v6(id, day) {
            local_weather.cold_exposure = local_weather.cold_exposure.saturating_sub(8);
        }
        let water_risk = self.water_risk_v6(id, day, fresh_raw_water);
        let (sheltered, prepared_shelter) =
            self.prepare_health_shelter_v16(id, day, local_weather)?;
        let birthday = self.birthday_v5(id, day);
        let inundation = self.inundation_level_v12(old_position, day);
        let inundation_active = self.inundation_v12.is_some();
        let e = self.entities.get_mut(&id).ok_or(V3Error::BadSave)?;
        if e.last_update >= day || e.life != Life::Alive {
            return Err(V3Error::BadSave);
        }
        if birthday {
            e.age_years = e.age_years.checked_add(1).ok_or(V3Error::Overflow)?;
        }
        for r in [Resource::Food, Resource::Water] {
            let i = r.index();
            let need = if r == Resource::Food {
                &mut e.hunger
            } else {
                &mut e.thirst
            };
            if r == Resource::Water && potable {
                *need = 0;
                continue;
            }
            if e.inventory[i] > 0 {
                self.consumed[i] = self.consumed[i].checked_add(1).ok_or(V3Error::Overflow)?;
                e.inventory[i] -= 1;
                if r == Resource::Food {
                    expedition_food = true;
                } else {
                    expedition_water = true;
                }
                *need = 0;
            } else {
                *need = need.saturating_add(1);
            }
        }
        if expedition_food {
            if let Some(event) = raw_ration_events[0] {
                self.confirm_raw_ration_v15(event);
            }
        }
        if expedition_water {
            if let Some(event) = raw_ration_events[1] {
                self.confirm_raw_ration_v15(event);
            }
        }
        let disease_illness = self.disease_step_v9(
            id,
            day,
            fresh_raw_water && expedition_water,
            water_risk,
            potable,
        );
        // A candidate is only a prospect, not a persistent reservation.
        // Recheck after other decisions, then commit only if existing treatment
        // really consumes the unit. No donor resource was moved before here.
        let prepared_aid = if let Some(donor) = aid_candidate {
            let p = self.prepare_medical_aid_v13(id, donor, day)?;
            if p.is_none()
                && self.entities[&id].medical.needs_treatment()
                && self.entities[&id].inventory(Resource::Medicine) == 0
            {
                match self.gather_at_day(id, Resource::Medicine, 1, day) {
                    Ok(()) | Err(V3Error::Capacity | V3Error::Insufficient) => (),
                    Err(e) => return Err(e),
                }
            }
            p
        } else {
            None
        };
        let e = self.entities.get(&id).ok_or(V3Error::BadSave)?;
        let mut medical = e.medical.clone();
        let (hp, treated) = medical.update(HealthInputs {
            seed: self.seed,
            actor: id,
            day,
            health: e.health,
            hunger: e.hunger,
            thirst: e.thirst,
            fatigue: e.fatigue,
            skill: e.mind.skill(),
            terrain: self.terrain_at(old_position.chunk()),
            weather: local_weather,
            sheltered,
            has_medicine: e.inventory[Resource::Medicine.index()] > 0 || prepared_aid.is_some(),
            water_risk,
            disease_illness,
            inundation,
        });
        let aid_event = if treated {
            let i = Resource::Medicine.index();
            let total = self.consumed[i].checked_add(1).ok_or(V3Error::Overflow)?;
            if let Some(p) = prepared_aid {
                Some(self.commit_medical_aid_v13(p, total))
            } else {
                self.entities
                    .get_mut(&id)
                    .expect("validated patient")
                    .inventory[i] -= 1;
                self.consumed[i] = total;
                None
            }
        } else {
            None
        };
        let e = self.entities.get_mut(&id).ok_or(V3Error::BadSave)?;
        e.medical = medical;
        if self.cognition_v4 {
            e.mind
                .react_vitals_v4(id, day, e.medical.last_effects(), sheltered);
        }
        e.health = hp;
        if let Some(aid) = aid_event {
            self.social_event_v4(aid.donor, aid.patient, day, SocialOutcome::Aid);
            self.social_event_v4(aid.patient, aid.donor, day, SocialOutcome::Aid);
        }
        let mut observed_movement = self.begin_movement_observation_v1(id, day, old_position);
        let source = self.local_terrain_v1.as_ref();
        let e = self.entities.get_mut(&id).expect("validated patient");
        // Daily movement capacity accounts for health, fatigue, injuries and illness.
        let mut allowance = (12u8.saturating_sub(e.fatigue / 12))
            .min(1 + e.health / 10)
            .saturating_sub(e.medical.injury() / 20)
            .saturating_sub(e.medical.illness() / 30);
        let mut moved = false;
        // Only allocate a short movement trace when footpaths are enabled.
        let mut footpath_edges = Vec::new();
        while let Some(p) = e.route.front().copied() {
            let Some(cost) = self.transport_v8.as_ref().map_or_else(
                || local_terrain_v1::terrain_from(self.seed, source, p.chunk()).travel_cost(),
                |t| {
                    t.travel_cost(
                        local_terrain_v1::terrain_from(self.seed, source, p.chunk()),
                        e.position,
                        p,
                        day,
                    )
                },
            ) else {
                e.route.clear();
                break;
            };
            let destination_terrain = local_terrain_v1::terrain_from(self.seed, source, p.chunk());
            let destination_weather =
                weather_for_terrain(self.seed, p.chunk(), day, destination_terrain);
            let flood_penalty = if inundation_active {
                inundation_severity_v12(destination_terrain, destination_weather)
            } else {
                0
            };
            let cost = cost
                .saturating_add(destination_weather.travel_penalty())
                .saturating_add(flood_penalty)
                .saturating_add(landscape::penalty(&self.plots, p));
            if cost > allowance || e.health == 0 {
                break;
            }
            if p.distance(e.position) != 1 {
                return Err(V3Error::BadSave);
            }
            if self.transport_v8.is_some() {
                footpath_edges.push((e.position, p));
            }
            e.position = p;
            if let Some(trace) = observed_movement.as_mut() {
                trace.record(p);
            }
            e.route.pop_front();
            allowance -= cost;
            moved = true;
        }
        if e.route.is_empty() {
            e.destination = None;
        }
        e.fatigue = if moved {
            e.fatigue.saturating_add(14).min(100)
        } else {
            e.fatigue.saturating_sub(18)
        };
        e.last_update = day;
        let new_position = e.position;
        if let Some(claim) = prepared_shelter {
            self.commit_health_shelter_v16(claim);
        }
        self.disease_treatment_v9(id, day, treated);
        if self.senescence_v5(id, day) {
            self.entities.get_mut(&id).unwrap().health = 0;
        }
        let dead = self.entities[&id].health == 0;
        self.spatial_index.relocate(id, old_position, new_position);
        self.disease_relocate_v9(id, old_position, new_position);
        self.record_footpath_steps_v8(&footpath_edges, day);
        self.record_expedition_consumption_v8(id, expedition_food, expedition_water);
        let worked;
        let processed;
        if dead {
            self.finish_life(id, Life::Dead)?;
            worked = false;
            processed = false;
        } else {
            self.advance_migration_v4(id, day, old_position)?;
            self.discover_settlement_v4(id);
            let cargo_day = self.cargo_active_v10(id);
            let cargo_delivery = self.cargo_after_move_v10(id, day)?;
            let expedition_day = self.expedition_active_v8(id);
            let surveyed = self.expedition_after_move_v8(id, day)?;
            let diffusion_work = if !cargo_day && !expedition_day && !self.minor_v5(id) {
                self.diffusion_work_v17(id, day)?
            } else {
                false
            };
            let agenda_work =
                if !cargo_day && !expedition_day && !diffusion_work && !self.minor_v5(id) {
                    self.science_agenda_step_v8(id, day)?
                } else {
                    false
                };
            let researched = if !cargo_day
                && !expedition_day
                && !diffusion_work
                && !agenda_work
                && !self.minor_v5(id)
            {
                self.research_work_v8(id, day)?
            } else {
                false
            };
            let cleaned = if !cargo_day
                && !expedition_day
                && !agenda_work
                && !diffusion_work
                && !researched
                && !self.minor_v5(id)
            {
                self.sanitation_work_v9(id, day)?
            } else {
                false
            };
            let soil_work = if !cargo_day
                && !expedition_day
                && !diffusion_work
                && !agenda_work
                && !researched
                && !cleaned
                && !self.minor_v5(id)
            {
                self.soil_amend_work_v20(id, day)?
            } else {
                false
            };
            processed = if cargo_day
                || soil_work
                || expedition_day
                || diffusion_work
                || researched
                || agenda_work
                || cleaned
            {
                cargo_delivery
                    || surveyed
                    || diffusion_work
                    || researched
                    || agenda_work
                    || cleaned
                    || soil_work
            } else {
                self.processing_work_v6(id, day)?
                    || (old_position == new_position && self.tend_plot(id, day))
            };
            let allowed = if self.minor_v5(id) || processed || expedition_day || cargo_day {
                false
            } else {
                self.coordinate_work_v4(id, day)?
            };
            worked = if allowed {
                self.construction_work(id, day)?
            } else {
                false
            };
            self.track_build_work_v4(id, worked);
            self.v4_post_step(id, day, old_position, worked || processed);
            self.pregnancy_step_v5(id, day)?;
            self.family_step_v5(id, day);
            self.consider_autonomous_barter_v14(id, day)?;
        }
        let gathered = std::array::from_fn(|i| self.gathered[i] - before_gathered[i]);
        let consumed = std::array::from_fn(|i| self.consumed[i] - before_consumed[i]);
        self.aggregate_actor_v4(id, day, worked || processed, gathered, consumed);
        self.commit_movement_observation_v1(observed_movement);
        Ok(())
    }
    /// Queue additional full days; one work item is an actor update or day boundary.
    /// The persisted cursor means splitting a budget cannot process an actor twice.
    pub fn advance(&mut self, days: u32, budget: u32) -> Result<ProgressV3, V3Error> {
        let requested = self
            .pending_days
            .checked_add(days)
            .ok_or(V3Error::Overflow)?;
        if self
            .day
            .checked_add(requested)
            .is_none_or(|v| v > self.max_day())
        {
            return Err(V3Error::Invalid);
        }
        // At the unresolved canonical boundary, reject without queuing new
        // work or changing a completed snapshot.
        if requested > 0
            && self.day == YEAR32 - 1
            && !self.renewal
            && self.scenario == ScenarioV3::Canonical
            && !self.game_over()
            && self
                .entities
                .iter()
                .any(|(&id, e)| id <= 5 && e.life != Life::Alive)
        {
            return Err(V3Error::UnresolvedCanon);
        }
        if self.game_over() && self.cursor.is_none() {
            self.pending_days = 0;
            self.cursor = None;
        } else {
            self.pending_days = requested;
        }
        let mut used = 0;
        let mut actors = 0;
        while used < budget && self.pending_days > 0 {
            if self.cursor.is_none() {
                let d = self.day + 1;
                if d == YEAR32 && self.scenario == ScenarioV3::Canonical {
                    if (1..=5).any(|id| self.entities[&id].life != Life::Alive) {
                        return Err(V3Error::UnresolvedCanon);
                    }
                    // Canon event is one atomic boundary, never five separate updates.
                    for id in 1..=5 {
                        self.entities
                            .get_mut(&id)
                            .expect("canonical founder")
                            .age_years += 1;
                        self.finish_life(id, Life::Guardian)?;
                    }
                    self.renewal = true;
                    if self.humans_v5.is_some() {
                        if self.transport_v8.is_some() {
                            self.clear_route_cache();
                        }
                        self.cursor = Some(Cursor { day: d, after: 0 });
                        self.begin_aggregates_v4(d);
                        used += 1;
                        continue;
                    }
                    self.aggregate_ascension_v4(d);
                    self.evolve_plots(d);
                    self.day = d;
                    self.pending_days = 0;
                    used += 1;
                    break;
                }
                if self.transport_v8.is_some() {
                    self.clear_route_cache();
                }
                self.cursor = Some(Cursor { day: d, after: 0 });
                self.begin_aggregates_v4(d);
            }
            let c = self.cursor.as_ref().expect("active day").clone();
            let next = self
                .living
                .range((Excluded(c.after), Unbounded))
                .next()
                .copied();
            if let Some(id) = next {
                self.actor_step(id, c.day)?;
                self.cursor.as_mut().expect("active day").after = id;
                used += 1;
                actors += 1;
            } else {
                if let Some(child) = self.next_birth_v5(c.day)? {
                    self.cursor.as_mut().expect("active day").after = child;
                    used += 1;
                    continue;
                }
                if !self.aggregate_step_v4(c.day)? {
                    used += 1;
                    continue;
                }
                self.evolve_plots(c.day);
                self.day = c.day;
                self.pending_days -= 1;
                self.cursor = None;
                used += 1;
                if self.game_over() {
                    self.pending_days = 0;
                }
            }
        }
        Ok(ProgressV3 {
            completed_day: self.day,
            actor_steps: actors,
            work_used: used,
            pending_days: self.pending_days,
            in_progress_day: self.cursor.as_ref().map(|c| c.day),
        })
    }
    pub fn hash(&self) -> Result<String, V3Error> {
        snapshot_io::hash_serializable(&(self.spatial_version(), self))
    }
    pub fn to_json(&self) -> Result<Vec<u8>, V3Error> {
        snapshot_io::bounded_json(
            &SnapshotV3Ref {
                version: self.spatial_version(),
                state: self,
                hash: self.hash()?,
            },
            MAX_SAVE_BYTES,
        )
    }
    pub fn from_json(bytes: &[u8]) -> Result<Self, V3Error> {
        if bytes.len() > MAX_SAVE_BYTES {
            return Err(V3Error::Capacity);
        }
        let snapshot: SnapshotV3 = serde_json::from_slice(bytes).map_err(|_| V3Error::BadSave)?;
        Self::validate_snapshot(snapshot)
    }
    fn validate_snapshot(mut snapshot: SnapshotV3) -> Result<Self, V3Error> {
        if snapshot.version != snapshot.state.spatial_version()
            || !snapshot.state.valid()
            || snapshot.state.hash()? != snapshot.hash
        {
            return Err(V3Error::BadSave);
        }
        snapshot.state.rebuild_spatial_index();
        snapshot.state.shrink_all_historical_records();
        Ok(snapshot.state)
    }
    // Identity tombstones are retained: all issued IDs must be present.
    fn valid(&self) -> bool {
        if self.local_terrain_v1.as_ref().is_some_and(|c| {
            self.spatial_version() != 20
                || self.scenario != ScenarioV3::Canonical
                || !c.valid(self.seed)
        }) || !self.valid_plots()
            || self.next_id != self.entities.len() as u64 + 1
            || (self.game_over() && self.cursor.is_none() && self.pending_days != 0)
            || self.cursor.as_ref().is_some_and(|c| {
                c.after != 0
                    && self
                        .entities
                        .get(&c.after)
                        .is_none_or(|e| e.last_update != c.day)
            })
        {
            return false;
        }
        if self.day > self.max_day()
            || self.pending_days > self.max_day() - self.day
            || self.entities.is_empty()
            || self.entities.len() > self.lifetime_record_limit_v10()
            || self.living.len() > MAX_POPULATION
            || !self.validate_record_budget_v10()
            || self.chunks.len() > MAX_MODIFIED_CHUNKS
            || self.next_id == 0
            || self.renewal
                != (self.scenario == ScenarioV3::Canonical
                    && if self.humans_v5.is_some() {
                        self.day + u32::from(self.cursor.is_some()) >= YEAR32
                    } else {
                        self.day == YEAR32
                    })
            || self
                .entities
                .last_key_value()
                .is_none_or(|(id, _)| id.checked_add(1) != Some(self.next_id))
            || self.cursor.as_ref().is_some_and(|c| {
                c.day != self.day + 1
                    || self.pending_days == 0
                    || (c.after != 0 && !self.entities.contains_key(&c.after))
            })
        {
            return false;
        }
        let latest = self.day + u32::from(self.cursor.is_some());
        if !self.valid_living_index() {
            return false;
        }
        if self.scenario == ScenarioV3::Canonical {
            if self.entities.len() < 5 || (self.humans_v5.is_none() && self.entities.len() != 5) {
                return false;
            }
            for (id, name) in [
                (1, "Om"),
                (2, "Mira"),
                (3, "Ananya"),
                (4, "Kavya"),
                (5, "Ishita"),
            ] {
                let Some(e) = self.entities.get(&id) else {
                    return false;
                };
                let initial_age = match id {
                    1 => 18,
                    2 => 28,
                    3 => 23,
                    4 => 25,
                    5 => 30,
                    _ => return false,
                };
                let lived_years = if e.life == Life::Guardian {
                    32
                } else {
                    e.last_update / 365
                };
                if e.age_years != initial_age + lived_years {
                    return false;
                }
                if e.name != name
                    || e.species != SpeciesId::Human
                    || e.life == Life::RetiredSynthetic
                    || (e.life == Life::Guardian) != self.renewal
                {
                    return false;
                }
            }
        }
        let mut inventories = [0u64; 6];
        for (&id, e) in &self.entities {
            if self
                .cursor
                .as_ref()
                .is_some_and(|c| e.last_update == c.day && id > c.after)
            {
                return false;
            }
            if id != e.id
                || id == 0
                || e.name.is_empty()
                || e.name.len() > 80
                || matches!(e.species, SpeciesId::SyntheticOther(0))
                || !e.medical.valid(e.last_update)
                || (e.life == Life::Dead) != (e.health == 0)
                || e.age_years > 150 + YEAR32 / 365
                || e.last_update > latest
                || e.health > 100
                || e.fatigue > 100
                || e.route.len() > ROUTE_LIMIT
                || !e.position.valid()
                || self.terrain_at(e.position.chunk()).travel_cost().is_none()
                || e.inventory.iter().map(|&q| u64::from(q)).sum::<u64>()
                    > u64::from(INVENTORY_CAPACITY)
                || (e.life != Life::Alive && (!e.route.is_empty() || e.destination.is_some()))
                || e.destination != e.route.back().copied()
            {
                return false;
            }
            if e.life == Life::Alive {
                let expected = if self.cursor.as_ref().is_some_and(|c| id <= c.after) {
                    latest
                } else {
                    self.day
                };
                if e.last_update != expected {
                    return false;
                }
            }
            let mut p = e.position;
            for &q in &e.route {
                if !q.valid()
                    || p.distance(q) != 1
                    || self.terrain_at(q.chunk()).travel_cost().is_none()
                {
                    return false;
                }
                p = q;
            }
            for (i, &v) in e.inventory.iter().enumerate() {
                inventories[i] += u64::from(v);
            }
        }
        let mut chunks = [0u64; 6];
        for (&key, state) in &self.chunks {
            if state.coord.key() != key
                || !state.valid(
                    self.seed,
                    self.terrain_at(state.coord),
                    latest,
                    self.renewal,
                )
            {
                return false;
            }
            for (i, &v) in state.gathered.iter().enumerate() {
                let Some(n) = chunks[i].checked_add(v) else {
                    return false;
                };
                chunks[i] = n;
            }
        }
        self.validate_settlements(&mut inventories)
            && self.validate_economy_v6(latest, &mut inventories)
            && self.validate_governance_v7(latest)
            && self.validate_science_v8(latest, &mut inventories)
            && (self.waste_v1.is_none() || self.spatial_version() == 20)
            && self.validate_resilience_v9(latest)
            && self.validate_cargo_v10(latest, &mut inventories)
            && self.validate_settlement_autonomy_v11(latest)
            && self.validate_inundation_v12(latest)
            && self.validate_medical_aid_v13(latest)
            && self.validate_auto_barter_v14(latest)
            && self.validate_rations_v15(latest)
            && self.validate_shelter_v16(latest)
            && self.validate_diffusion_v17(latest)
            && self.validate_demand_cargo_v18(latest)
            && self.validate_proficiency_v19(latest)
            && self.validate_soil_v20(latest)
            && self
                .transport_v8
                .as_ref()
                .is_none_or(|t| self.spatial_version() >= 8 && t.valid(self, latest))
            && self.valid_cognition(latest)
            && self.valid_travel_offers(latest)
            && self.validate_v4(latest)
            && self.valid_tasks_v4(latest)
            && self.validate_aggregate_v4(latest)
            && self.validate_humans_v5(latest)
            && self.validate_pregnancy_v5(latest)
            && (0..6).all(|i| {
                chunks[i].checked_add(if i == Resource::Food.index() {
                    self.cultivated_food_v6()
                } else {
                    0
                }) == Some(self.gathered[i])
            })
            && (0..6)
                .all(|i| inventories[i].checked_add(self.consumed[i]) == Some(self.gathered[i]))
    }
}

// Five distinct syllable positions encode twenty bits. The odd multiplier is
// invertible modulo 2^20, covering every supported lifetime record in a world.
fn generated_name(seed: u64, id: u64) -> String {
    const START: [&str; 16] = [
        "An", "Ka", "Mi", "Jo", "Vi", "El", "Sa", "Ta", "No", "Ar", "Ya", "De", "Li", "Na", "Ro",
        "Zu",
    ];
    const MID: [&str; 16] = [
        "va", "ri", "la", "ne", "si", "ra", "ki", "na", "to", "mi", "vi", "ha", "da", "li", "yo",
        "an",
    ];
    const END: [&str; 16] = [
        "ri", "en", "in", "el", "ra", "av", "ya", "an", "as", "il", "na", "ar", "or", "is", "ai",
        "un",
    ];
    let code = (id
        .wrapping_mul(0x9e3779b1)
        .wrapping_add(seed ^ (seed >> 20) ^ (seed >> 40) ^ (seed >> 60))) as usize;
    format!(
        "{}{} {}{}{}",
        START[code & 15],
        END[(code >> 4) & 15],
        START[(code >> 8) & 15],
        MID[(code >> 12) & 15],
        END[(code >> 16) & 15]
    )
}
impl WorldV3 {
    /// Stable UI name for legacy and new citizens. Save identifiers stay unchanged.
    pub fn display_name(&self, id: u64) -> Option<String> {
        let e = self.entity(id)?;
        Some(
            if e.name.starts_with("Synthetic-") || e.name.starts_with("Child-") {
                generated_name(self.seed, id)
            } else {
                e.name.clone()
            },
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn canonical_and_synthetic_do_not_share_identity_or_populations() {
        let mut c = WorldV3::canonical(7);
        assert_eq!(c.get_living_humans(), 5);
        assert_eq!(c.entity(1).unwrap().name(), "Om");
        assert_eq!(c.entity(5).unwrap().age_years(), 30);
        assert_eq!(
            c.spawn_synthetic(SpeciesId::Human, 20, Position::ORIGIN),
            Err(V3Error::Invalid)
        );
        for n in [5, 100, 1000, 10_000] {
            let mut w = WorldV3::synthetic(7, n).unwrap();
            assert_eq!(w.get_living_entities(), n);
            assert_eq!(w.get_living_humans() as usize, n);
            assert!(w
                .entities()
                .all(|e| e.position().chunk() == Position::ORIGIN.chunk()));
            w.retire_synthetic(1).unwrap();
            let next = w
                .spawn_synthetic(SpeciesId::SyntheticOther(1), 2, Position::ORIGIN)
                .unwrap();
            assert_eq!(next, n as u64 + 1);
            assert_eq!(w.entity(1).unwrap().life(), Life::RetiredSynthetic);
            assert_eq!(w.get_living_humans() as usize, n - 1);
            assert!(w.valid());
        }
    }
    #[test]
    fn negative_chunk_math_lazy_cache_and_query_order() {
        let mut w = WorldV3::synthetic(7, 5).unwrap();
        assert_eq!(
            Position { x: -1, y: -32 }.chunk(),
            ChunkCoord { x: -1, y: -1 }
        );
        let hash = w.hash().unwrap();
        for x in -100..100 {
            w.query_chunk(ChunkCoord { x, y: -13 }).unwrap();
        }
        assert_eq!(w.loaded_chunks(), MAX_CACHED_CHUNKS);
        let a = w.query_chunk(ChunkCoord { x: -17, y: -38 }).unwrap();
        w.unload_cached_chunks();
        assert_eq!(w.loaded_chunks(), 0);
        assert_eq!(w.query_chunk(a.coord).unwrap(), a);
        assert_eq!(w.hash().unwrap(), hash);
        assert_eq!(w.modified_chunks(), 0);
    }
    #[test]
    fn move_is_timed_and_resume_preserves_cursor() {
        let mut w = WorldV3::canonical(7);
        w.request_destination(1, Position { x: 30, y: 0 }).unwrap();
        assert_eq!(w.entity(1).unwrap().position(), Position::ORIGIN);
        let mut continuous = w.clone();
        let p = w.advance(12, 1).unwrap();
        assert_eq!(p.completed_day, 0);
        assert_eq!(p.actor_steps, 1);
        assert!((1..=11).contains(&w.entity(1).unwrap().position().distance(Position::ORIGIN)));
        let saved = w.to_json().unwrap();
        let mut restored = WorldV3::from_json(&saved).unwrap();
        assert!(restored.query_chunk(Position::ORIGIN.chunk()).is_ok());
        while restored.pending_days() > 0 {
            restored.advance(0, 2).unwrap();
        }
        continuous.advance(12, u32::MAX).unwrap();
        assert_eq!(continuous.hash().unwrap(), restored.hash().unwrap());
        assert_eq!(
            restored.entity(1).unwrap().position(),
            Position { x: 30, y: 0 }
        );
    }
    #[test]
    fn own_inventory_and_chunk_changes_are_conserved() {
        let mut w = WorldV3::canonical(1);
        let before = w.query_chunk(Position::ORIGIN.chunk()).unwrap();
        w.gather(1, Resource::Stone, 5).unwrap();
        assert_eq!(w.entity(1).unwrap().inventory(Resource::Stone), 5);
        let hash = w.hash().unwrap();
        assert_eq!(
            w.transfer(2, 1, Resource::Stone, 1),
            Err(V3Error::Insufficient)
        );
        assert_eq!(w.hash().unwrap(), hash);
        w.transfer(1, 2, Resource::Stone, 3).unwrap();
        let after = w.query_chunk(Position::ORIGIN.chunk()).unwrap();
        assert_eq!(after.available[3], before.available[3] - 5);
        w.unload_cached_chunks();
        let mut restored = WorldV3::from_json(&w.to_json().unwrap()).unwrap();
        assert_eq!(restored.query_chunk(after.coord).unwrap(), after);
        assert!(restored.valid());
    }
    #[test]
    fn weather_aware_resource_refresh_is_partition_invariant() {
        let seed = 7;
        let c = ChunkCoord { x: 0, y: 0 };
        let mut initial = ChunkState::new(terrain_for(seed, c), c);
        initial.available[1] = 0;
        initial.gathered[1] = initial.original[1];
        let mut split = initial.clone();
        initial
            .refresh(seed, terrain_for(seed, c), 365, false)
            .unwrap();
        split
            .refresh(seed, terrain_for(seed, c), 25, false)
            .unwrap();
        split
            .refresh(seed, terrain_for(seed, c), 365, false)
            .unwrap();
        assert_eq!(initial, split);
        assert!(initial.available[1] < 365 * 4);
        assert!(initial.valid(seed, terrain_for(seed, c), 365, false));
    }
    #[test]
    fn corruption_and_budget_split() {
        let mut w = WorldV3::synthetic(123, 100).unwrap();
        let mut expected = w.clone();
        expected.advance(3, u32::MAX).unwrap();
        w.advance(3, 17).unwrap();
        while w.pending_days() > 0 {
            assert!(w.advance(0, 7).unwrap().work_used <= 7);
        }
        assert_eq!(expected.hash().unwrap(), w.hash().unwrap());
        let mut broken = w.to_json().unwrap();
        broken.pop();
        assert!(WorldV3::from_json(&broken).is_err());
    }
}

#[cfg(test)]
mod invariants;

#[cfg(test)]
mod generated_name_tests {
    use super::*;
    #[test]
    fn unique_through_record_limit() {
        let names: std::collections::HashSet<_> = (1..=MAX_SYNTHETIC_RECORDS_V10 as u64)
            .map(|i| generated_name(u64::MAX, i))
            .collect();
        assert_eq!(names.len(), MAX_SYNTHETIC_RECORDS_V10);
        let w = WorldV3::canonical_v20(2);
        assert_eq!(w.display_name(1).unwrap(), w.entity(1).unwrap().name());
        let w = WorldV3::synthetic_region_v20(5, 2).unwrap();
        assert_eq!(
            w.display_name(1),
            WorldV3::from_compact_v20(&w.to_compact_v20().unwrap())
                .unwrap()
                .display_name(1)
        );
        assert!(!w.display_name(1).unwrap().contains('-'));
    }
}
