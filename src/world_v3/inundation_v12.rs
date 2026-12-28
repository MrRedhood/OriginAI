//! Local storm inundation game-balancing model. No hydraulic, elevation,
//! catchment or species-specific claims. Weather and terrain are existing inputs.
use super::*;

const MAX_FOOD_LOSS: u32 = 20;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InundationImpactV12 {
    pub food_spoiled: u32,
    pub crop_health_lost: u8,
    pub crop_failed: bool,
    pub structure_wear: u16,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InundationRecordV12 {
    pub settlement: u64,
    pub last_day: u32,
    pub last_severity: u8,
    pub affected_days: u32,
    pub food_spoiled_total: u64,
    pub crop_health_lost_total: u64,
    pub failed_crops_total: u32,
    pub structure_wear_total: u64,
    pub last_impact: InundationImpactV12,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InundationV12 {
    started_day: u32,
    pub(super) records: BTreeMap<u64, InundationRecordV12>,
}
/// A local inundation indicator, not a hydrological water depth.
pub fn inundation_severity_v12(terrain: Terrain, weather: Weather) -> u8 {
    if !weather.storm
        || weather.drought
        || !matches!(
            terrain,
            Terrain::Wetlands | Terrain::Coast | Terrain::Rivers | Terrain::Lakes
        )
    {
        return 0;
    }
    match weather.rainfall_mm {
        65.. => 3,
        50..=64 => 2,
        40..=49 => 1,
        _ => 0,
    }
}
pub(super) fn food_loss_v12(stock: u32, severity: u8, protected: bool) -> u32 {
    if stock == 0 || severity == 0 || (protected && severity == 1) {
        return 0;
    }
    let divisor = if protected { 32 } else { 16 };
    let amount = (u64::from(stock) * u64::from(severity)) / divisor;
    ((amount.max(1) as u32).min(MAX_FOOD_LOSS)).min(stock)
}
impl WorldV3 {
    pub fn enable_v12(&mut self) -> Result<(), V3Error> {
        self.ensure_boundary()?;
        if self.pending_days != 0 {
            return Err(V3Error::Busy);
        }
        if self.inundation_v12.is_some() {
            return Ok(());
        }
        if self.spatial_version() != 11 {
            return Err(V3Error::Invalid);
        }
        self.inundation_v12 = Some(InundationV12 {
            started_day: self.day,
            records: BTreeMap::new(),
        });
        Ok(())
    }
    pub fn canonical_v12(seed: u64) -> Self {
        let mut w = Self::canonical_v11(seed);
        w.enable_v12().expect("arrival boundary");
        w
    }
    pub fn synthetic_region_v12(seed: u64, count: usize) -> Result<Self, V3Error> {
        let mut w = Self::synthetic_region_v11(seed, count)?;
        w.enable_v12()?;
        Ok(w)
    }
    pub fn synthetic_region_with_record_limit_v12(
        seed: u64,
        count: usize,
        limit: u32,
    ) -> Result<Self, V3Error> {
        let mut w = Self::synthetic_region_with_record_limit_v11(seed, count, limit)?;
        w.enable_v12()?;
        Ok(w)
    }
    pub fn inundation_at_v12(&self, pos: Position, day: u32) -> Result<u8, V3Error> {
        if !pos.valid()
            || self.inundation_v12.is_none()
            || day > self.max_day()
            || self.terrain_at(pos.chunk()) == Terrain::Unmapped
        {
            return Err(V3Error::Invalid);
        }
        Ok(self.inundation_level_v12(pos, day))
    }
    pub(super) fn inundation_level_v12(&self, pos: Position, day: u32) -> u8 {
        if self
            .inundation_v12
            .as_ref()
            .is_none_or(|b| day <= b.started_day)
        {
            return 0;
        }
        inundation_severity_v12(
            self.terrain_at(pos.chunk()),
            self.weather_chunk(pos.chunk(), day),
        )
    }
    pub fn inundation_record_v12(&self, id: u64) -> Option<&InundationRecordV12> {
        self.inundation_v12.as_ref()?.records.get(&id)
    }
    pub fn inundation_records_v12(&self) -> usize {
        self.inundation_v12.as_ref().map_or(0, |b| b.records.len())
    }
    // Build the complete record before material or structural changes. The
    // economy transaction preflights its own authoritative totals separately.
    pub(super) fn prepare_inundation_record_v12(
        &self,
        id: u64,
        day: u32,
        severity: u8,
        impact: InundationImpactV12,
    ) -> Result<InundationRecordV12, V3Error> {
        let book = self.inundation_v12.as_ref().ok_or(V3Error::Invalid)?;
        let mut r = book
            .records
            .get(&id)
            .cloned()
            .unwrap_or(InundationRecordV12 {
                settlement: id,
                last_day: book.started_day,
                last_severity: 0,
                affected_days: 0,
                food_spoiled_total: 0,
                crop_health_lost_total: 0,
                failed_crops_total: 0,
                structure_wear_total: 0,
                last_impact: InundationImpactV12::default(),
            });
        if day <= r.last_day || !(1..=3).contains(&severity) {
            return Err(V3Error::BadSave);
        }
        r.last_day = day;
        r.last_severity = severity;
        r.last_impact = impact;
        r.affected_days = r.affected_days.checked_add(1).ok_or(V3Error::Overflow)?;
        r.food_spoiled_total = r
            .food_spoiled_total
            .checked_add(u64::from(impact.food_spoiled))
            .ok_or(V3Error::Overflow)?;
        r.crop_health_lost_total = r
            .crop_health_lost_total
            .checked_add(u64::from(impact.crop_health_lost))
            .ok_or(V3Error::Overflow)?;
        r.failed_crops_total = r
            .failed_crops_total
            .checked_add(u32::from(impact.crop_failed))
            .ok_or(V3Error::Overflow)?;
        r.structure_wear_total = r
            .structure_wear_total
            .checked_add(u64::from(impact.structure_wear))
            .ok_or(V3Error::Overflow)?;
        Ok(r)
    }
    pub(super) fn commit_inundation_record_v12(&mut self, record: InundationRecordV12) {
        self.inundation_v12
            .as_mut()
            .expect("prepared record")
            .records
            .insert(record.settlement, record);
    }
    pub(super) fn validate_inundation_v12(&self, latest: u32) -> bool {
        let Some(b) = &self.inundation_v12 else {
            return true;
        };
        if self.settlement_autonomy_v11.is_none()
            || b.started_day > self.day
            || b.records.len() > self.settlements.len()
        {
            return false;
        }
        let mut all_food = 0u64;
        let mut all_failed = 0u64;
        for (&id, r) in &b.records {
            let Some(s) = self.settlements.get(&id) else {
                return false;
            };
            let n = u64::from(r.affected_days);
            let i = r.last_impact;
            if id != r.settlement
                || r.last_day <= b.started_day
                || r.last_day > latest
                || r.affected_days == 0
                || r.affected_days > r.last_day - b.started_day
                || r.last_severity == 0
                || r.last_severity != self.inundation_level_v12(s.position(), r.last_day)
                || i.food_spoiled > MAX_FOOD_LOSS
                || i.crop_health_lost > 8 * r.last_severity
                || i.structure_wear > 9 * u16::from(r.last_severity)
                || (i.crop_failed && i.crop_health_lost == 0)
                || r.food_spoiled_total < u64::from(i.food_spoiled)
                || r.food_spoiled_total > n * u64::from(MAX_FOOD_LOSS)
                || r.crop_health_lost_total < u64::from(i.crop_health_lost)
                || r.crop_health_lost_total > n * 24
                || r.failed_crops_total < u32::from(i.crop_failed)
                || r.failed_crops_total > r.affected_days
                || u64::from(r.failed_crops_total) > r.crop_health_lost_total
                || r.structure_wear_total < u64::from(i.structure_wear)
                || r.structure_wear_total > n * 27
                || self
                    .storage_metrics_v6(id)
                    .is_none_or(|(_, _, total)| total < r.food_spoiled_total)
            {
                return false;
            }
            let Some(food) = all_food.checked_add(r.food_spoiled_total) else {
                return false;
            };
            let Some(failed) = all_failed.checked_add(u64::from(r.failed_crops_total)) else {
                return false;
            };
            all_food = food;
            all_failed = failed;
        }
        self.processing_totals_v6()
            .is_some_and(|(_, spoil, _, _)| spoil[Resource::Food.index()] >= all_food)
            && self
                .agriculture_totals_v6()
                .is_some_and(|(_, failed, _, _)| failed >= all_failed)
    }
}
