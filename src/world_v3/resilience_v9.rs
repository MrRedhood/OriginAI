//! Version 9 sparse ecological resilience with explicit upgrade boundary.
//! Six raw materials remain abstract; no unsupported species biology is invented.
use super::*;
mod disease_v9;
mod sanitation_v9;
pub use sanitation_v9::{SanitationBookV9, SanitationJobV9, SanitationStatusV9};
mod ecology_v9;
pub use disease_v9::{
    DiseaseBookV9, DiseaseCaseV9, DiseaseEventKindV9, DiseaseEventV9, DiseaseStageV9, ExposureV9,
};
pub use ecology_v9::{EcologyCellV9, EcologySnapshotV9};
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResilienceV9 {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    sanitation: Option<SanitationBookV9>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    disease: Option<DiseaseBookV9>,
    started_day: u32,
    baseline_gathered: [u64; 6],
    ecology: BTreeMap<u64, EcologyCellV9>,
}
impl WorldV3 {
    pub fn enable_v9(&mut self) -> Result<(), V3Error> {
        self.ensure_boundary()?;
        if self.resilience_v9.is_some() {
            return Ok(());
        }
        if self.spatial_version() != 8 {
            return Err(V3Error::Invalid);
        }
        let mut baseline = [0u64; 6];
        for c in self.chunks.values() {
            for (i, v) in c.gathered.iter().enumerate() {
                baseline[i] = baseline[i].checked_add(*v).ok_or(V3Error::Overflow)?;
            }
        }
        self.resilience_v9 = Some(ResilienceV9 {
            started_day: self.day,
            baseline_gathered: baseline,
            ecology: BTreeMap::new(),
            sanitation: None,
            disease: None,
        });
        Ok(())
    }
    pub fn canonical_v9(seed: u64) -> Self {
        let mut w = Self::canonical_v8(seed);
        w.enable_v9().expect("arrival");
        w
    }
    pub fn synthetic_region_v9(seed: u64, count: usize) -> Result<Self, V3Error> {
        let mut w = Self::synthetic_region_v8(seed, count)?;
        w.enable_v9()?;
        Ok(w)
    }
    pub fn ecology_cells_v9(&self) -> usize {
        self.resilience_v9.as_ref().map_or(0, |s| s.ecology.len())
    }
    pub(in crate::world_v3) fn validate_resilience_v9(&self, latest: u32) -> bool {
        self.resilience_v9.as_ref().is_none_or(|s| {
            self.science_v8.is_some()
                && s.started_day <= latest
                && s.valid_ecology(self)
                && s.sanitation
                    .as_ref()
                    .is_none_or(|b| b.valid(self, s.started_day, latest))
                && s.disease
                    .as_ref()
                    .is_none_or(|d| d.valid(self, s.started_day, latest))
        })
    }
}
